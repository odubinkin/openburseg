//! Check Rustdoc summaries, function inputs, and non-unit return values.

use proc_macro2::Span;
use std::{collections::BTreeSet, path::Path};
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
    Attribute, Expr, Field, File, FnArg, ForeignItem, ImplItem, Item, Lit, Meta, PatIdent,
    ReturnType, Signature, TraitItem, Type, Variant,
};

use super::modules::in_production;

/// Check all documentable production declarations in one Rust file.
///
/// - `path` identifies the file for diagnostic output.
/// - `file` contains the declarations and their Rustdoc attributes.
///
/// Returns the number of missing Rustdoc requirements.
pub(super) fn check_file(path: &Path, file: &File) -> usize {
    let missing = find_missing(file);
    for issue in &missing {
        let at = issue.at.start();
        eprintln!(
            "{}:{}:{}: {}",
            path.display(),
            at.line,
            at.column + 1,
            issue.message
        );
    }
    missing.len()
}

/// One missing documentation requirement at an item or file location.
struct Missing {
    /// Source location of the declaration.
    at: Span,
    /// Requirement name and relevant declaration or parameter.
    message: String,
}

/// Visit production declarations and save Rustdoc diagnostics.
#[derive(Default)]
struct Documentation {
    /// Issues found so far in this source file.
    missing: Vec<Missing>,
}

/// Collect missing documentation requirements without writing diagnostics.
///
/// - `file` is the syntax tree to inspect.
///
/// Returns source locations and messages for each requirement that is absent.
fn find_missing(file: &File) -> Vec<Missing> {
    let mut check = Documentation::default();
    check.item("module file", &file.attrs, Span::call_site(), None);
    check.visit_file(file);
    check.missing
}

