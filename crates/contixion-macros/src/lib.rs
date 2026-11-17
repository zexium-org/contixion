//! contixion-macros: `Scope` の `Lens` と `Prism` を生成する derive。
//!
//! 生成コードは `::contixion_core` を参照する。利用側のクレートは `contixion-core` に依存する。

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Error, Fields, parse_macro_input};

/// 名前付きフィールドを持つ struct の各フィールドに、`<field>_lens() -> Lens<Self, T>` を生成する。
/// 可視性はフィールドと同じ。
#[proc_macro_derive(Lens)]
pub fn derive_lens(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_lens(&input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

/// 単一の無名フィールドを持つ enum の各 variant に、`<variant>_prism() -> Prism<Self, T>` を生成する。
/// variant 名は `snake_case` に変換する。それ以外の variant は対象外。可視性は enum と同じ。
#[proc_macro_derive(Prism)]
pub fn derive_prism(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_prism(&input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand_lens(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            &input.ident,
            "Lens は名前付きフィールドを持つ struct にのみ導出できる",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new_spanned(
            &input.ident,
            "Lens は名前付きフィールドを持つ struct にのみ導出できる",
        ));
    };
    let items = fields.named.iter().filter_map(|f| {
        let field = f.ident.as_ref()?;
        let (vis, ty) = (&f.vis, &f.ty);
        let method = format_ident!("{}_lens", field.unraw());
        Some(quote! {
            #[allow(dead_code)]
            #vis fn #method() -> ::contixion_core::Lens<Self, #ty> {
                ::contixion_core::Lens::new(|state| &mut state.#field)
            }
        })
    });
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #(#items)*
        }
    })
}

fn expand_prism(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let Data::Enum(data) = &input.data else {
        return Err(Error::new_spanned(
            &input.ident,
            "Prism は enum にのみ導出できる",
        ));
    };
    let vis = &input.vis;
    let items = data.variants.iter().filter_map(|v| {
        let Fields::Unnamed(fields) = &v.fields else {
            return None;
        };
        let [field] = fields.unnamed.iter().collect::<Vec<_>>()[..] else {
            return None;
        };
        let (variant, ty) = (&v.ident, &field.ty);
        let method = format_ident!("{}_prism", snake_case(&variant.unraw().to_string()));
        Some(quote! {
            #[allow(dead_code, unreachable_patterns)]
            #vis fn #method() -> ::contixion_core::Prism<Self, #ty> {
                ::contixion_core::Prism::new(
                    |action| match action {
                        Self::#variant(inner) => ::core::result::Result::Ok(inner),
                        other => ::core::result::Result::Err(other),
                    },
                    Self::#variant,
                )
            }
        })
    });
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #(#items)*
        }
    })
}

fn snake_case(name: &str) -> String {
    let mut out = String::new();
    let mut previous: Option<char> = None;
    let mut rest = name.chars().peekable();
    while let Some(c) = rest.next() {
        if c.is_uppercase() {
            let after_lower = previous.is_some_and(|p| p.is_lowercase() || p.is_ascii_digit());
            let acronym_end = previous.is_some_and(char::is_uppercase)
                && rest.peek().is_some_and(|n| n.is_lowercase());
            if after_lower || acronym_end {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
        previous = Some(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::{expand_lens, expand_prism, snake_case};

    #[test]
    fn lens_accepts_only_structs_with_named_fields() {
        assert!(expand_lens(&parse_quote! { struct A { x: u8 } }).is_ok());
        assert!(expand_lens(&parse_quote! { struct A(u8); }).is_err());
        assert!(expand_lens(&parse_quote! { enum A { X } }).is_err());
    }

    #[test]
    fn prism_accepts_only_enums() {
        assert!(expand_prism(&parse_quote! { enum A { X(u8) } }).is_ok());
        assert!(expand_prism(&parse_quote! { struct A { x: u8 } }).is_err());
    }

    #[test]
    fn snake_case_splits_words_and_acronyms() {
        assert_eq!(snake_case("Child"), "child");
        assert_eq!(snake_case("HoverChanged"), "hover_changed");
        assert_eq!(snake_case("Item2Selected"), "item2_selected");
        assert_eq!(snake_case("IOError"), "io_error");
        assert_eq!(snake_case("Ime"), "ime");
    }
}
