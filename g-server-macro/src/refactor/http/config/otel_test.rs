use quote::{ToTokens, quote};

use super::super::super::types::str_expr::StrExpr;
use super::otel::OTel;

#[test]
fn otel_empty_block_leaves_every_field_unset() {
    let o: OTel = syn::parse_str("{}").unwrap();

    assert!(o.service_name.is_none());
    assert!(o.service_version.is_none());
    assert!(o.environment.is_none());
}

#[test]
fn otel_parses_every_field_into_its_slot() {
    let o: OTel =
        syn::parse_str(r#"{ environment: "prod", service_version: "1.0.0", service_name: "svc" }"#)
            .unwrap();
    let service_name: StrExpr = syn::parse_str(r#""svc""#).unwrap();
    let service_version: StrExpr = syn::parse_str(r#""1.0.0""#).unwrap();
    let environment: StrExpr = syn::parse_str(r#""prod""#).unwrap();

    assert_eq!(
        o.service_name.unwrap().to_token_stream().to_string(),
        service_name.to_token_stream().to_string()
    );
    assert_eq!(
        o.service_version.unwrap().to_token_stream().to_string(),
        service_version.to_token_stream().to_string()
    );
    assert_eq!(
        o.environment.unwrap().to_token_stream().to_string(),
        environment.to_token_stream().to_string()
    );
}

#[test]
fn otel_commas_are_optional() {
    for input in [
        r#"{ service_name: "svc", environment: "prod" }"#,
        r#"{ service_name: "svc" environment: "prod" }"#,
        r#"{ service_name: "svc", environment: "prod", }"#,
    ] {
        let o: OTel = syn::parse_str(input).unwrap();

        assert!(o.service_name.is_some(), "{input}");
        assert!(o.environment.is_some(), "{input}");
    }
}

#[test]
fn otel_repeated_key_last_wins() {
    let o: OTel = syn::parse_str(r#"{ service_name: "old", service_name: "new" }"#).unwrap();
    let expected: StrExpr = syn::parse_str(r#""new""#).unwrap();

    assert_eq!(
        o.service_name.unwrap().to_token_stream().to_string(),
        expected.to_token_stream().to_string()
    );
}

#[test]
fn otel_rejects_unknown_field() {
    let err = syn::parse_str::<OTel>(r#"{ name: "svc" }"#).err().unwrap();

    assert_eq!(
        err.to_string(),
        "unknown otel field `name`, expected one of: service_name, service_version, environment"
    );
}

#[test]
fn otel_rejects_malformed_input() {
    for input in [
        "",
        r#"otel: { service_name: "svc" }"#,
        r#"service_name: "svc""#,
        r#"{ service_name "svc" }"#,
        r#"{ service_name: }"#,
        r#"{ "service_name": "svc" }"#,
        r#"{ service_name: "svc"; }"#,
        r#"{ , service_name: "svc" }"#,
        r#"{ service_name: "svc",, }"#,
    ] {
        assert!(syn::parse_str::<OTel>(input).is_err(), "{input}");
    }
}

#[test]
fn otel_empty_block_emits_only_default() {
    let o: OTel = syn::parse_str("{}").unwrap();

    let expected = quote! {
        <::g_server::__gen::http::config::otel::OTel as ::core::default::Default>::default()
    };

    assert_eq!(o.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn otel_emits_every_assignment_in_declaration_order() {
    let o: OTel =
        syn::parse_str(r#"{ environment: "prod", service_version: "1.0.0", service_name: "svc" }"#)
            .unwrap();

    let service_name = o.service_name.as_ref().unwrap();
    let service_version = o.service_version.as_ref().unwrap();
    let environment = o.environment.as_ref().unwrap();
    let expected = quote! {{
        let mut __otel = <::g_server::__gen::http::config::otel::OTel as ::core::default::Default>::default();
        __otel.service_name = #service_name;
        __otel.service_version = #service_version;
        __otel.environment = #environment;
        __otel
    }};

    assert_eq!(o.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn otel_emits_only_configured_fields() {
    let o: OTel = syn::parse_str(r#"{ service_version: "1.0.0" }"#).unwrap();

    let service_version = o.service_version.as_ref().unwrap();
    let expected = quote! {{
        let mut __otel = <::g_server::__gen::http::config::otel::OTel as ::core::default::Default>::default();
        __otel.service_version = #service_version;
        __otel
    }};

    assert_eq!(o.to_token_stream().to_string(), expected.to_string());
}
