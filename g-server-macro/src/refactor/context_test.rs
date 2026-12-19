use super::context::{Context, ERR_PARSE_CONTEXT};
use proc_macro2::{Delimiter, Group, TokenStream};
use quote::{ToTokens, quote};
use syn::{Expr, Path, Type, parse_str};

#[test]
fn accepts_paths() {
    let inputs = [
        // plain and qualified paths
        quote!(Context),
        quote!(a::Context),
        quote!(a::b::Context),
        quote!(::a::b::Context),
        quote!(crate::a::Context),
        quote!(self::Context),
        quote!(super::Context),
        quote!(Self),
        // primitives and std types are paths too
        quote!(u32),
        quote!(String),
        quote!(Vec<u8>),
        // generics are part of the path
        quote!(a::Context<'a, T, 3>),
        quote!(HashMap<String, Vec<u8>>),
        quote!(a::Context::<u8>),
        // qualified self
        quote!(<T as Trait>::Assoc),
        quote!(<T>::Assoc),
    ];

    for input in inputs {
        let ctx = syn::parse2::<Context>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Type = syn::parse2(input.clone()).unwrap();
        assert_eq!(Type::Path(ctx.as_type_path().clone()), want, "`{input}`");
    }
}

#[test]
fn parentheses_and_groups_are_looked_through() {
    let group: TokenStream = Group::new(Delimiter::None, quote!(a::Context)).into_token_stream();
    let inputs = [
        quote!((a::Context)),
        quote!((a::Context)),
        // what a macro_rules `$t:ty` looks like when passed on
        group,
    ];
    let want: Type = syn::parse_quote!(a::Context);

    for input in inputs {
        let ctx = syn::parse2::<Context>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(ctx.to_type(), want, "`{input}`");
    }
}

#[test]
fn rejects_non_path_types() {
    let inputs = [
        // references and pointers
        quote!(&Context),
        quote!(&'a mut Context),
        quote!(*const Context),
        quote!(*mut Context),
        // slices, arrays, tuples
        quote!([u8]),
        quote!([u8; 4]),
        quote!((A, B)),
        quote!(()),
        // function pointers and trait objects
        quote!(fn(u8) -> u8),
        quote!(impl Trait),
        quote!(dyn Trait),
        quote!(Context + Send),
        // inferred and never
        quote!(_),
        quote!(!),
        // invalid types behind parentheses
        quote!((&Context)),
        quote!((&Context)),
        quote!((A, B,)),
    ];

    for input in inputs {
        let err = syn::parse2::<Context>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_eq!(err.to_string(), ERR_PARSE_CONTEXT, "`{input}`");
    }
}

#[test]
fn rejects_with_syntax_error() {
    let inputs = [
        quote!(),
        quote!(a::),
        quote!(Context extra),
        quote!(a, b),
        quote!(1),
        quote!("Context"),
        quote!(Vec<),
    ];

    for input in inputs {
        let err = syn::parse2::<Context>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_ne!(
            err.to_string(),
            ERR_PARSE_CONTEXT,
            "`{input}` should fail in syn, not in the path check"
        );
    }
}

#[test]
fn rejection_converts_to_compile_error() {
    let err = syn::parse2::<Context>(quote!(&Context)).err().unwrap();
    let tokens = err.to_compile_error().to_string();
    assert!(tokens.contains("compile_error"));
    assert!(tokens.contains(ERR_PARSE_CONTEXT));
}

#[test]
fn as_path_returns_the_path() {
    let ctx = syn::parse2::<Context>(quote!(a::b::Context<T>)).unwrap();
    let want: Path = syn::parse_quote!(a::b::Context<T>);
    assert_eq!(ctx.as_path(), &want);
    assert_eq!(ctx.to_type_path().path, want);
}

#[test]
fn qualified_path_keeps_qself() {
    let ctx = syn::parse2::<Context>(quote!(<T as Trait>::Assoc)).unwrap();
    assert!(ctx.as_type_path().qself.is_some());
    assert_eq!(ctx.as_path().segments.last().unwrap().ident, "Assoc");

    let plain = syn::parse2::<Context>(quote!(a::Context)).unwrap();
    assert!(plain.as_type_path().qself.is_none());
}

#[test]
fn to_type_matches_as_type_path() {
    let ctx = syn::parse2::<Context>(quote!(a::Context<T>)).unwrap();
    let borrowed = Type::Path(ctx.as_type_path().clone());
    assert_eq!(ctx.to_type(), borrowed);
}

#[test]
fn interpolates_in_quote() {
    let ctx = syn::parse2::<Context>(quote!(a::b::Context<T>)).unwrap();

    let out: Type = syn::parse_quote!(Vec<#ctx>);
    let want: Type = syn::parse_quote!(Vec<a::b::Context<T>>);
    assert_eq!(out, want);

    let out: Type = syn::parse_quote!(&'static #ctx);
    let want: Type = syn::parse_quote!(&'static a::b::Context<T>);
    assert_eq!(out, want);
}

#[test]
fn to_tokens_roundtrips() {
    for input in [
        quote!(Context),
        quote!(a::b::Context<T>),
        quote!(<T as Trait>::Assoc),
    ] {
        let ctx = syn::parse2::<Context>(input.clone()).unwrap();
        let reparsed = syn::parse2::<Context>(ctx.to_token_stream()).unwrap();
        assert_eq!(reparsed.to_type(), ctx.to_type(), "`{input}`");
    }
}

#[test]
fn context_init_simple_path() {
    let context: Context = parse_str("Context").unwrap();
    let tokens: proc_macro2::TokenStream = context.context_init();

    let expected = quote! {
        let app_context = match <Context as ::g_server::GServerContext>::init().await {
            Ok(app_context) => app_context,
            Err(err) => return Err(err.to_string()),
        };
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn context_init_module_path() {
    let context: Context = parse_str("a::b::Context").unwrap();
    let tokens: proc_macro2::TokenStream = context.context_init();

    let expected = quote! {
        let app_context = match <a::b::Context as ::g_server::GServerContext>::init().await {
            Ok(app_context) => app_context,
            Err(err) => return Err(err.to_string()),
        };
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn context_init_generic_path() {
    let context: Context = parse_str("a::Context<u32>").unwrap();
    let tokens: proc_macro2::TokenStream = context.context_init();

    let expected = quote! {
        let app_context = match <a::Context<u32> as ::g_server::GServerContext>::init().await {
            Ok(app_context) => app_context,
            Err(err) => return Err(err.to_string()),
        };
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn context_init_qualified_path() {
    let context: Context = parse_str("<T as Trait>::Context").unwrap();
    let tokens: proc_macro2::TokenStream = context.context_init();

    let expected = quote! {
        let app_context = match < <T as Trait>::Context as ::g_server::GServerContext>::init().await {
            Ok(app_context) => app_context,
            Err(err) => return Err(err.to_string()),
        };
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn context_init_strips_parens() {
    let context: Context = parse_str("(Context)").unwrap();
    let tokens: proc_macro2::TokenStream = context.context_init();

    let expected = quote! {
        let app_context = match <Context as ::g_server::GServerContext>::init().await {
            Ok(app_context) => app_context,
            Err(err) => return Err(err.to_string()),
        };
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn context_init_rejects_non_type_path() {
    let result: syn::Result<Context> = parse_str("[u8; 4]");
    assert!(result.is_err());
}
