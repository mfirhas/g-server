use super::global_config::GlobalConfig;
use super::global_config::graceful_shutdown::GracefulShutdown;
use super::global_config::logging::Logging;
use super::global_config::metrics::Metrics;
use super::global_config::tracing::Tracing;
use quote::{ToTokens, quote};
use syn::Expr;

// ---------------------------------------------------------------- parse

#[test]
fn global_empty_block_leaves_every_field_unset() {
    let c: GlobalConfig = syn::parse_str("{}").unwrap();

    assert!(c.graceful_shutdown.is_none());
    assert!(c.logging.is_none());
    assert!(c.tracing.is_none());
    assert!(c.metrics.is_none());
}

#[test]
fn global_graceful_shutdown_only() {
    let c: GlobalConfig = syn::parse_str("{ graceful_shutdown: {} }").unwrap();

    assert!(c.graceful_shutdown.is_some());
    assert!(c.logging.is_none());
    assert!(c.tracing.is_none());
    assert!(c.metrics.is_none());
}

#[test]
fn global_logging_only() {
    let c: GlobalConfig = syn::parse_str("{ logging: {} }").unwrap();

    assert!(c.graceful_shutdown.is_none());
    assert!(c.logging.is_some());
    assert!(c.tracing.is_none());
    assert!(c.metrics.is_none());
}

#[test]
fn global_tracing_only() {
    let c: GlobalConfig = syn::parse_str("{ tracing: {} }").unwrap();

    assert!(c.graceful_shutdown.is_none());
    assert!(c.logging.is_none());
    assert!(c.tracing.is_some());
    assert!(c.metrics.is_none());
}

#[test]
fn global_metrics_only() {
    let c: GlobalConfig = syn::parse_str("{ metrics: {} }").unwrap();

    assert!(c.graceful_shutdown.is_none());
    assert!(c.logging.is_none());
    assert!(c.tracing.is_none());
    assert!(c.metrics.is_some());
}

#[test]
fn global_commas_are_optional() {
    for input in [
        "{ graceful_shutdown: {}, logging: {}, tracing: {}, metrics: {} }",
        "{ graceful_shutdown: {} logging: {} tracing: {} metrics: {} }",
        "{ graceful_shutdown: {}, logging: {}, tracing: {}, metrics: {}, }",
        "{\n graceful_shutdown: {}\n logging: {}\n tracing: {}\n metrics: {}\n }",
    ] {
        let c: GlobalConfig = syn::parse_str(input).unwrap();

        assert!(c.graceful_shutdown.is_some(), "{input}");
        assert!(c.logging.is_some(), "{input}");
        assert!(c.tracing.is_some(), "{input}");
        assert!(c.metrics.is_some(), "{input}");
    }
}

#[test]
fn global_repeated_key_replaces_whole_block() {
    for (dup, last) in [
        (
            "{ graceful_shutdown: { enable: true }, graceful_shutdown: { timeout: 1s } }",
            "{ graceful_shutdown: { timeout: 1s } }",
        ),
        (
            "{ logging: { enable: true }, logging: { level: info } }",
            "{ logging: { level: info } }",
        ),
        (
            "{ tracing: { enable: true }, tracing: { level: info } }",
            "{ tracing: { level: info } }",
        ),
        (
            "{ metrics: { enable: true }, metrics: { otel: {} } }",
            "{ metrics: { otel: {} } }",
        ),
    ] {
        let a: GlobalConfig = syn::parse_str(dup).unwrap();
        let b: GlobalConfig = syn::parse_str(last).unwrap();

        assert_eq!(
            a.to_token_stream().to_string(),
            b.to_token_stream().to_string(),
            "{dup}"
        );
    }
}

// ---------------------------------------------------------------- errors

#[test]
fn global_rejects_unknown_key() {
    for key in ["foo", "log", "Logging", "otel", "enable", "global_config"] {
        let err = syn::parse_str::<GlobalConfig>(&format!("{{ {key}: {{}} }}"))
            .err()
            .unwrap();

        assert_eq!(
            err.to_string(),
            format!("unknown global config key `{key}`")
        );
    }
}

#[test]
fn global_rejects_unknown_key_after_valid_key() {
    let err = syn::parse_str::<GlobalConfig>("{ logging: {}, nope: {} }")
        .err()
        .unwrap();

    assert_eq!(err.to_string(), "unknown global config key `nope`");
}

#[test]
fn global_missing_colon_is_rejected() {
    let err = syn::parse_str::<GlobalConfig>("{ logging {} }")
        .err()
        .unwrap();

    assert!(err.to_string().contains("expected `:`"), "{err}");
}

