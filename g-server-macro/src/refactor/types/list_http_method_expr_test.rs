use super::list_http_method_expr::ListMethodExpr;
use quote::{ToTokens, quote};
use syn::parse2;

#[test]
fn parse_string_literals() {
    let list: ListMethodExpr = parse2(quote!(["GET", "POST", "PUT"])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 3));
}

#[test]
fn parse_unquoted_methods() {
    let list: ListMethodExpr = parse2(quote!([Get, Post, Put])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 3));
}

#[test]
fn parse_mixed_methods() {
    let list: ListMethodExpr = parse2(quote!(["GET", Post, "PATCH"])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 3));
}

#[test]
fn parse_case_insensitive_methods() {
    let list: ListMethodExpr = parse2(quote!(["get", "pOsT", Patch])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 3));
}

#[test]
fn parse_all_supported_methods() {
    let list: ListMethodExpr = parse2(quote!([
        Get, Post, Put, Patch, Delete, Options, Head, Trace, Query, Connect
    ]))
    .unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 10));
}

#[test]
fn parse_empty_array() {
    let list: ListMethodExpr = parse2(quote!([])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.is_empty()));
}

#[test]
fn parse_array_reference() {
    let list: ListMethodExpr = parse2(quote!(&["GET", "POST"])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 2));
}

#[test]
fn parse_nested_array_references() {
    let list: ListMethodExpr = parse2(quote!(&&&[Get, Post])).unwrap();

    assert!(matches!(list, ListMethodExpr::Items(items) if items.len() == 2));
}

#[test]
fn parse_path_expression_single_segment() {
    let list: ListMethodExpr = parse2(quote!(METHODS)).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn parse_path_expression() {
    let list: ListMethodExpr = parse2(quote!(methods)).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn parse_field_expression() {
    let list: ListMethodExpr = parse2(quote!(config.methods)).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn parse_function_call_expression() {
    let list: ListMethodExpr = parse2(quote!(get_methods())).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn parse_method_call_expression() {
    let list: ListMethodExpr = parse2(quote!(config.get_methods())).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn parse_expression_reference() {
    let list: ListMethodExpr = parse2(quote!(&methods)).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn parse_field_expression_reference() {
    let list: ListMethodExpr = parse2(quote!(&config.methods)).unwrap();

    assert!(matches!(list, ListMethodExpr::Expr(_)));
}

#[test]
fn reject_unsupported_string_method() {
    let error = parse2::<ListMethodExpr>(quote!(["GET", "INVALID"])).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("unsupported HTTP method `INVALID`")
    );
}

#[test]
fn reject_unsupported_unquoted_method() {
    let error = parse2::<ListMethodExpr>(quote!([Get, Invalid])).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("unsupported HTTP method `Invalid`")
    );
}

#[test]
fn reject_invalid_case_insensitive_method() {
    let error = parse2::<ListMethodExpr>(quote!(["invalid"])).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("unsupported HTTP method `invalid`")
    );
}

#[test]
fn reject_numeric_array_element() {
    let error = parse2::<ListMethodExpr>(quote!([123])).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("expected an HTTP method string literal or unquoted HTTP method")
    );
}

#[test]
fn reject_boolean_array_element() {
    let error = parse2::<ListMethodExpr>(quote!([true])).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("expected an HTTP method string literal or unquoted HTTP method")
    );
}

#[test]
fn reject_binary_expression() {
    let error = parse2::<ListMethodExpr>(quote!(methods + other)).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("expected an array, path, field, function call, method call, or reference")
    );
}

#[test]
fn reject_unary_expression() {
    let error = parse2::<ListMethodExpr>(quote!(!methods)).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("expected an array, path, field, function call, method call, or reference")
    );
}

#[test]
fn reject_reference_to_invalid_array_element() {
    let error = parse2::<ListMethodExpr>(quote!(&["GET", "INVALID"])).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("unsupported HTTP method `INVALID`")
    );
}

#[test]
fn generate_tokens_for_string_literals() {
    let list: ListMethodExpr = parse2(quote!(["GET", "POST"])).unwrap();

    assert_eq!(
        list.to_token_stream().to_string(),
        quote! {
            ::std::vec::Vec::<::g_server::http::Method>::from([
                ::g_server::http::Method::GET,
                ::g_server::http::Method::POST
            ])
        }
        .to_string()
    );
}

#[test]
fn generate_tokens_for_unquoted_methods() {
    let list: ListMethodExpr = parse2(quote!([Get, Post])).unwrap();

    assert_eq!(
        list.to_token_stream().to_string(),
        quote! {
            ::std::vec::Vec::<::g_server::http::Method>::from([
                ::g_server::http::Method::GET,
                ::g_server::http::Method::POST
            ])
        }
        .to_string()
    );
}

#[test]
fn generate_tokens_for_expression() {
    let list: ListMethodExpr = parse2(quote!(methods)).unwrap();

    assert_eq!(
        list.to_token_stream().to_string(),
        quote! {
            ::core::iter::IntoIterator::into_iter(methods)
                .map(|__v| {
                    let __name = ::std::string::ToString::to_string(&__v)
                        .to_ascii_uppercase();

                    ::g_server::http::Method::from_bytes(__name.as_bytes())
                        .unwrap_or_else(|_| {
                            ::core::panic!("invalid HTTP method `{}`", __name)
                        })
                })
                .collect::<::std::vec::Vec<::g_server::http::Method>>()
        }
        .to_string()
    );
}

#[test]
fn generate_tokens_for_function_call() {
    let list: ListMethodExpr = parse2(quote!(get_methods())).unwrap();

    assert_eq!(
        list.to_token_stream().to_string(),
        quote! {
            ::core::iter::IntoIterator::into_iter(get_methods())
                .map(|__v| {
                    let __name = ::std::string::ToString::to_string(&__v)
                        .to_ascii_uppercase();

                    ::g_server::http::Method::from_bytes(__name.as_bytes())
                        .unwrap_or_else(|_| {
                            ::core::panic!("invalid HTTP method `{}`", __name)
                        })
                })
                .collect::<::std::vec::Vec<::g_server::http::Method>>()
        }
        .to_string()
    );
}
