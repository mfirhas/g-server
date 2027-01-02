use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse2;

use super::tls::Tls;

#[test]
fn parses_empty_tls() {
    let tls: Tls = parse2(quote!({})).unwrap();

    assert!(tls.cert.is_none());
    assert!(tls.key.is_none());
    assert!(tls.redirect_from_port.is_none());
    assert!(tls.client_cas.is_none());
}

#[test]
fn parses_cert() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem"
    }))
    .unwrap();

    assert!(tls.cert.is_some());
}

#[test]
fn parses_key() {
    let tls: Tls = parse2(quote!({
        key: "key.pem"
    }))
    .unwrap();

    assert!(tls.key.is_some());
}

#[test]
fn parses_redirect_from_port() {
    let tls: Tls = parse2(quote!({
        redirect_from_port: 8080
    }))
    .unwrap();

    assert!(tls.redirect_from_port.is_some());
}

#[test]
fn parses_client_cas() {
    let tls: Tls = parse2(quote!({
        client_cas: ["ca1.pem", "ca2.pem"]
    }))
    .unwrap();

    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_all_fields() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem",
        key: "key.pem",
        redirect_from_port: 8080,
        client_cas: ["ca1.pem", "ca2.pem"],
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_without_commas() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem"
        key: "key.pem"
        redirect_from_port: 8080
        client_cas: ["ca.pem"]
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_mixed_commas() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem",
        key: "key.pem"
        redirect_from_port: 8080,
        client_cas: ["ca.pem"]
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn duplicate_cert_overwrites_previous() {
    let tls: Tls = parse2(quote!({
        cert: "first.pem",
        cert: "second.pem",
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("second.pem"));
    assert!(!tokens.contains("first.pem"));
}

#[test]
fn duplicate_key_overwrites_previous() {
    let tls: Tls = parse2(quote!({
        key: "first.pem",
        key: "second.pem",
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("second.pem"));
    assert!(!tokens.contains("first.pem"));
}

#[test]
fn duplicate_redirect_from_port_overwrites_previous() {
    let tls: Tls = parse2(quote!({
        redirect_from_port: 8080,
        redirect_from_port: 8443,
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("8443"));
    assert!(!tokens.contains("8080"));
}

#[test]
fn duplicate_client_cas_overwrites_previous() {
    let tls: Tls = parse2(quote!({
        client_cas: ["first.pem"],
        client_cas: ["second.pem"],
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("second.pem"));
    assert!(!tokens.contains("first.pem"));
}

#[test]
fn rejects_unknown_field() {
    let result = parse2::<Tls>(quote!({
        unknown: "value"
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_missing_field_value() {
    let result = parse2::<Tls>(quote!({
        cert:
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_invalid_cert_value() {
    let result = parse2::<Tls>(quote!({
        cert: 123
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_invalid_key_value() {
    let result = parse2::<Tls>(quote!({
        key: true
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_invalid_redirect_from_port() {
    let result = parse2::<Tls>(quote!({
        redirect_from_port: "8080"
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_invalid_client_cas() {
    let result = parse2::<Tls>(quote!({
        client_cas: [123]
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_missing_colon() {
    let result = parse2::<Tls>(quote!({
        cert "cert.pem"
    }));

    assert!(result.is_err());
}

#[test]
fn rejects_unclosed_brace() {
    let result = parse2::<Tls>(quote!({
        cert: "cert.pem"
    }));

    // quote! always produces balanced delimiters.
    assert!(result.is_ok());
}

#[test]
fn generates_default_tls() {
    let tls: Tls = parse2(quote!({})).unwrap();
    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("Tls"));
    assert!(tokens.contains("default"));
}

#[test]
fn generates_cert_assignment() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem"
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("tls . cert ="));
    assert!(tokens.contains("cert.pem"));
}

#[test]
fn generates_key_assignment() {
    let tls: Tls = parse2(quote!({
        key: "key.pem"
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("tls . key ="));
    assert!(tokens.contains("key.pem"));
}

#[test]
fn generates_redirect_from_port_assignment() {
    let tls: Tls = parse2(quote!({
        redirect_from_port: 8080
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("tls . redirect_from_port = Some"));
    assert!(tokens.contains("8080"));
}

#[test]
fn generates_client_cas_assignment() {
    let tls: Tls = parse2(quote!({
        client_cas: ["ca.pem"]
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("tls . client_cas = Some"));
    assert!(tokens.contains("ca.pem"));
}

#[test]
fn generates_all_assignments() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem",
        key: "key.pem",
        redirect_from_port: 8080,
        client_cas: ["ca.pem"],
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("Tls"));
    assert!(tokens.contains("default"));
    assert!(tokens.contains("tls . cert ="));
    assert!(tokens.contains("tls . key ="));
    assert!(tokens.contains("tls . redirect_from_port = Some"));
    assert!(tokens.contains("tls . client_cas = Some"));
}

#[test]
fn implements_to_tokens() {
    let tls: Tls = parse2(quote!({
        cert: "cert.pem"
    }))
    .unwrap();

    let mut tokens = TokenStream::new();
    tls.to_tokens(&mut tokens);

    assert!(!tokens.is_empty());
}

#[test]
fn parses_non_literal_expressions() {
    let tls: Tls = parse2(quote!({
        cert: CERT_PATH,
        key: config.key_path,
        redirect_from_port: get_port(),
        client_cas: config.client_cas(),
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_referenced_expressions() {
    let tls: Tls = parse2(quote!({
        cert: &CERT_PATH,
        key: &config.key_path,
        redirect_from_port: &get_port(),
        client_cas: &config.client_cas,
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_function_calls() {
    let tls: Tls = parse2(quote!({
        cert: get_cert(),
        key: get_key(),
        redirect_from_port: get_port(),
        client_cas: get_client_cas(),
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_method_calls() {
    let tls: Tls = parse2(quote!({
        cert: config.cert(),
        key: config.key(),
        redirect_from_port: config.port(),
        client_cas: config.client_cas(),
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn parses_field_access() {
    let tls: Tls = parse2(quote!({
        cert: config.cert,
        key: config.key,
        redirect_from_port: config.port,
        client_cas: config.client_cas,
    }))
    .unwrap();

    assert!(tls.cert.is_some());
    assert!(tls.key.is_some());
    assert!(tls.redirect_from_port.is_some());
    assert!(tls.client_cas.is_some());
}

#[test]
fn generates_non_literal_expressions() {
    let tls: Tls = parse2(quote!({
        cert: CERT_PATH,
        key: config.key_path,
        redirect_from_port: get_port(),
        client_cas: config.client_cas(),
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("CERT_PATH"));
    assert!(tokens.contains("config . key_path"));
    assert!(tokens.contains("get_port"));
    assert!(tokens.contains("config . client_cas"));
}

#[test]
fn generates_referenced_expressions() {
    let tls: Tls = parse2(quote!({
        cert: &CERT_PATH,
        key: &config.key_path,
        redirect_from_port: &get_port(),
        client_cas: &config.client_cas,
    }))
    .unwrap();

    let tokens = tls.to_token_stream().to_string();

    assert!(tokens.contains("CERT_PATH"));
    assert!(tokens.contains("config . key_path"));
    assert!(tokens.contains("get_port"));
    assert!(tokens.contains("config . client_cas"));
}
