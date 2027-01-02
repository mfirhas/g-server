use quote::{ToTokens, quote};

use super::super::types::{bool_expr::BoolExpr, duration_expr::DurationExpr, str_expr::StrExpr};
use super::metrics::{Metrics, OTelMetrics};
use super::otel::otel_headers_attributes::OTelHeadersAttributes;

// Input syntax of types defined outside metrics. Adjust these if a type expects something else.
const SYSTEM_METRICS: &str = "{}";
const APP_METRICS: &str = "{}";
const PROMETHEUS: &str = "{}";
const INIT_FN: &str = "path::to::init";
const TEMPORALITY: &str = "cumulative";
const AGGREGATION: &str = "{ record_min_max: true }";
const TRANSPORT: &str = "http";

// ------------------------------------------ Metrics ------------------------------------------

#[test]
fn metrics_empty_block_leaves_every_field_unset() {
    let m: Metrics = syn::parse_str("{}").unwrap();

    assert!(m.enable.is_none());
    assert!(m.system_metrics.is_none());
    assert!(m.app_metrics.is_none());
    assert!(m.prometheus.is_none());
    assert!(m.init_fn.is_none());
    assert!(m.otel.is_none());
}

#[test]
fn metrics_parses_every_field() {
    let input = format!(
        "{{ enable: true, system_metrics: {SYSTEM_METRICS}, app_metrics: {APP_METRICS}, \
         prometheus: {PROMETHEUS}, init_fn: {INIT_FN}, otel: {{}} }}"
    );
    let m: Metrics = syn::parse_str(&input).unwrap();

    assert!(m.enable.is_some());
    assert!(m.system_metrics.is_some());
    assert!(m.app_metrics.is_some());
    assert!(m.prometheus.is_some());
    assert!(m.init_fn.is_some());
    assert!(m.otel.is_some());
}

#[test]
fn metrics_commas_are_optional() {
    for input in [
        "{ enable: true, otel: {} }",
        "{ enable: true otel: {} }",
        "{ enable: true, otel: {}, }",
    ] {
        let m: Metrics = syn::parse_str(input).unwrap();

        assert!(m.enable.is_some(), "{input}");
        assert!(m.otel.is_some(), "{input}");
    }
}

#[test]
fn metrics_repeated_key_last_wins() {
    let m: Metrics = syn::parse_str("{ enable: true, enable: false }").unwrap();
    let expected: BoolExpr = syn::parse_str("false").unwrap();

    assert_eq!(
        m.enable.unwrap().to_token_stream().to_string(),
        expected.to_token_stream().to_string()
    );
}

#[test]
fn metrics_rejects_unknown_field() {
    let err = syn::parse_str::<Metrics>("{ enabled: true }")
        .err()
        .unwrap();

    assert_eq!(
        err.to_string(),
        "unknown metrics field `enabled`, expected one of: enable, system_metrics, \
         app_metrics, prometheus, init_fn, otel"
    );
}

#[test]
fn metrics_rejects_malformed_input() {
    for input in [
        "",
        "enable: true",
        "{ enable true }",
        "{ enable: }",
        "{ \"enable\": true }",
        "{ otel: true }",
    ] {
        assert!(syn::parse_str::<Metrics>(input).is_err(), "{input}");
    }
}

