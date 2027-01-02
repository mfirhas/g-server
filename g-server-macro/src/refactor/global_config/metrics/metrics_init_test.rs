use quote::ToTokens;
use syn::Expr;

use super::metrics_init::InitFn;

#[test]
fn parses_bare_ident() {
    let actual = syn::parse_str::<InitFn>("my_init").unwrap();
    let expected: Expr = syn::parse_quote!(|| ::std::boxed::Box::pin(my_init()));
    assert_eq!(
        actual.to_token_stream().to_string(),
        expected.to_token_stream().to_string(),
    );
}

#[test]
fn parses_crate_path() {
    let actual = syn::parse_str::<InitFn>("crate::setup::my_init").unwrap();
    let expected: Expr = syn::parse_quote!(|| ::std::boxed::Box::pin(crate::setup::my_init()));
    assert_eq!(
        actual.to_token_stream().to_string(),
        expected.to_token_stream().to_string(),
    );
}

#[test]
fn parses_leading_colons() {
    let actual = syn::parse_str::<InitFn>("::my_crate::my_init").unwrap();
    let expected: Expr = syn::parse_quote!(|| ::std::boxed::Box::pin(::my_crate::my_init()));
    assert_eq!(
        actual.to_token_stream().to_string(),
        expected.to_token_stream().to_string(),
    );
}

#[test]
fn parses_turbofish() {
    let actual = syn::parse_str::<InitFn>("my_init::<Config>").unwrap();
    let expected: Expr = syn::parse_quote!(|| ::std::boxed::Box::pin(my_init::<Config>()));
    assert_eq!(
        actual.to_token_stream().to_string(),
        expected.to_token_stream().to_string(),
    );
}

#[test]
fn rejects_empty_input() {
    assert!(syn::parse_str::<InitFn>("").is_err());
}

#[test]
fn rejects_call_expression() {
    assert!(syn::parse_str::<InitFn>("my_init()").is_err());
}

#[test]
fn rejects_string_literal() {
    assert!(syn::parse_str::<InitFn>(r#""my_init""#).is_err());
}

#[test]
fn rejects_closure() {
    assert!(syn::parse_str::<InitFn>("|| my_init()").is_err());
}

#[test]
fn rejects_trailing_tokens() {
    assert!(syn::parse_str::<InitFn>("my_init other").is_err());
}