/// Read literal Rustdoc lines attached to a declaration.
///
/// - `attributes` includes Rustdoc comments desugared into `doc` attributes.
///
/// Returns the concatenated Markdown, with leading spaces removed from each line.
fn doc_text(attributes: &[Attribute]) -> String {
    attributes
        .iter()
        .filter_map(|attribute| match &attribute.meta {
            Meta::NameValue(value) if value.path.is_ident("doc") => match &value.value {
                Expr::Lit(literal) => match &literal.lit {
                    Lit::Str(doc) => Some(doc.value()),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .flat_map(|doc| {
            doc.lines()
                .map(|line| line.trim_start().to_owned())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Collect named bindings from positional function parameters.
#[derive(Default)]
struct Parameters(BTreeSet<String>);

impl<'ast> Visit<'ast> for Parameters {
    /// Record a parameter binding, including named parts of destructured arguments.
    ///
    /// - `pattern` is an identifier binding from the argument pattern.
    fn visit_pat_ident(&mut self, pattern: &'ast PatIdent) {
        self.0.insert(pattern.ident.to_string());
        visit::visit_pat_ident(self, pattern);
    }
}

/// Check for a sentence or phrase describing a Rustdoc declaration.
///
/// - `doc` is the declaration's Markdown without comment markers.
///
/// Returns whether the first nonempty line contains summary text.
fn has_summary(doc: &str) -> bool {
    doc.lines()
        .find(|line| !line.trim().is_empty())
        .is_some_and(|line| {
            !line.starts_with(['#', '-', '*']) && line.chars().any(char::is_alphabetic)
        })
}

/// Determine whether a function has a value or diverging return contract.
///
/// - `output` is the return type in the function signature.
///
/// Returns whether Rustdoc needs a return description.
fn needs_return_doc(output: &ReturnType) -> bool {
    match output {
        ReturnType::Default => false,
        ReturnType::Type(_, ty) => {
            !matches!(ty.as_ref(), Type::Tuple(tuple) if tuple.elems.is_empty())
        }
    }
}

/// Find an argument description in a Rustdoc Markdown list.
///
/// - `doc` is the declaration's Markdown.
/// - `parameter` is the name of the argument or a destructured binding.
///
/// Returns whether the matching list entry contains a description.
fn describes_argument(doc: &str, parameter: &str) -> bool {
    let prefix = format!("- `{parameter}`");
    doc.lines().any(|line| {
        line.strip_prefix(&prefix)
            .is_some_and(|rest| rest.chars().any(char::is_alphabetic))
    })
}

/// Find a return sentence or a populated Returns heading in Markdown.
///
/// - `doc` is the declaration's Markdown.
///
/// Returns whether the document includes a return description.
fn describes_return(doc: &str) -> bool {
    let mut in_section = false;
    for line in doc.lines() {
        if line.trim() == "# Returns" {
            in_section = true;
        } else if line.starts_with('#') {
            in_section = false;
        } else if line
            .strip_prefix("Returns ")
            .is_some_and(|rest| rest.chars().any(char::is_alphabetic))
            || (in_section && line.chars().any(char::is_alphabetic))
        {
            return true;
        }
    }
    false
}

impl Documentation {
    /// Validate a declaration summary and its function contract, if present.
    ///
    /// - `label` identifies the declaration in the diagnostic.
    /// - `attributes` includes the declaration's Rustdoc comments.
    /// - `at` is the source location of the declaration.
    /// - `signature` contains the arguments and return type for a function.
    fn item(
        &mut self,
        label: &str,
        attributes: &[Attribute],
        at: Span,
        signature: Option<&Signature>,
    ) {
        let doc = doc_text(attributes);
        if !has_summary(&doc) {
            self.missing.push(Missing {
                at,
                message: format!("missing Rustdoc summary for {label}"),
            });
        }
        if let Some(signature) = signature {
            let mut parameters = Parameters::default();
            for argument in &signature.inputs {
                if let FnArg::Typed(typed) = argument {
                    parameters.visit_pat(&typed.pat);
                }
            }
            for parameter in parameters.0 {
                if !describes_argument(&doc, &parameter) {
                    self.missing.push(Missing {
                        at,
                        message: format!("missing argument `{parameter}` for {label}"),
                    });
                }
            }
            if needs_return_doc(&signature.output) && !describes_return(&doc) {
                self.missing.push(Missing {
                    at,
                    message: format!("missing return description for {label}"),
                });
            }
        }
    }
}

impl<'ast> Visit<'ast> for Documentation {
    /// Check module-level declarations and skip test-only items and their descendants.
    ///
    /// - `item` is a declaration in a module or block.
    fn visit_item(&mut self, item: &'ast Item) {
        let (label, attributes, signature) = match item {
            Item::Const(item) => (item.ident.to_string(), &item.attrs, None),
            Item::Enum(item) => (item.ident.to_string(), &item.attrs, None),
            Item::Fn(item) => (item.sig.ident.to_string(), &item.attrs, Some(&item.sig)),
            Item::ForeignMod(item) => (String::new(), &item.attrs, None),
            Item::Impl(item) => (String::new(), &item.attrs, None),
            Item::Macro(item) => (
                item.ident
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                &item.attrs,
                None,
            ),
            Item::Mod(item) => (
                item.content
                    .as_ref()
                    .map(|_| item.ident.to_string())
                    .unwrap_or_default(),
                &item.attrs,
                None,
            ),
            Item::Static(item) => (item.ident.to_string(), &item.attrs, None),
            Item::Struct(item) => (item.ident.to_string(), &item.attrs, None),
            Item::Trait(item) => (item.ident.to_string(), &item.attrs, None),
            Item::TraitAlias(item) => (item.ident.to_string(), &item.attrs, None),
            Item::Type(item) => (item.ident.to_string(), &item.attrs, None),
            Item::Union(item) => (item.ident.to_string(), &item.attrs, None),
            _ => return,
        };
        if !in_production(attributes) {
            return;
        }
        if !label.is_empty() {
            self.item(&label, attributes, item.span(), signature);
        }
        visit::visit_item(self, item);
    }

    /// Check implementation methods and associated declarations.
    ///
    /// - `item` belongs to an inherent or trait implementation.
    fn visit_impl_item(&mut self, item: &'ast ImplItem) {
        let (name, attributes, signature) = match item {
            ImplItem::Const(item) => (&item.ident, &item.attrs, None),
            ImplItem::Fn(item) => (&item.sig.ident, &item.attrs, Some(&item.sig)),
            ImplItem::Type(item) => (&item.ident, &item.attrs, None),
            _ => return,
        };
        if in_production(attributes) {
            self.item(&name.to_string(), attributes, item.span(), signature);
            visit::visit_impl_item(self, item);
        }
    }

    /// Check trait methods and associated declarations.
    ///
    /// - `item` is a required or default declaration in a trait.
    fn visit_trait_item(&mut self, item: &'ast TraitItem) {
        let (name, attributes, signature) = match item {
            TraitItem::Const(item) => (&item.ident, &item.attrs, None),
            TraitItem::Fn(item) => (&item.sig.ident, &item.attrs, Some(&item.sig)),
            TraitItem::Type(item) => (&item.ident, &item.attrs, None),
            _ => return,
        };
        if in_production(attributes) {
            self.item(&name.to_string(), attributes, item.span(), signature);
            visit::visit_trait_item(self, item);
        }
    }

    /// Check declarations exposed across a foreign-function interface.
    ///
    /// - `item` is a foreign function, static value, or type.
    fn visit_foreign_item(&mut self, item: &'ast ForeignItem) {
        let (name, attributes, signature) = match item {
            ForeignItem::Fn(item) => (&item.sig.ident, &item.attrs, Some(&item.sig)),
            ForeignItem::Static(item) => (&item.ident, &item.attrs, None),
            ForeignItem::Type(item) => (&item.ident, &item.attrs, None),
            _ => return,
        };
        if in_production(attributes) {
            self.item(&name.to_string(), attributes, item.span(), signature);
        }
    }

    /// Check the meaning of each named field in a production type.
    ///
    /// - `field` is a struct or enum field whose name can be documented.
    fn visit_field(&mut self, field: &'ast Field) {
        if let Some(name) = &field.ident {
            if in_production(&field.attrs) {
                self.item(&name.to_string(), &field.attrs, field.span(), None);
            }
        }
    }

    /// Check each production enum variant and its named payload fields.
    ///
    /// - `variant` is an enum alternative to document.
    fn visit_variant(&mut self, variant: &'ast Variant) {
        if in_production(&variant.attrs) {
            self.item(
                &variant.ident.to_string(),
                &variant.attrs,
                variant.span(),
                None,
            );
            visit::visit_variant(self, variant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_inputs_returns_private_items_and_platform_candidates() {
        let file = syn::parse_file(
            r#"
            //! Sample production API.
            /// Perform a calculation.
            ///
            /// - `left` The first coordinate.
            ///
            /// Returns the combined value.
            #[cfg(any(test, target_arch = "wasm32"))]
            fn compact((left, right): (u8, u8)) -> u8 { left + right }

            #[cfg(test)]
            mod fixtures { fn unchecked() -> u8 { 0 } }
        "#,
        )
        .unwrap();
        let issues = find_missing(&file);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].message, "missing argument `right` for compact");
    }

    #[test]
    fn requires_a_file_summary_and_return_description() {
        let file =
            syn::parse_file("/// Performs a calculation.\nfn calculate() -> u8 { 0 }").unwrap();
        let issues = find_missing(&file);
        assert_eq!(issues.len(), 2);
        assert!(issues[0].message.contains("module file"));
        assert!(issues[1].message.contains("return description"));
    }

    #[test]
    fn checks_associated_items_unions_and_foreign_declarations() {
        let file = syn::parse_file(
            r#"
            //! Sample declarations.
            /// A fixture interface.
            trait Api {
                const LIMIT: usize;
                type Value;
                other_items!();
            }
            /// A fixture implementation.
            struct Host;
            impl Api for Host {
                /// Its limit.
                const LIMIT: usize = 4;
                type Value = u16;
                other_items!();
            }
            union Word {
                unsigned: u16,
                /// The signed form.
                signed: i16,
            }
            trait Alias = Api;
            extern "C" {
                static COUNTER: u32;
                type Context;
                other_items!();
            }
            "#,
        )
        .unwrap();
        let issues: Vec<_> = find_missing(&file)
            .into_iter()
            .map(|issue| issue.message)
            .collect();
        assert_eq!(
            issues,
            ["LIMIT", "Value", "Value", "Word", "unsigned", "Alias", "COUNTER", "Context"]
                .map(|name| format!("missing Rustdoc summary for {name}"))
        );
    }

    #[test]
    fn only_literal_comments_and_the_matching_return_section_satisfy_rustdoc() {
        let attributes = [
            syn::parse_quote!(#[doc = concat!("Generated comment")]),
            syn::parse_quote!(#[doc = 17]),
            syn::parse_quote!(#[doc = "# Returns\n\n   The output."]),
        ];
        assert_eq!(doc_text(&attributes), "# Returns\n\nThe output.");
        assert!(describes_return(&doc_text(&attributes)));
        assert!(!describes_return(
            "# Returns\n\n# Errors\nAn error when invalid."
        ));
    }
}
