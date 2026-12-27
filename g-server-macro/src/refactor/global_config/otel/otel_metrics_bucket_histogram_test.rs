use super::super::super::types::{bool_expr::BoolExpr, list_f64_expr::ListF64Expr};
use super::otel_metrics_bucket_histogram::BucketHistogram;
use quote::{ToTokens, quote};

#[test]
fn bucket_histogram_parses_fields() {
    for (src, boundaries, record_min_max) in [
        ("{}", false, false),
        ("{ boundaries: [1, 2] }", true, false),
        ("{ record_min_max: true }", false, true),
        ("{ boundaries: [1, 2], record_min_max: true }", true, true),
        ("{ record_min_max: true, boundaries: [1, 2], }", true, true),
        ("{ boundaries: BOUNDS record_min_max: false }", true, true),
    ] {
        let got = syn::parse_str::<BucketHistogram>(src).unwrap();
        assert_eq!(got.boundaries.is_some(), boundaries, "input: {src}");
        assert_eq!(got.record_min_max.is_some(), record_min_max, "input: {src}");
    }
}

#[test]
fn bucket_histogram_empty_emits_default() {
    let got = syn::parse_str::<BucketHistogram>("{}")
        .unwrap()
        .to_token_stream();
    let want = quote!(
        <::g_server::__gen::config::metrics::BucketHistogram as ::core::default::Default>::default(
        )
    );
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn bucket_histogram_emits_default_then_assignments() {
    let got = syn::parse_str::<BucketHistogram>("{ record_min_max: false, boundaries: [1, 2] }")
        .unwrap()
        .to_token_stream();
    let boundaries = syn::parse_str::<ListF64Expr>("[1, 2]").unwrap();
    let record_min_max = syn::parse_str::<BoolExpr>("false").unwrap();
    let want = quote! {{
        let mut __histogram =
            <::g_server::__gen::config::metrics::BucketHistogram as ::core::default::Default>::default();
        __histogram.boundaries = #boundaries;
        __histogram.record_min_max = #record_min_max;
        __histogram
    }};
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn bucket_histogram_accepts_non_literal_values() {
    for (boundaries, record_min_max) in [
        ("BOUNDS", "RECORD"),
        ("crate::BOUNDS", "crate::RECORD"),
        ("cfg.bounds", "cfg.record"),
        ("bounds()", "record()"),
        ("cfg.bounds()", "cfg.record()"),
        ("&cfg.bounds", "&cfg.record"),
        ("[A, cfg.min, min(), cfg.max(), &B]", "RECORD"),
    ] {
        let src = format!("{{ boundaries: {boundaries}, record_min_max: {record_min_max} }}");
        let got = syn::parse_str::<BucketHistogram>(&src)
            .unwrap()
            .to_token_stream();
        let boundaries = syn::parse_str::<ListF64Expr>(boundaries).unwrap();
        let record_min_max = syn::parse_str::<BoolExpr>(record_min_max).unwrap();
        let want = quote! {{
            let mut __histogram =
                <::g_server::__gen::config::metrics::BucketHistogram as ::core::default::Default>::default();
            __histogram.boundaries = #boundaries;
            __histogram.record_min_max = #record_min_max;
            __histogram
        }};
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn bucket_histogram_repeated_keys_overwrite() {
    let got = syn::parse_str::<BucketHistogram>(
        "{ boundaries: [1], record_min_max: true, boundaries: [2], record_min_max: false }",
    )
    .unwrap()
    .to_token_stream();
    let want = syn::parse_str::<BucketHistogram>("{ boundaries: [2], record_min_max: false }")
        .unwrap()
        .to_token_stream();
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn bucket_histogram_rejects_unknown_key() {
    let err = syn::parse_str::<BucketHistogram>("{ buckets: [1] }")
        .err()
        .unwrap();
    assert_eq!(
        err.to_string(),
        "unknown key, expected: boundaries or record_min_max"
    );
}

#[test]
fn bucket_histogram_rejects_malformed_input() {
    for src in [
        "",
        "boundaries: [1]",
        "[boundaries: [1]]",
        "{ boundaries }",
        "{ boundaries: }",
        "{ boundaries = [1] }",
        "{ : [1] }",
        "{ , }",
        "{ boundaries: [a + b] }",
        "{} {}",
    ] {
        assert!(
            syn::parse_str::<BucketHistogram>(src).is_err(),
            "input: {src}"
        );
    }
}
