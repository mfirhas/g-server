use super::super::super::types::bool_expr::BoolExpr;
use super::prometheus::Prometheus;
use quote::{ToTokens, quote};

#[test]
fn parses_empty_block() {
    let parsed = syn::parse_str::<Prometheus>("{}").unwrap();
    assert!(parsed.enable.is_none());
    assert!(parsed.endpoint.is_none());
}

#[test]
fn parses_all_fields() {
    let parsed = syn::parse_str::<Prometheus>(r#"{ enable: true, endpoint: "a" }"#).unwrap();
    assert!(parsed.enable.is_some());
    assert!(parsed.endpoint.is_some());
}

#[test]
fn parses_without_commas() {
    let parsed = syn::parse_str::<Prometheus>(r#"{ enable: true endpoint: "a" }"#).unwrap();
    assert!(parsed.enable.is_some());
    assert!(parsed.endpoint.is_some());
}

#[test]
fn parses_trailing_comma() {
    let parsed = syn::parse_str::<Prometheus>("{ enable: true, }").unwrap();
    assert!(parsed.enable.is_some());
    assert!(parsed.endpoint.is_none());
}

#[test]
fn duplicate_fields_overwrite() {
    let actual = syn::parse_str::<Prometheus>(
        r#"{ enable: true, endpoint: "a", enable: false, endpoint: "b" }"#,
    )
    .unwrap();
    let expected = syn::parse_str::<Prometheus>(r#"{ enable: false, endpoint: "b" }"#).unwrap();
    assert_eq!(
        actual.to_token_stream().to_string(),
        expected.to_token_stream().to_string(),
    );
}

#[test]
fn defaults_without_assignments() {
    let parsed = syn::parse_str::<Prometheus>("{}").unwrap();
    let expected = quote! {{
        let mut __prometheus =
            <::g_server::__gen::config::metrics::Prometheus as ::core::default::Default>::default();
        __prometheus
    }};
    assert_eq!(parsed.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn assigns_only_given_fields() {
    let parsed = syn::parse_str::<Prometheus>("{ enable: true }").unwrap();
    let enable = syn::parse_str::<BoolExpr>("true").unwrap();
    let expected = quote! {{
        let mut __prometheus =
            <::g_server::__gen::config::metrics::Prometheus as ::core::default::Default>::default();
        __prometheus.enable = #enable;
        __prometheus
    }};
    assert_eq!(parsed.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn rejects_unknown_field() {
    assert!(syn::parse_str::<Prometheus>("{ port: 9090 }").is_err());
}

#[test]
fn rejects_missing_colon() {
    assert!(syn::parse_str::<Prometheus>("{ enable true }").is_err());
}

#[test]
fn rejects_missing_value() {
    assert!(syn::parse_str::<Prometheus>("{ enable: }").is_err());
}

#[test]
fn rejects_missing_braces() {
    assert!(syn::parse_str::<Prometheus>("enable: true").is_err());
}
