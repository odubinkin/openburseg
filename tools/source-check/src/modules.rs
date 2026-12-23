//! Identify test-only Rust modules from Cargo locations and Rust configuration attributes.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use syn::{punctuated::Punctuated, Attribute, Expr, File, Item, Lit, Meta, Token};

/// Determine if attributes allow an item to compile without tests enabled.
///
/// - `attributes` holds the attributes on the item declaration.
///
/// Returns whether the item can appear under a production configuration.
pub(super) fn in_production(attributes: &[Attribute]) -> bool {
    attributes.iter().all(|attribute| match &attribute.meta {
        Meta::Path(path) => path
            .segments
            .last()
            .is_none_or(|segment| segment.ident != "test" && segment.ident != "bench"),
        Meta::List(list) if list.path.is_ident("cfg") => list
            .parse_args::<Meta>()
            .is_ok_and(|meta| possibilities(&meta).0),
        _ => true,
    })
}

/// Evaluate a configuration with the `test` flag disabled.
///
/// - `meta` holds the parsed predicate inside a configuration attribute.
///
/// Returns whether the predicate can be true and whether it can be false. Platform
/// and feature predicates remain possible in either state.
fn possibilities(meta: &Meta) -> (bool, bool) {
    match meta {
        Meta::Path(path) if path.is_ident("test") => (false, true),
        Meta::List(list) => {
            let Ok(args) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            else {
                return (true, true);
            };
            match list.path.get_ident().map(ToString::to_string).as_deref() {
                Some("all") => (
                    args.iter().all(|m| possibilities(m).0),
                    args.iter().any(|m| possibilities(m).1),
                ),
                Some("any") => (
                    args.iter().any(|m| possibilities(m).0),
                    args.iter().all(|m| possibilities(m).1),
                ),
                Some("not") if args.len() == 1 => {
                    let (yes, no) = possibilities(&args[0]);
                    (no, yes)
                }
                _ => (true, true),
            }
        }
        _ => (true, true),
    }
}

/// A module declaration linking to a file and its production visibility.
type Edge = (PathBuf, bool);

/// Find files reachable only through a test declaration or a Cargo integration test.
///
/// - `root` is the Git worktree with the packages being checked.
/// - `sources` maps repository-relative Rust paths to parsed source files.
///
/// Returns the paths owned by test targets. Standalone and shared files are
/// checked as production unless Cargo or their declarations place them in tests.
pub(super) fn test_only_sources(
    root: &Path,
    sources: &BTreeMap<PathBuf, File>,
) -> BTreeSet<PathBuf> {
    let mut graph = BTreeMap::new();
    let mut children = BTreeSet::new();
    for (path, source) in sources {
        let mut edges = Vec::new();
        module_edges(
            &source.items,
            path,
            &module_directory(path),
            in_production(&source.attrs),
            sources,
            &mut edges,
        );
        children.extend(edges.iter().map(|(path, _)| path.clone()));
        graph.insert(path.clone(), edges);
    }

    let mut production = BTreeSet::new();
    let mut tests = BTreeSet::new();
    for (path, source) in sources {
        if !children.contains(path) || crate_entry(path) {
            let enabled = !integration_test(root, path) && in_production(&source.attrs);
            mark_sources(path, enabled, &graph, &mut tests, &mut production);
        }
    }
    tests.retain(|path| !production.contains(path));
    tests
}

/// Resolve out-of-line declarations and follow inline module namespaces.
///
/// - `items` lists declarations in the active source or inline module.
/// - `file` is the file containing those declarations.
/// - `directory` is the directory that Rust searches for child modules.
/// - `enabled` tells whether the enclosing module can compile in production.
/// - `sources` is the complete Rust file inventory.
/// - `edges` receives references to child files and their production visibility.
fn module_edges(
    items: &[Item],
    file: &Path,
    directory: &Path,
    enabled: bool,
    sources: &BTreeMap<PathBuf, File>,
    edges: &mut Vec<Edge>,
) {
    for item in items {
        let Item::Mod(module) = item else {
            continue;
        };
        let production = enabled && in_production(&module.attrs);
        let name = module.ident.to_string();
        let child_dir = directory.join(&name);
        if let Some((_, items)) = &module.content {
            module_edges(items, file, &child_dir, production, sources, edges);
        } else {
            let relative = module.attrs.iter().find_map(path_override);
            let candidates = relative.map_or_else(
                || {
                    vec![
                        directory.join(format!("{name}.rs")),
                        child_dir.join("mod.rs"),
                    ]
                },
                |relative| vec![file.parent().unwrap_or(Path::new("")).join(relative)],
            );
            edges.extend(
                candidates
                    .into_iter()
                    .filter(|path| sources.contains_key(path))
                    .map(|path| (path, production)),
            );
        }
    }
}

/// Read the explicit source filename on a module declaration.
///
/// - `attribute` is one attribute on the declaration.
///
/// Returns its filename if it is a literal `path` attribute.
fn path_override(attribute: &Attribute) -> Option<String> {
    let Meta::NameValue(value) = &attribute.meta else {
        return None;
    };
    if !value.path.is_ident("path") {
        return None;
    }
    match &value.value {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(path) => Some(path.value()),
            _ => None,
        },
        _ => None,
    }
}

