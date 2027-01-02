use super::context::{Context, ERR_PARSE_CONTEXT};
use quote::{ToTokens, quote};
use syn::{Path, Type, parse_str};

#[test]
fn accepts_paths() {
    let inputs = [
        // Plain and qualified paths
        quote!(Context),
        quote!(a::Context),
        quote!(a::b::Context),
        quote!(::a::b::Context),
        quote!(crate::a::Context),
        quote!(self::Context),
        quote!(super::Context),
        quote!(Self),
        // Primitive and standard types
        quote!(u32),
        quote!(String),
        quote!(Vec<u8>),
        // Generics
        quote!(a::Context<'a, T, 3>),
        quote!(HashMap<String, Vec<u8>>),
        quote!(a::Context::<u8>),
        // Qualified self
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
fn parentheses_are_looked_through() {
    let inputs = [
        quote!((a::Context)),
        quote!((a::Context)),
        quote!((a::Context)),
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
        // References and pointers
        quote!(&Context),
        quote!(&'a mut Context),
        quote!(*const Context),
        quote!(*mut Context),
        // Slices, arrays, tuples
        quote!([u8]),
        quote!([u8; 4]),
        quote!((A, B)),
        quote!(()),
        // Function pointers and trait objects
        quote!(fn(u8) -> u8),
        quote!(impl Trait),
        quote!(dyn Trait),
        quote!(Context + Send),
        // Inferred and never
        quote!(_),
        quote!(!),
        // Invalid types behind parentheses
        quote!((&Context)),
        quote!(((A, B))),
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
fn to_tokens_simple_path() {
    let context: Context = parse_str("Context").unwrap();

    let tokens = context.to_token_stream();

    let expected = quote! {
        <Context as ::g_server::GServerContext>::try_init().await
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn to_tokens_module_path() {
    let context: Context = parse_str("a::b::Context").unwrap();

    let tokens = context.to_token_stream();

    let expected = quote! {
        <a::b::Context as ::g_server::GServerContext>::try_init().await
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn to_tokens_generic_path() {
    let context: Context = parse_str("a::Context<u32>").unwrap();

    let tokens = context.to_token_stream();

    let expected = quote! {
        <a::Context<u32> as ::g_server::GServerContext>::try_init().await
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn to_tokens_qualified_path() {
    let context: Context = parse_str("<T as Trait>::Context").unwrap();

    let tokens = context.to_token_stream();

    let expected = quote! {
        < <T as Trait>::Context as ::g_server::GServerContext>::try_init().await
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn to_tokens_strips_parens() {
    let context: Context = parse_str("(Context)").unwrap();

    let tokens = context.to_token_stream();

    let expected = quote! {
        <Context as ::g_server::GServerContext>::try_init().await
    };

    assert_eq!(tokens.to_string(), expected.to_string());
}

#[test]
fn to_tokens_rejects_non_type_path() {
    let result: syn::Result<Context> = parse_str("[u8; 4]");

    assert!(result.is_err());
}
