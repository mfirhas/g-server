use std::time::Duration;

use super::rate_limit::{RateLimit, RateLimitKey};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, Ident, Lit, parenthesized,
    parse::{Parse, ParseStream, Parser},
};

// RateLimit tests

#[test]
fn parses_empty_block() {
    let rate_limit: RateLimit = syn::parse_str("{}").unwrap();
    assert!(rate_limit.burst_size.is_none());
    assert!(rate_limit.interval.is_none());
    assert!(rate_limit.with_headers.is_none());
    assert!(rate_limit.key.is_none());
}

#[test]
fn parses_all_fields_with_or_without_commas() {
    for input in [
        "{ burst_size: 5, interval: 1s, with_headers: true, key: ip }",
        "{ burst_size: 5, interval: 1s, with_headers: true, key: ip, }",
        "{ burst_size: 5 interval: 1s with_headers: true key: ip }",
        "{ key: ip, with_headers: true, interval: 1s, burst_size: 5 }",
    ] {
        let rate_limit: RateLimit = syn::parse_str(input).unwrap();
        assert!(rate_limit.burst_size.is_some(), "{input}");
        assert!(rate_limit.interval.is_some(), "{input}");
        assert!(rate_limit.with_headers.is_some(), "{input}");
        assert!(matches!(rate_limit.key, Some(RateLimitKey::IP)), "{input}");
    }
}

