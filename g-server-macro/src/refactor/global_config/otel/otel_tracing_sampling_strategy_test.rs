use super::otel_tracing_sampling_strategy::OTelTracingSamplingStrategy;
use quote::quote;
use syn::{Expr, ExprLit, Lit};

#[test]
fn otel_sampling_bare_always_on() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("always_on").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOn).to_string()
    );
}

#[test]
fn otel_sampling_bare_always_off() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("always_off").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOff).to_string()
    );
}

#[test]
fn otel_sampling_bare_parent_based_always_on() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("parent_based_always_on").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedAlwaysOn)
            .to_string()
    );
}

#[test]
fn otel_sampling_bare_parent_based_always_off() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("parent_based_always_off").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedAlwaysOff)
            .to_string()
    );
}

#[test]
fn otel_sampling_bare_ident_is_case_insensitive() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("ALWAYS_ON").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOn).to_string()
    );
    let s: OTelTracingSamplingStrategy = syn::parse_str("Always_Off").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOff).to_string()
    );
}

#[test]
fn otel_sampling_bare_ident_becomes_string_literal() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("always_on").unwrap();
    match s.as_expr() {
        Expr::Lit(ExprLit {
            lit: Lit::Str(l), ..
        }) => assert_eq!(l.value(), "always_on"),
        other => panic!("expected string literal, got {other:?}"),
    }
}

#[test]
fn otel_sampling_quoted_always_on() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""always_on""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOn).to_string()
    );
}

#[test]
fn otel_sampling_quoted_always_off() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""always_off""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOff).to_string()
    );
}

#[test]
fn otel_sampling_quoted_parent_based_always_on() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""parent_based_always_on""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedAlwaysOn)
            .to_string()
    );
}

#[test]
fn otel_sampling_quoted_parent_based_always_off() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""parent_based_always_off""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedAlwaysOff)
            .to_string()
    );
}

#[test]
fn otel_sampling_quoted_trims_and_ignores_case() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""  Always_On  ""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::AlwaysOn).to_string()
    );
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#"" Trace_Id_Ratio( 0.25 ) ""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio(0.25f64))
            .to_string()
    );
}

#[test]
fn otel_sampling_quoted_trace_id_ratio() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""trace_id_ratio(0.5)""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio(0.5f64))
            .to_string()
    );
}

#[test]
fn otel_sampling_quoted_parent_based_trace_id_ratio() {
    let s: OTelTracingSamplingStrategy =
        syn::parse_str(r#""parent_based_trace_id_ratio(0.1)""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(
            ::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedTraceIdRatio(
                0.1f64
            )
        )
        .to_string()
    );
}

#[test]
fn otel_sampling_quoted_integer_ratio() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""trace_id_ratio(1)""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio(1f64))
            .to_string()
    );
}

#[test]
fn otel_sampling_quoted_out_of_range_ratio_is_accepted() {
    let s: OTelTracingSamplingStrategy = syn::parse_str(r#""trace_id_ratio(2.4)""#).unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio(2.4f64))
            .to_string()
    );
}

#[test]
fn otel_sampling_bare_call_trace_id_ratio() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("trace_id_ratio(2.4)").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(
            ::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio(
                (2.4) as f64
            )
        )
        .to_string()
    );
}

#[test]
fn otel_sampling_bare_call_parent_based_trace_id_ratio() {
    let s: OTelTracingSamplingStrategy =
        syn::parse_str("parent_based_trace_id_ratio(0.5)").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(
            ::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedTraceIdRatio(
                (0.5) as f64
            )
        )
        .to_string()
    );
}

#[test]
fn otel_sampling_bare_call_integer_argument() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("trace_id_ratio(1)").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(
            ::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio((1) as f64)
        )
        .to_string()
    );
}

#[test]
fn otel_sampling_bare_call_expression_argument() {
    let s: OTelTracingSamplingStrategy =
        syn::parse_str("parent_based_trace_id_ratio(RATE)").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(
            ::g_server::__gen::config::otel::OTelTracingSamplingStrategy::ParentBasedTraceIdRatio(
                (RATE) as f64
            )
        )
        .to_string()
    );
    let s: OTelTracingSamplingStrategy = syn::parse_str("trace_id_ratio(cfg.rate * 2.0)").unwrap();
    assert_eq!(
        quote!(#s).to_string(),
        quote!(
            ::g_server::__gen::config::otel::OTelTracingSamplingStrategy::TraceIdRatio(
                (cfg.rate * 2.0) as f64
            )
        )
        .to_string()
    );
}

#[test]
fn otel_sampling_bare_call_stays_a_call_expr() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("trace_id_ratio(0.5)").unwrap();
    assert!(matches!(s.as_expr(), Expr::Call(_)));
}

