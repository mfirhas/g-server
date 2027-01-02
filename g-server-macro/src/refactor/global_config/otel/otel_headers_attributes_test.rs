use super::otel_headers_attributes::OTelHeadersAttributes;
use quote::quote;
use syn::{Expr, ExprLit, Lit};

// ---------- literal list ----------

#[test]
fn single_literal_pair() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", "b")]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("a"),
            ::std::string::String::from("b")
        )]))
        .to_string()
    );
}

#[test]
fn multiple_literal_pairs() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", "b"), ("c", "d")]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([
            (
                ::std::string::String::from("a"),
                ::std::string::String::from("b")
            ),
            (
                ::std::string::String::from("c"),
                ::std::string::String::from("d")
            )
        ]))
        .to_string()
    );
}

#[test]
fn empty_list() {
    let h: OTelHeadersAttributes = syn::parse_str("[]").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([]))
        .to_string()
    );
    assert!(h.as_pairs().unwrap().is_empty());
}

#[test]
fn trailing_commas() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", "b",), ("c", "d"),]"#).unwrap();
    assert_eq!(h.as_pairs().unwrap().len(), 2);
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([
            (
                ::std::string::String::from("a"),
                ::std::string::String::from("b")
            ),
            (
                ::std::string::String::from("c"),
                ::std::string::String::from("d")
            )
        ]))
        .to_string()
    );
}

#[test]
fn as_pairs_keeps_order_and_count() {
    let h: OTelHeadersAttributes =
        syn::parse_str(r#"[("a", "b"), ("c", token), (key, "e")]"#).unwrap();
    let p = h.as_pairs().unwrap();
    assert_eq!(p.len(), 3);
    match &p[0].0 {
        Expr::Lit(ExprLit {
            lit: Lit::Str(l), ..
        }) => assert_eq!(l.value(), "a"),
        other => panic!("expected string literal, got {other:?}"),
    }
    assert!(matches!(p[1].1, Expr::Path(_)));
    assert!(matches!(p[2].0, Expr::Path(_)));
}

#[test]
fn literal_list_has_no_outside_expr() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", "b")]"#).unwrap();
    assert!(h.as_expr().is_none());
    assert_eq!(h.as_pairs().unwrap().len(), 1);
}

#[test]
fn path_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("authorization", token)]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("authorization"),
            ::std::string::ToString::to_string(&(token))
        )]))
        .to_string()
    );
}

#[test]
fn multi_segment_path_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", Config::TENANT)]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("a"),
            ::std::string::ToString::to_string(&(Config::TENANT))
        )]))
        .to_string()
    );
}

#[test]
fn field_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("x-tenant", cfg.tenant)]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("x-tenant"),
            ::std::string::ToString::to_string(&(cfg.tenant))
        )]))
        .to_string()
    );
}

#[test]
fn function_call_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("x-id", make_id())]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("x-id"),
            ::std::string::ToString::to_string(&(make_id()))
        )]))
        .to_string()
    );
}

#[test]
fn method_call_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("x-tenant", cfg.tenant())]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("x-tenant"),
            ::std::string::ToString::to_string(&(cfg.tenant()))
        )]))
        .to_string()
    );
}

#[test]
fn reference_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("x-env", &env)]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("x-env"),
            ::std::string::ToString::to_string(&(&env))
        )]))
        .to_string()
    );
}

#[test]
fn macro_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", format!("{}-{}", x, y))]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("a"),
            ::std::string::ToString::to_string(&(format!("{}-{}", x, y)))
        )]))
        .to_string()
    );
}

#[test]
fn path_key() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[(HEADER_NAME, "v")]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::ToString::to_string(&(HEADER_NAME)),
            ::std::string::String::from("v")
        )]))
        .to_string()
    );
}

#[test]
fn expression_key_and_value() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[(cfg.key(), &cfg.val)]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::ToString::to_string(&(cfg.key())),
            ::std::string::ToString::to_string(&(&cfg.val))
        )]))
        .to_string()
    );
}

#[test]
fn bare_ident_is_a_path_not_a_string() {
    let h: OTelHeadersAttributes = syn::parse_str("[(foo, bar)]").unwrap();
    assert!(matches!(h.as_pairs().unwrap()[0].0, Expr::Path(_)));
    assert!(matches!(h.as_pairs().unwrap()[0].1, Expr::Path(_)));
    assert!(!quote!(#h).to_string().contains("String :: from"));
}

#[test]
fn negative_number_is_not_a_literal_and_is_accepted() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"[("a", -1)]"#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::std::vec::Vec::<(
            ::std::string::String,
            ::std::string::String
        )>::from([(
            ::std::string::String::from("a"),
            ::std::string::ToString::to_string(&(-1))
        )]))
        .to_string()
    );
}

// ---------- outside expression ----------

#[test]
fn outside_path() {
    let h: OTelHeadersAttributes = syn::parse_str("headers").unwrap();
    assert!(h.as_pairs().is_none());
    assert!(matches!(h.as_expr(), Some(Expr::Path(_))));
    assert_eq!(
        quote!(#h).to_string(),
        quote!(
            ::core::iter::IntoIterator::into_iter(headers)
                .map(|(__k, __v)| (
                    ::std::string::ToString::to_string(&__k),
                    ::std::string::ToString::to_string(&__v)
                ))
                .collect::<::std::vec::Vec<(::std::string::String, ::std::string::String)>>()
        )
        .to_string()
    );
}

#[test]
fn outside_multi_segment_path() {
    let h: OTelHeadersAttributes = syn::parse_str("Defaults::HEADERS").unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Path(_))));
    assert!(
        quote!(#h)
            .to_string()
            .contains("into_iter (Defaults :: HEADERS)")
    );
}

