use super::system_metrics::{MetricsConfig, SystemMetrics};
use proc_macro2::Ident;
use quote::quote;

#[test]
fn empty_input_only_builds_the_default() {
    let config = syn::parse_str::<SystemMetrics>("{}").unwrap();
    let want = quote! {{
        let mut __system = <::g_server::__gen::config::metrics::SystemMetrics
            as ::core::default::Default>::default();
        __system
    }};
    assert_eq!(quote!(#config).to_string(), want.to_string());
}

#[test]
fn top_level_keys_are_assigned() {
    let config = syn::parse_str::<SystemMetrics>("{ enable: true, refresh_duration: 1s }").unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains(&quote!(__system.enable =).to_string()));
    assert!(out.contains(&quote!(__system.refresh_duration =).to_string()));
    assert!(!out.contains("cpu_usage"));
}

#[test]
fn top_level_keys_are_assigned_string_duration() {
    let config =
        syn::parse_str::<SystemMetrics>("{ enable: true, refresh_duration: \"1s\" }").unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains(&quote!(__system.enable =).to_string()));
    assert!(out.contains(&quote!(__system.refresh_duration =).to_string()));
    assert!(!out.contains("cpu_usage"));
}

#[test]
fn each_metric_assigns_only_provided_keys() {
    for key in [
        "cpu_usage",
        "memory_usage",
        "memory_avail",
        "disk_usage",
        "disk_avail",
        "network_received",
        "network_sent",
    ] {
        let src = format!("{{ {key}: {{ enable: false }} }}");
        let config = syn::parse_str::<SystemMetrics>(&src).unwrap();
        let out = quote!(#config).to_string();
        let field = Ident::new(key, proc_macro2::Span::call_site());
        assert!(
            out.contains(&quote!(__system.#field.enable =).to_string()),
            "{key}"
        );
        assert!(
            !out.contains(&quote!(__system.#field.name).to_string()),
            "{key}"
        );
        assert!(
            !out.contains(&quote!(__system.#field.metric_type).to_string()),
            "{key}"
        );
        assert!(
            !out.contains(&quote!(__system.#field.labels).to_string()),
            "{key}"
        );
    }
}

#[test]
fn metric_name_and_type_are_assigned() {
    let config =
        syn::parse_str::<SystemMetrics>(r#"{ cpu_usage: { name: "cpu", metric_type: gauge } }"#)
            .unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains(&quote!(__system.cpu_usage.name =).to_string()));
    assert!(out.contains(&quote!(__system.cpu_usage.metric_type =).to_string()));
    assert!(!out.contains(&quote!(__system.cpu_usage.enable).to_string()));
}

#[test]
fn empty_metric_block_assigns_nothing() {
    let empty = syn::parse_str::<SystemMetrics>("{}").unwrap();
    let config = syn::parse_str::<SystemMetrics>("{ cpu_usage: {} }").unwrap();
    assert_eq!(quote!(#config).to_string(), quote!(#empty).to_string());
}

#[test]
fn commas_are_optional() {
    let with = syn::parse_str::<SystemMetrics>(
        "{ enable: true, cpu_usage: { enable: true, metric_type: gauge, }, }",
    )
    .unwrap();
    let without = syn::parse_str::<SystemMetrics>(
        "{ enable: true cpu_usage: { enable: true metric_type: gauge } }",
    )
    .unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn repeated_keys_overwrite() {
    let repeated = syn::parse_str::<SystemMetrics>(
        "{ enable: true, enable: false, cpu_usage: { enable: true }, cpu_usage: {} }",
    )
    .unwrap();
    let single = syn::parse_str::<SystemMetrics>("{ enable: false }").unwrap();
    assert_eq!(quote!(#repeated).to_string(), quote!(#single).to_string());
}

#[test]
fn standalone_metrics_config_starts_from_default() {
    let config = syn::parse_str::<MetricsConfig>("{ enable: true }").unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains("Default"));
    assert!(out.contains(&quote!(__metric.enable =).to_string()));
}

#[test]
fn invalid_input_is_rejected() {
    for src in [
        "",
        "true",
        "{ unknown: true }",
        "{ enable true }",
        "{ cpu_usage: true }",
        "{ cpu_usage: { unknown: true } }",
        "{ cpu_usage: { enable true } }",
        "{},",
    ] {
        assert!(syn::parse_str::<SystemMetrics>(src).is_err(), "{src}");
    }
}
