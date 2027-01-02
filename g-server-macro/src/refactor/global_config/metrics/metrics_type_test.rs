use super::metrics_type::MetricType;
use quote::quote;
use syn::Expr;

#[test]
fn literals_emit_variant() {
    for (src, v) in [
        ("gauge", quote!(Gauge)),
        ("COUNTER", quote!(Counter)),
        ("HistoGram", quote!(Histogram)),
        (r#""gauge""#, quote!(Gauge)),
        (r#""Counter""#, quote!(Counter)),
        (r#""HISTOGRAM""#, quote!(Histogram)),
    ] {
        let metric = syn::parse_str::<MetricType>(src).unwrap();
        let out = quote!(#metric);
        let want = quote!(::g_server::__gen::config::metrics::MetricType::#v);
        assert_eq!(out.to_string(), want.to_string(), "{src}");
    }
}

#[test]
fn expressions_are_matched_at_runtime() {
    for src in [
        "my_kind",
        "r#counter",
        "config::KIND",
        "self.kind",
        "kind()",
        "cfg.kind()",
        "&self.kind",
    ] {
        let metric = syn::parse_str::<MetricType>(src).unwrap();
        let out = quote!(#metric).to_string();
        let expr: Expr = syn::parse_str(src).unwrap();
        assert!(out.starts_with("match"), "{src}");
        assert!(out.contains(&quote!(&(#expr)).to_string()), "{src}");
    }
}

#[test]
fn invalid_input_is_rejected() {
    for src in [
        r#""summary""#,
        r#"&"summary""#,
        "12",
        "true",
        "'c'",
        "a + b",
        "-x",
        "!x",
        "x as u8",
        "(counter)",
        "x[0]",
        "x?",
        "{ x }",
        "m!()",
        "if a { b } else { c }",
        "|| x",
        "&(a + b)",
        "counter,",
    ] {
        assert!(syn::parse_str::<MetricType>(src).is_err(), "{src}");
    }
}