#[test]
fn outside_field() {
    let h: OTelHeadersAttributes = syn::parse_str("cfg.headers").unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Field(_))));
    assert!(quote!(#h).to_string().contains("into_iter (cfg . headers)"));
}

#[test]
fn outside_function_call() {
    let h: OTelHeadersAttributes = syn::parse_str("make_headers()").unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Call(_))));
    assert!(
        quote!(#h)
            .to_string()
            .contains("into_iter (make_headers ())")
    );
}

#[test]
fn outside_method_call() {
    let h: OTelHeadersAttributes = syn::parse_str("cfg.headers()").unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::MethodCall(_))));
    assert!(
        quote!(#h)
            .to_string()
            .contains("into_iter (cfg . headers ())")
    );
}

#[test]
fn outside_reference() {
    let h: OTelHeadersAttributes = syn::parse_str("&cfg.headers").unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Reference(_))));
    assert!(
        quote!(#h)
            .to_string()
            .contains("into_iter (& cfg . headers)")
    );
}

#[test]
fn outside_macro() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"vec![("a", "b")]"#).unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Macro(_))));
    assert!(quote!(#h).to_string().contains("into_iter"));
}

#[test]
fn outside_array_of_tuples_by_reference() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"&[("a", "b"), ("c", "d")]"#).unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Reference(_))));
    assert!(h.as_pairs().is_none());
}

#[test]
fn outside_tuple_expression() {
    let h: OTelHeadersAttributes = syn::parse_str(r#"("a", "b")"#).unwrap();
    assert!(matches!(h.as_expr(), Some(Expr::Tuple(_))));
}

#[test]
fn outside_expression_is_not_converted_per_element_at_macro_time() {
    let h: OTelHeadersAttributes = syn::parse_str("headers").unwrap();
    assert!(!quote!(#h).to_string().contains("String :: from"));
}

// ---------- errors ----------

#[test]
fn error_integer_key() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[(1, "b")]"#).unwrap_err();
    assert!(
        e.to_string()
            .contains("header key must be a string literal")
    );
}

#[test]
fn error_integer_value() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", 1)]"#).unwrap_err();
    assert!(
        e.to_string()
            .contains("header value must be a string literal")
    );
}

#[test]
fn error_bool_value() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", true)]"#).unwrap_err();
    assert!(
        e.to_string()
            .contains("header value must be a string literal")
    );
}

#[test]
fn error_float_value() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", 1.5)]"#).unwrap_err();
    assert!(
        e.to_string()
            .contains("header value must be a string literal")
    );
}

#[test]
fn error_char_value() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", 'x')]"#).unwrap_err();
    assert!(
        e.to_string()
            .contains("header value must be a string literal")
    );
}

#[test]
fn error_byte_string_value() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", b"x")]"#).unwrap_err();
    assert!(
        e.to_string()
            .contains("header value must be a string literal")
    );
}

#[test]
fn error_empty_pair() {
    let e = syn::parse_str::<OTelHeadersAttributes>("[()]").unwrap_err();
    assert!(e.to_string().contains("found an empty pair"));
}

#[test]
fn error_one_element_pair() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a")]"#).unwrap_err();
    assert!(e.to_string().contains("found only one element"));
}

#[test]
fn error_missing_value_after_comma() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a",)]"#).unwrap_err();
    assert!(e.to_string().contains("missing the value"));
}

#[test]
fn error_three_element_pair() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", "b", "c")]"#).unwrap_err();
    assert!(e.to_string().contains("expected exactly two elements"));
}

#[test]
fn error_missing_comma_between_key_and_value() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a" "b")]"#).unwrap_err();
    assert!(e.to_string().contains("expected `,`"));
}

#[test]
fn error_entry_not_parenthesized() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"["a", "b"]"#).unwrap_err();
    assert!(e.to_string().contains("expected a (key, value) pair"));
}

#[test]
fn error_old_nested_array_form() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[["a", "b"]]"#).unwrap_err();
    assert!(e.to_string().contains("expected a (key, value) pair"));
}

#[test]
fn error_mixed_valid_and_bracketed_entry() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#"[("a", "b"), ["c", "d"]]"#).unwrap_err();
    assert!(e.to_string().contains("expected a (key, value) pair"));
}

#[test]
fn error_missing_comma_between_entries() {
    assert!(syn::parse_str::<OTelHeadersAttributes>(r#"[("a", "b") ("c", "d")]"#).is_err());
}

#[test]
fn error_outside_string_literal() {
    let e = syn::parse_str::<OTelHeadersAttributes>(r#""abc""#).unwrap_err();
    assert!(e.to_string().contains("found a literal"));
}

#[test]
fn error_outside_integer_literal() {
    let e = syn::parse_str::<OTelHeadersAttributes>("1").unwrap_err();
    assert!(e.to_string().contains("found a literal"));
}

#[test]
fn error_empty_input() {
    assert!(syn::parse_str::<OTelHeadersAttributes>("").is_err());
}

#[test]
fn error_trailing_tokens() {
    assert!(syn::parse_str::<OTelHeadersAttributes>(r#"[("a", "b")] extra"#).is_err());
    assert!(syn::parse_str::<OTelHeadersAttributes>("headers extra").is_err());
}