#[test]
fn global_rejects_malformed_input() {
    for input in [
        "",
        "logging: {}",
        "[logging: {}]",
        "(logging: {})",
        "{ { logging: {} } }",
        "{ \"logging\": {} }",
        "{ , logging: {} }",
        "{ logging: }",
        "{ logging: true }",
        "{ tracing: [] }",
        "{ metrics: () }",
        "{ graceful_shutdown: 1 }",
        "{ logging: {} } extra",
        "global_config: { logging: {} }",
    ] {
        assert!(syn::parse_str::<GlobalConfig>(input).is_err(), "{input}");
    }
}

#[test]
fn global_propagates_nested_errors() {
    for (input, expected) in [
        (
            "{ graceful_shutdown: { nope: true } }",
            "unknown field `nope`",
        ),
        (
            "{ logging: { nope: true } }",
            "unknown logging field `nope`",
        ),
        (
            "{ tracing: { nope: true } }",
            "unknown tracing field `nope`",
        ),
        (
            "{ metrics: { nope: true } }",
            "unknown metrics field `nope`",
        ),
    ] {
        let err = syn::parse_str::<GlobalConfig>(input).err().unwrap();

        assert!(err.to_string().contains(expected), "{input}: {err}");
    }
}

// ------------------------------------------------------------ to_tokens

#[test]
fn global_empty_block_emits_default_with_no_assignments() {
    let c: GlobalConfig = syn::parse_str("{}").unwrap();

    assert_eq!(
        c.to_token_stream().to_string(),
        quote!({
            let mut config = ::g_server::__gen::global_config::GlobalConfig::default();
            config
        })
        .to_string()
    );
}

#[test]
fn global_graceful_shutdown_is_assigned_in_some() {
    let c: GlobalConfig = syn::parse_str("{ graceful_shutdown: { enable: true } }").unwrap();
    let v: GracefulShutdown = syn::parse_str("{ enable: true }").unwrap();

    assert_eq!(
        c.to_token_stream().to_string(),
        quote!({
            let mut config = ::g_server::__gen::global_config::GlobalConfig::default();
            config.graceful_shutdown = Some(#v);
            config
        })
        .to_string()
    );
}

#[test]
fn global_logging_is_assigned_in_some() {
    let c: GlobalConfig = syn::parse_str("{ logging: { enable: true } }").unwrap();
    let v: Logging = syn::parse_str("{ enable: true }").unwrap();

    assert_eq!(
        c.to_token_stream().to_string(),
        quote!({
            let mut config = ::g_server::__gen::global_config::GlobalConfig::default();
            config.logging = Some(#v);
            config
        })
        .to_string()
    );
}

#[test]
fn global_tracing_is_assigned_in_some() {
    let c: GlobalConfig = syn::parse_str("{ tracing: { enable: true } }").unwrap();
    let v: Tracing = syn::parse_str("{ enable: true }").unwrap();

    assert_eq!(
        c.to_token_stream().to_string(),
        quote!({
            let mut config = ::g_server::__gen::global_config::GlobalConfig::default();
            config.tracing = Some(#v);
            config
        })
        .to_string()
    );
}

#[test]
fn global_metrics_is_assigned_in_some() {
    let c: GlobalConfig = syn::parse_str("{ metrics: { enable: true } }").unwrap();
    let v: Metrics = syn::parse_str("{ enable: true }").unwrap();

    assert_eq!(
        c.to_token_stream().to_string(),
        quote!({
            let mut config = ::g_server::__gen::global_config::GlobalConfig::default();
            config.metrics = Some(#v);
            config
        })
        .to_string()
    );
}

#[test]
fn global_emits_in_declaration_order_regardless_of_input_order() {
    let c: GlobalConfig = syn::parse_str(
        "{ metrics: { enable: true }, tracing: { level: info }, \
         logging: { format: pretty }, graceful_shutdown: { timeout: 30s } }",
    )
    .unwrap();
    let graceful_shutdown: GracefulShutdown = syn::parse_str("{ timeout: 30s }").unwrap();
    let logging: Logging = syn::parse_str("{ format: pretty }").unwrap();
    let tracing: Tracing = syn::parse_str("{ level: info }").unwrap();
    let metrics: Metrics = syn::parse_str("{ enable: true }").unwrap();

    assert_eq!(
        c.to_token_stream().to_string(),
        quote!({
            let mut config = ::g_server::__gen::global_config::GlobalConfig::default();
            config.graceful_shutdown = Some(#graceful_shutdown);
            config.logging = Some(#logging);
            config.tracing = Some(#tracing);
            config.metrics = Some(#metrics);
            config
        })
        .to_string()
    );
}

#[test]
fn global_output_is_a_block_expression() {
    for input in [
        "{}",
        "{ graceful_shutdown: {}, logging: {}, tracing: {}, metrics: {} }",
    ] {
        let c: GlobalConfig = syn::parse_str(input).unwrap();
        let expr: Expr = syn::parse2(c.to_token_stream()).unwrap();

        assert!(matches!(expr, Expr::Block(_)), "{input}");
    }
}
