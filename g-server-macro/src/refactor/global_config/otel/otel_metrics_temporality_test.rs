use super::otel_metrics_temporality::Temporality;
use quote::{ToTokens, quote};
use syn::Expr;

#[test]
fn temporality_literals_emit_variant() {
    for (src, want) in [
        ("cumulative", quote!(Cumulative)),
        ("delta", quote!(Delta)),
        ("CUMULATIVE", quote!(Cumulative)),
        ("Delta", quote!(Delta)),
        (r#""cumulative""#, quote!(Cumulative)),
        (r#""DeLtA""#, quote!(Delta)),
        (r#"" delta ""#, quote!(Delta)),
    ] {
        let got = syn::parse_str::<Temporality>(src)
            .unwrap()
            .to_token_stream();
        let want = quote!(::g_server::__gen::config::metrics::Temporality::#want);
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn temporality_default_is_cumulative() {
    let got = Temporality::default().to_token_stream();
    let want = quote!(::g_server::__gen::config::metrics::Temporality::Cumulative);
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn temporality_expressions_resolve_at_runtime() {
    for src in [
        "value",
        "crate::DELTA",
        "Temporality::Delta",
        "cfg.temporality",
        "temporality()",
        "cfg.temporality()",
        "&delta",
        "&\"delta\"",
    ] {
        let got = syn::parse_str::<Temporality>(src)
            .unwrap()
            .to_token_stream();
        let expr: Expr = syn::parse_str(src).unwrap();
        let head = quote!(match ::core::convert::AsRef::<str>::as_ref(&(#expr)).trim());
        assert!(
            got.to_string().starts_with(&head.to_string()),
            "input: {src}, got: {got}"
        );
    }
}

#[test]
fn temporality_rejects_unknown_literal() {
    for src in [r#""gauge""#, r#""""#, r#"&"gauge""#] {
        let err = syn::parse_str::<Temporality>(src).err().unwrap();
        assert_eq!(
            err.to_string(),
            "invalid temporality, expected: cumulative or delta",
            "input: {src}"
        );
    }
}

#[test]
fn temporality_rejects_unsupported_expressions() {
    for src in [
        "1",
        "true",
        "a + b",
        "[delta]",
        "(delta)",
        "delta!()",
        "{ delta }",
    ] {
        let err = syn::parse_str::<Temporality>(src).err().unwrap();
        assert!(
            err.to_string()
                .starts_with("invalid temporality, expected: cumulative, delta,"),
            "input: {src}, got: {err}"
        );
    }
}