#[test]
fn parses_literal_intervals() {
    for (input, millis) in [
        (r#"{ interval: "3" }"#, 3),
        (r#"{ interval: "2ms" }"#, 2),
        (r#"{ interval: "4s" }"#, 4000),
        ("{ interval: 3 }", 3),
        ("{ interval: 2ms }", 2),
        ("{ interval: 4s }", 4000),
    ] {
        let rate_limit: RateLimit = syn::parse_str(input).unwrap();
        let interval = rate_limit.interval.as_ref().unwrap();
        assert_eq!(
            interval.duration(),
            Some(Duration::from_millis(millis)),
            "{input}"
        );
    }
}

#[test]
fn parses_non_literal_intervals() {
    for input in [
        "{ interval: INTERVAL }",
        "{ interval: crate::config::INTERVAL }",
        "{ interval: cfg.interval }",
        "{ interval: make_interval() }",
        "{ interval: cfg.interval() }",
        "{ interval: &cfg.interval }",
    ] {
        let rate_limit: RateLimit = syn::parse_str(input).unwrap();
        let interval = rate_limit.interval.as_ref().unwrap();
        assert_eq!(interval.duration(), None, "{input}");
        let output = rate_limit.to_token_stream().to_string();
        assert!(output.contains("is_zero"), "{input}");
    }
}

#[test]
fn repeated_keys_overwrite() {
    let repeated: RateLimit = syn::parse_str(
        "{ burst_size: 1, with_headers: false, key: ip, burst_size: 2, with_headers: true, key: global }",
    )
    .unwrap();
    let single: RateLimit =
        syn::parse_str("{ burst_size: 2, with_headers: true, key: global }").unwrap();
    assert_eq!(
        repeated.to_token_stream().to_string(),
        single.to_token_stream().to_string()
    );
}

#[test]
fn rejects_invalid_blocks() {
    for input in [
        "",
        "burst_size: 5",
        "{ unknown: 1 }",
        "{ Burst_Size: 1 }",
        "{ burst_size }",
        "{ burst_size 5 }",
        "{ burst_size: }",
        "{ , }",
        "{ burst_size: 5,, }",
        "{ key: 42 }",
        "{ burst_size: 5 } extra",
        "{ interval: -5s }",
        "{ interval: 1.5s }",
        "{ interval: 5d }",
    ] {
        assert!(syn::parse_str::<RateLimit>(input).is_err(), "{input}");
    }
}

#[test]
fn emits_only_default_for_empty_block() {
    let rate_limit: RateLimit = syn::parse_str("{}").unwrap();
    let expected = quote! {{
        let mut __rate_limit =
            ::g_server::__gen::config::rate_limit::RateLimit::<()>::default();
        __rate_limit
    }};
    assert_eq!(
        rate_limit.to_token_stream().to_string(),
        expected.to_string()
    );
}

#[test]
fn emits_assignments_after_default() {
    let rate_limit: RateLimit =
        syn::parse_str("{ burst_size: 5, interval: 1s, with_headers: true, key: ip }").unwrap();
    let burst_size = rate_limit.burst_size.as_ref();
    let interval = rate_limit.interval.as_ref();
    let with_headers = rate_limit.with_headers.as_ref();
    let key = rate_limit.key.as_ref();
    let expected = quote! {{
        let mut __rate_limit =
            ::g_server::__gen::config::rate_limit::RateLimit::<_>::default();
        __rate_limit.burst_size = #burst_size;
        ::core::assert!(__rate_limit.burst_size != 0, "burst_size must not be zero");
        __rate_limit.interval = #interval;
        ::core::assert!(!__rate_limit.interval.is_zero(), "interval must not be zero");
        __rate_limit.with_headers = #with_headers;
        __rate_limit.key = #key;
        __rate_limit
    }};
    assert_eq!(
        rate_limit.to_token_stream().to_string(),
        expected.to_string()
    );
}

// RateLimitKey tests

#[test]
fn parses_global_and_ip_in_any_case() {
    for input in ["global", "GLOBAL", r#""global""#, r#""GlObAl""#] {
        let key = syn::parse_str::<RateLimitKey>(input).unwrap();
        assert!(matches!(key, RateLimitKey::Global), "{input}");
    }
    for input in ["ip", "IP", r#""ip""#, r#""Ip""#] {
        let key = syn::parse_str::<RateLimitKey>(input).unwrap();
        assert!(matches!(key, RateLimitKey::IP), "{input}");
    }
}

#[test]
fn parses_custom_value() {
    for (input, expected) in [
        ("custom(PerUser)", "PerUser"),
        ("CUSTOM(PerUser)", "PerUser"),
        ("custom(crate::keys::PerUser)", "crate::keys::PerUser"),
        ("custom(MyKey { id: 1 })", "MyKey { id: 1 }"),
        ("custom(cfg.key)", "cfg.key"),
        (r#""custom(PerUser)""#, "PerUser"),
        (r#""Custom(make_key(1, 2))""#, "make_key(1, 2)"),
    ] {
        let RateLimitKey::Custom(val) = syn::parse_str(input).unwrap() else {
            panic!("expected custom: {input}");
        };
        let expected: Expr = syn::parse_str(expected).unwrap();
        assert_eq!(
            val.to_token_stream().to_string(),
            expected.to_token_stream().to_string(),
            "{input}"
        );
    }
}

#[test]
fn parses_non_literals_as_runtime() {
    for input in [
        "key",
        "crate::keys::KEY",
        "cfg.key",
        "make_key()",
        "cfg.key.as_str()",
        "&cfg.key",
        "global()",
        "ip.name",
    ] {
        let key = syn::parse_str::<RateLimitKey>(input).unwrap();
        assert!(matches!(key, RateLimitKey::Runtime(_)), "{input}");
    }
}

#[test]
fn rejects_invalid_input() {
    for input in [
        "",
        "42",
        "true",
        "{ key }",
        r#""""#,
        r#""user""#,
        r#""cfg.key""#,
        r#""custom""#,
        r#""custom()""#,
        r#""custom(a, b)""#,
        r#""global extra""#,
        "global extra",
    ] {
        assert!(syn::parse_str::<RateLimitKey>(input).is_err(), "{input}");
    }
}

#[test]
fn emits_unit_variants() {
    assert_eq!(
        RateLimitKey::Global.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::rate_limit::RateLimitKey::<()>::Global).to_string()
    );
    assert_eq!(
        RateLimitKey::IP.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::rate_limit::RateLimitKey::<()>::IP).to_string()
    );
}

#[test]
fn emits_custom_variant_with_value() {
    let key: RateLimitKey = syn::parse_str("custom(PerUser)").unwrap();
    assert_eq!(
        key.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::rate_limit::RateLimitKey::Custom(
            PerUser
        ))
        .to_string()
    );
}

#[test]
fn emits_runtime_match() {
    let key: RateLimitKey = syn::parse_str("cfg.key").unwrap();
    let output: Expr = syn::parse2(key.to_token_stream()).unwrap();
    let Expr::Match(output) = output else {
        panic!("expected a match");
    };
    assert_eq!(output.arms.len(), 3);
    assert_eq!(
        output.expr.to_token_stream().to_string(),
        quote!(::core::convert::AsRef::<str>::as_ref(&(cfg.key))).to_string()
    );
}