/// Walk the module graph and mark paths for one compilation mode.
///
/// - `path` is the next module to visit.
/// - `enabled` tells whether a production configuration can reach it.
/// - `graph` describes all out-of-line module declarations.
/// - `tests` records visits via test-only declarations.
/// - `production` records visits in production mode.
fn mark_sources(
    path: &Path,
    enabled: bool,
    graph: &BTreeMap<PathBuf, Vec<Edge>>,
    tests: &mut BTreeSet<PathBuf>,
    production: &mut BTreeSet<PathBuf>,
) {
    let visited = if enabled {
        &mut *production
    } else {
        &mut *tests
    };
    if !visited.insert(path.to_owned()) {
        return;
    }
    for (child, child_enabled) in graph.get(path).into_iter().flatten() {
        mark_sources(child, enabled && *child_enabled, graph, tests, production);
    }
}

/// Choose the Rust module lookup directory for an existing source file.
///
/// - `path` is the repository-relative path to the Rust source file.
///
/// Returns the parent for module roots or a directory named after the module.
fn module_directory(path: &Path) -> PathBuf {
    let parent = path.parent().unwrap_or(Path::new(""));
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    if name == "mod.rs" || crate_entry(path) {
        parent.to_owned()
    } else {
        parent.join(path.file_stem().unwrap_or_default())
    }
}

/// Recognize Cargo's library and binary entry point locations.
///
/// - `path` is a Rust source path in the project inventory.
///
/// Returns whether the file can serve as a Cargo crate root by location.
fn crate_entry(path: &Path) -> bool {
    let parent = path.parent().unwrap_or(Path::new(""));
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    (parent.ends_with("src") && matches!(name, "lib.rs" | "main.rs"))
        || parent.ends_with("src/bin")
        || (name == "main.rs"
            && parent
                .parent()
                .is_some_and(|root| root.ends_with("src/bin")))
}

/// Recognize integration test files from the conventional Cargo tests directories.
///
/// - `root` is the Git worktree containing the project.
/// - `path` is the path to a Rust file relative to that worktree.
///
/// Returns whether it belongs to a Cargo integration test directory.
fn integration_test(root: &Path, path: &Path) -> bool {
    path.ancestors().skip(1).any(|directory| {
        directory.file_name().is_some_and(|name| name == "tests")
            && directory
                .parent()
                .is_some_and(|package| root.join(package).join("Cargo.toml").is_file())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_detection_respects_production_alternatives() {
        let root = syn::parse_file(
            "
            #[cfg(all(test, target_os = \"linux\"))] mod test_cases;
            #[cfg(any(test, target_os = \"windows\"))] mod windows;
            #[cfg(test)] mod nested { mod fixture; }
        ",
        )
        .unwrap();
        let test = syn::parse_file("mod helper;").unwrap();
        let empty = syn::parse_file("").unwrap();
        let sources = BTreeMap::from([
            ("src/lib.rs".into(), root),
            ("src/test_cases.rs".into(), test),
            ("src/test_cases/helper.rs".into(), empty.clone()),
            ("src/nested/fixture.rs".into(), empty.clone()),
            ("src/windows.rs".into(), empty),
        ]);
        assert_eq!(
            test_only_sources(Path::new("."), &sources),
            BTreeSet::from([
                "src/test_cases.rs".into(),
                "src/test_cases/helper.rs".into(),
                "src/nested/fixture.rs".into(),
            ])
        );
    }

    #[test]
    fn binary_directories_and_path_overrides_resolve_test_modules_without_hiding_shared_files() {
        let binary = PathBuf::from("src/bin/client/main.rs");
        assert_eq!(module_directory(&binary), PathBuf::from("src/bin/client"));
        let root = syn::parse_file(
            r#"
            #[cfg(test)] #[path = "driver.rs"] mod driver;
            #[cfg(test)] #[path = "common.rs"] mod fake;
            #[path = "common.rs"] mod real;
            "#,
        )
        .unwrap();
        let sources = BTreeMap::from([
            (binary, root),
            (
                "src/bin/client/driver.rs".into(),
                syn::parse_file("").unwrap(),
            ),
            (
                "src/bin/client/common.rs".into(),
                syn::parse_file("").unwrap(),
            ),
        ]);
        assert_eq!(
            test_only_sources(Path::new("."), &sources),
            BTreeSet::from(["src/bin/client/driver.rs".into(),])
        );
        assert_eq!(path_override(&syn::parse_quote!(#[path = 17])), None);
        assert_eq!(
            path_override(&syn::parse_quote!(#[path = concat!("file.rs")])),
            None
        );
    }

    #[test]
    fn uncertain_cfg_and_repeated_module_paths_cannot_hide_production_source() {
        for cfg in [
            syn::parse_quote!(unknown(test)),
            syn::parse_quote!(not(test, unix)),
            syn::parse_quote!(all(test + unix)),
        ] {
            assert_eq!(possibilities(&cfg), (true, true));
        }
        assert_eq!(
            path_override(&syn::parse_quote!(#[doc = "sample.rs"])),
            None
        );

        let driver = syn::parse_file(
            r#"
            #[cfg(test)] #[path = "fixture.rs"] mod first;
            #[cfg(test)] #[path = "fixture.rs"] mod second;
            #[cfg(unknown(test))] #[path = "shared.rs"] mod uncertain;
            #[cfg(test)] #[path = "shared.rs"] mod fallback;
            "#,
        )
        .unwrap();
        let sources = BTreeMap::from([
            ("src/lib.rs".into(), driver),
            ("src/fixture.rs".into(), syn::parse_file("").unwrap()),
            ("src/shared.rs".into(), syn::parse_file("").unwrap()),
        ]);
        assert_eq!(
            test_only_sources(Path::new("."), &sources),
            BTreeSet::from(["src/fixture.rs".into()])
        );
    }
}