#[test]
fn otel_sampling_runtime_ident() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("my_strategy").unwrap();
    let out = quote!(#s).to_string();
    assert!(out.contains("AsRef"));
    assert!(out.contains("split_once"));
    assert!(!out.starts_with(":: g_server"));
}

#[test]
fn otel_sampling_runtime_unknown_ident_is_kept() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("foo").unwrap();
    assert!(matches!(s.as_expr(), Expr::Path(_)));
}

#[test]
fn otel_sampling_runtime_field() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("cfg.strategy").unwrap();
    assert!(quote!(#s).to_string().contains("AsRef"));
}

#[test]
fn otel_sampling_runtime_method_call() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("cfg.strategy()").unwrap();
    assert!(quote!(#s).to_string().contains("AsRef"));
}

#[test]
fn otel_sampling_runtime_other_function_call() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("build_strategy(0.5)").unwrap();
    let out = quote!(#s).to_string();
    assert!(out.contains("AsRef"));
    assert!(!out.starts_with(":: g_server"));
}

#[test]
fn otel_sampling_runtime_reference() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("&strategy").unwrap();
    assert!(quote!(#s).to_string().contains("AsRef"));
}

#[test]
fn otel_sampling_runtime_multi_segment_path() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("Strategy::DEFAULT").unwrap();
    assert!(quote!(#s).to_string().contains("AsRef"));
}

#[test]
fn otel_sampling_runtime_output_names_every_variant() {
    let s: OTelTracingSamplingStrategy = syn::parse_str("my_strategy").unwrap();
    let out = quote!(#s).to_string();
    for v in [
        "AlwaysOn",
        "AlwaysOff",
        "TraceIdRatio",
        "ParentBasedAlwaysOn",
        "ParentBasedAlwaysOff",
        "ParentBasedTraceIdRatio",
    ] {
        assert!(out.contains(v), "runtime match is missing {v}");
    }
}

#[test]
fn otel_sampling_error_unknown_string() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""sometimes""#).unwrap_err();
    assert!(e.to_string().contains("invalid OTel sampling strategy"));
}

#[test]
fn otel_sampling_error_empty_string() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""""#).unwrap_err();
    assert!(e.to_string().contains("invalid OTel sampling strategy"));
}

#[test]
fn otel_sampling_error_pascal_case_string() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""AlwaysOn""#).unwrap_err();
    assert!(e.to_string().contains("invalid OTel sampling strategy"));
}

#[test]
fn otel_sampling_error_missing_closing_paren() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""trace_id_ratio(0.5""#).unwrap_err();
    assert!(e.to_string().contains("missing closing"));
}

#[test]
fn otel_sampling_error_unit_variant_with_argument() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""always_on(1)""#).unwrap_err();
    assert!(e.to_string().contains("does not take an argument"));
}

#[test]
fn otel_sampling_error_ratio_without_argument_in_string() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""trace_id_ratio""#).unwrap_err();
    assert!(e.to_string().contains("requires a ratio"));
}

#[test]
fn otel_sampling_error_ratio_with_empty_argument() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""trace_id_ratio()""#).unwrap_err();
    assert!(e.to_string().contains("invalid ratio"));
}

#[test]
fn otel_sampling_error_ratio_not_a_number() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""trace_id_ratio(abc)""#).unwrap_err();
    assert!(e.to_string().contains("invalid ratio"));
}

#[test]
fn otel_sampling_error_ratio_nan() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""trace_id_ratio(nan)""#).unwrap_err();
    assert!(e.to_string().contains("finite"));
}

#[test]
fn otel_sampling_error_ratio_infinite() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>(r#""parent_based_trace_id_ratio(inf)""#)
        .unwrap_err();
    assert!(e.to_string().contains("finite"));
}

#[test]
fn otel_sampling_error_bare_ratio_ident_without_argument() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>("trace_id_ratio").unwrap_err();
    assert!(e.to_string().contains("requires a ratio"));
    let e =
        syn::parse_str::<OTelTracingSamplingStrategy>("parent_based_trace_id_ratio").unwrap_err();
    assert!(e.to_string().contains("requires a ratio"));
}

#[test]
fn otel_sampling_error_bare_call_without_arguments() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>("trace_id_ratio()").unwrap_err();
    assert!(e.to_string().contains("exactly one ratio argument"));
}

#[test]
fn otel_sampling_error_bare_call_with_two_arguments() {
    let e = syn::parse_str::<OTelTracingSamplingStrategy>("trace_id_ratio(0.5, 0.6)").unwrap_err();
    assert!(e.to_string().contains("exactly one ratio argument"));
}

#[test]
fn otel_sampling_error_input_is_not_an_expression() {
    assert!(syn::parse_str::<OTelTracingSamplingStrategy>("=>").is_err());
    assert!(syn::parse_str::<OTelTracingSamplingStrategy>("").is_err());
}