#[test]
fn metrics_empty_block_emits_only_default() {
    let m: Metrics = syn::parse_str("{}").unwrap();

    let expected = quote! {{
        #[allow(unused_mut)]
        let mut __metrics = <::g_server::__gen::config::metrics::Metrics as ::core::default::Default>::default();
        __metrics
    }};

    assert_eq!(m.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn metrics_emits_assignments_in_declaration_order() {
    let input = format!(
        "{{ init_fn: {INIT_FN}, prometheus: {PROMETHEUS}, app_metrics: {APP_METRICS}, \
         system_metrics: {SYSTEM_METRICS}, enable: true }}"
    );
    let m: Metrics = syn::parse_str(&input).unwrap();

    let enable = m.enable.as_ref().unwrap();
    let system_metrics = m.system_metrics.as_ref().unwrap();
    let app_metrics = m.app_metrics.as_ref().unwrap();
    let prometheus = m.prometheus.as_ref().unwrap();
    let init_fn = m.init_fn.as_ref().unwrap();
    let expected = quote! {{
        #[allow(unused_mut)]
        let mut __metrics = <::g_server::__gen::config::metrics::Metrics as ::core::default::Default>::default();
        __metrics.enable = #enable;
        __metrics.system_metrics = #system_metrics;
        __metrics.app_metrics = #app_metrics;
        __metrics.prometheus = #prometheus;
        __metrics.init_fn = #init_fn;
        __metrics
    }};

    assert_eq!(m.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn metrics_wraps_otel_in_some() {
    let m: Metrics = syn::parse_str("{ otel: {} }").unwrap();

    let otel = m.otel.as_ref().unwrap();
    let expected = quote! {{
        #[allow(unused_mut)]
        let mut __metrics = <::g_server::__gen::config::metrics::Metrics as ::core::default::Default>::default();
        __metrics.otel = ::core::option::Option::Some(#otel);
        __metrics
    }};

    assert_eq!(m.to_token_stream().to_string(), expected.to_string());
}

// ------------------------------------------ OTelMetrics ------------------------------------------

#[test]
fn otel_metrics_empty_block_leaves_every_field_unset() {
    let o: OTelMetrics = syn::parse_str("{}").unwrap();

    assert!(o.enable.is_none());
    assert!(o.endpoint.is_none());
    assert!(o.temporality.is_none());
    assert!(o.aggregation.is_none());
    assert!(o.transport.is_none());
    assert!(o.headers.is_none());
    assert!(o.resource_attributes.is_none());
    assert!(o.scheduled_delay.is_none());
    assert!(o.export_timeout.is_none());
    assert!(o.flush_timeout.is_none());
}

#[test]
fn otel_metrics_parses_every_field_into_its_slot() {
    let input = format!(
        r#"{{
            enable: true,
            endpoint: "http://localhost:4318",
            temporality: {TEMPORALITY},
            aggregation: {AGGREGATION},
            transport: {TRANSPORT},
            headers: [("h", "1")],
            resource_attributes: [("r", "2")],
            scheduled_delay: 1s,
            export_timeout: 2s,
            flush_timeout: 3s,
        }}"#
    );
    let o: OTelMetrics = syn::parse_str(&input).unwrap();

    assert!(o.temporality.is_some());
    assert!(o.aggregation.is_some());
    assert!(o.transport.is_some());

    // Compare values so that swapped keys between same-typed fields are caught.
    let enable: BoolExpr = syn::parse_str("true").unwrap();
    let endpoint: StrExpr = syn::parse_str(r#""http://localhost:4318""#).unwrap();
    let headers: OTelHeadersAttributes = syn::parse_str(r#"[("h", "1")]"#).unwrap();
    let resource_attributes: OTelHeadersAttributes = syn::parse_str(r#"[("r", "2")]"#).unwrap();
    let scheduled_delay: DurationExpr = syn::parse_str("1s").unwrap();
    let export_timeout: DurationExpr = syn::parse_str("2s").unwrap();
    let flush_timeout: DurationExpr = syn::parse_str("3s").unwrap();

    assert_eq!(
        o.enable.unwrap().to_token_stream().to_string(),
        enable.to_token_stream().to_string()
    );
    assert_eq!(
        o.endpoint.unwrap().to_token_stream().to_string(),
        endpoint.to_token_stream().to_string()
    );
    assert_eq!(
        o.headers.unwrap().to_token_stream().to_string(),
        headers.to_token_stream().to_string()
    );
    assert_eq!(
        o.resource_attributes.unwrap().to_token_stream().to_string(),
        resource_attributes.to_token_stream().to_string()
    );
    assert_eq!(
        o.scheduled_delay.unwrap().to_token_stream().to_string(),
        scheduled_delay.to_token_stream().to_string()
    );
    assert_eq!(
        o.export_timeout.unwrap().to_token_stream().to_string(),
        export_timeout.to_token_stream().to_string()
    );
    assert_eq!(
        o.flush_timeout.unwrap().to_token_stream().to_string(),
        flush_timeout.to_token_stream().to_string()
    );
}

#[test]
fn otel_metrics_commas_are_optional() {
    for input in [
        "{ enable: true, flush_timeout: 1s }",
        "{ enable: true flush_timeout: 1s }",
        "{ enable: true, flush_timeout: 1s, }",
    ] {
        let o: OTelMetrics = syn::parse_str(input).unwrap();

        assert!(o.enable.is_some(), "{input}");
        assert!(o.flush_timeout.is_some(), "{input}");
    }
}

#[test]
fn otel_metrics_repeated_key_last_wins() {
    let o: OTelMetrics = syn::parse_str("{ flush_timeout: 1s, flush_timeout: 9s }").unwrap();
    let expected: DurationExpr = syn::parse_str("9s").unwrap();

    assert_eq!(
        o.flush_timeout.unwrap().to_token_stream().to_string(),
        expected.to_token_stream().to_string()
    );
}

#[test]
fn otel_metrics_rejects_unknown_field() {
    // `buffered` is valid for otel logging, but not for otel metrics.
    let err = syn::parse_str::<OTelMetrics>("{ buffered: true }")
        .err()
        .unwrap();

    assert_eq!(
        err.to_string(),
        "unknown otel metrics field `buffered`, expected one of: enable, endpoint, \
         temporality, aggregation, transport, headers, resource_attributes, \
         scheduled_delay, export_timeout, flush_timeout"
    );
}

#[test]
fn otel_metrics_rejects_malformed_input() {
    for input in ["", "enable: true", "{ enable true }", "{ enable: }"] {
        assert!(syn::parse_str::<OTelMetrics>(input).is_err(), "{input}");
    }
}

#[test]
fn otel_metrics_empty_block_emits_only_default() {
    let o: OTelMetrics = syn::parse_str("{}").unwrap();

    let expected = quote! {{
        #[allow(unused_mut)]
        let mut __otel = <::g_server::__gen::config::metrics::OTelMetrics as ::core::default::Default>::default();
        __otel
    }};

    assert_eq!(o.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn otel_metrics_emits_every_assignment() {
    let input = format!(
        r#"{{
            enable: true,
            endpoint: "http://localhost:4318",
            temporality: {TEMPORALITY},
            aggregation: {AGGREGATION},
            transport: {TRANSPORT},
            headers: [("h", "1")],
            resource_attributes: [("r", "2")],
            scheduled_delay: 1s,
            export_timeout: 2s,
            flush_timeout: 3s,
        }}"#
    );
    let o: OTelMetrics = syn::parse_str(&input).unwrap();

    let enable = o.enable.as_ref().unwrap();
    let endpoint = o.endpoint.as_ref().unwrap();
    let temporality = o.temporality.as_ref().unwrap();
    let aggregation = o.aggregation.as_ref().unwrap();
    let transport = o.transport.as_ref().unwrap();
    let headers = o.headers.as_ref().unwrap();
    let resource_attributes = o.resource_attributes.as_ref().unwrap();
    let scheduled_delay = o.scheduled_delay.as_ref().unwrap();
    let export_timeout = o.export_timeout.as_ref().unwrap();
    let flush_timeout = o.flush_timeout.as_ref().unwrap();
    let expected = quote! {{
        #[allow(unused_mut)]
        let mut __otel = <::g_server::__gen::config::metrics::OTelMetrics as ::core::default::Default>::default();
        __otel.enable = #enable;
        __otel.endpoint = #endpoint;
        __otel.temporality = #temporality;
        __otel.aggregation = #aggregation;
        __otel.transport = #transport;
        __otel.headers = #headers;
        __otel.resource_attributes = #resource_attributes;
        __otel.scheduled_delay = #scheduled_delay;
        __otel.export_timeout = #export_timeout;
        __otel.flush_timeout = #flush_timeout;
        __otel
    }};

    assert_eq!(o.to_token_stream().to_string(), expected.to_string());
}
