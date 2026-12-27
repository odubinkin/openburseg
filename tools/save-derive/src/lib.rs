//! Positional save codec. Changes to field or variant order require a format bump.
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, parse_quote, Data, DeriveInput, Fields};

/// Generate positional encoding for a struct or enum.
/// - `input` Declaration annotated with the derive.
/// Returns the generated trait implementation.
#[proc_macro_derive(Save, attributes(transient))]
pub fn derive_save(input: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    for param in input.generics.type_params_mut() {
        param.bounds.push(parse_quote!(crate::save::Save));
    }
    let (generics, args, bounds) = input.generics.split_for_impl();
    let cases = match &input.data {
        Data::Struct(s) => vec![(quote!(Self), &s.fields)],
        Data::Enum(e) => e
            .variants
            .iter()
            .map(|v| {
                let id = &v.ident;
                (quote!(Self::#id), &v.fields)
            })
            .collect(),
        _ => panic!("unsupported union"),
    };
    let tagged = matches!(input.data, Data::Enum(_));
    let mut writers = Vec::new();
    let mut readers = Vec::new();
    for (index, (path, fields)) in cases.into_iter().enumerate() {
        let tag = u8::try_from(index).unwrap();
        let mut writes = Vec::new();
        let mut pattern = Vec::new();
        let mut values = Vec::new();
        if tagged {
            writes.push(quote!(out.push(#tag);));
        }
        for (i, field) in fields.iter().enumerate() {
            let binding = format_ident!("field_{}", i);
            let key = field.ident.as_ref().map(|k| quote!(#k:));
            if let Some(attr) = field.attrs.iter().find(|a| a.path().is_ident("transient")) {
                pattern.push(quote!(#key _));
                // A transient field may need to consume bytes from an older layout.
                if attr.meta.require_path_only().is_ok() {
                    values.push(quote!(#key Default::default()));
                } else {
                    let reader = match attr.parse_args::<syn::Path>() {
                        Ok(path) => path,
                        Err(error) => return error.into_compile_error().into(),
                    };
                    values.push(quote!(#key #reader(input)?));
                }
            } else {
                pattern.push(quote!(#key #binding));
                writes.push(quote!(crate::save::Save::write(#binding, out);));
                values.push(quote!(#key crate::save::Save::read(input)?));
            }
        }
        let wrap = |items: Vec<_>| match fields {
            Fields::Named(_) => quote!(#path {#(#items),*}),
            Fields::Unnamed(_) => quote!(#path (#(#items),*)),
            Fields::Unit => path.clone(),
        };
        let pat = wrap(pattern);
        let val = wrap(values);
        writers.push(quote!(#pat => { #(#writes)* }));
        readers.push(quote!(#tag => Some(#val)));
    }
    let tag = if tagged {
        quote!(u8::read(input)?)
    } else {
        quote!(0u8)
    };
    quote! {
        impl #generics crate::save::Save for #name #args #bounds {
            fn write(&self, out: &mut Vec<u8>) { match self { #(#writers),* } }
            fn read(input: &mut crate::save::Input<'_>) -> Option<Self> {
                match #tag { #(#readers,)* _ => None }
            }
        }
    }
    .into()
}
