use super::app_metrics::{AppMetrics, AppMetricsConfig, LabelName};
use proc_macro2::Ident;
use quote::{ToTokens, quote};

#[test]
fn empty_app_metrics_only_builds_the_default() {
    let config = syn::parse_str::<AppMetrics>("{}").unwrap();
    let want = quote! {{
        let mut __app = <::g_server::__gen::config::metrics::AppMetrics
            as ::core::default::Default>::default();
        __app
    }};
    assert_eq!(quote!(#config).to_string(), want.to_string());
}

#[test]
fn app_enable_is_assigned() {
    let config = syn::parse_str::<AppMetrics>("{ enable: true }").unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains(&quote!(__app.enable =).to_string()));
    assert!(!out.contains("request_latency"));
}

#[test]
fn each_metric_assigns_only_provided_keys() {
    for key in [
        "request_latency",
        "requests_count",
        "active_requests",
        "request_body_size",
        "response_body_size",
    ] {
        let src = format!("{{ {key}: {{ enable: false }} }}");
        let config = syn::parse_str::<AppMetrics>(&src).unwrap();
        let out = quote!(#config).to_string();
        let field = Ident::new(key, proc_macro2::Span::call_site());
        assert!(
            out.contains(&quote!(__app.#field.enable =).to_string()),
            "{key}"
        );
        assert!(
            !out.contains(&quote!(__app.#field.name).to_string()),
            "{key}"
        );
        assert!(
            !out.contains(&quote!(__app.#field.metric_type).to_string()),
            "{key}"
        );
        assert!(
            !out.contains(&quote!(__app.#field.label_name).to_string()),
            "{key}"
        );
    }
}

#[test]
fn metric_name_and_type_are_assigned() {
    let config = syn::parse_str::<AppMetrics>(
        r#"{ requests_count: { name: "requests", metric_type: counter } }"#,
    )
    .unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains(&quote!(__app.requests_count.name =).to_string()));
    assert!(out.contains(&quote!(__app.requests_count.metric_type =).to_string()));
    assert!(!out.contains(&quote!(__app.requests_count.enable).to_string()));
}

#[test]
fn label_names_are_assigned_individually() {
    for (key, others) in [
        ("method", ["route", "status"]),
        ("route", ["method", "status"]),
        ("status", ["method", "route"]),
    ] {
        let src = format!(r#"{{ request_latency: {{ label_name: {{ {key}: "x" }} }} }}"#);
        let config = syn::parse_str::<AppMetrics>(&src).unwrap();
        let out = quote!(#config).to_string();
        let field = Ident::new(key, proc_macro2::Span::call_site());
        let want = quote!(__app.request_latency.label_name.#field =).to_string();
        assert!(out.contains(&want), "{key}");
        for other in others {
            let other = Ident::new(other, proc_macro2::Span::call_site());
            let unwanted = quote!(__app.request_latency.label_name.#other).to_string();
            assert!(!out.contains(&unwanted), "{key}");
        }
    }
}

#[test]
fn empty_blocks_assign_nothing() {
    let empty = syn::parse_str::<AppMetrics>("{}").unwrap();
    for src in [
        "{ request_latency: {} }",
        "{ request_latency: { label_name: {} } }",
    ] {
        let config = syn::parse_str::<AppMetrics>(src).unwrap();
        assert_eq!(
            quote!(#config).to_string(),
            quote!(#empty).to_string(),
            "{src}"
        );
    }
}

#[test]
fn app_metrics_commas_are_optional() {
    let with = syn::parse_str::<AppMetrics>(
        r#"{ enable: true, request_latency: { enable: true, label_name: { method: "m", route: "r", }, }, }"#,
    )
    .unwrap();
    let without = syn::parse_str::<AppMetrics>(
        r#"{ enable: true request_latency: { enable: true label_name: { method: "m" route: "r" } } }"#,
    )
    .unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn app_metrics_repeated_keys_overwrite() {
    let repeated = syn::parse_str::<AppMetrics>(
        r#"{ enable: true, enable: false, request_latency: { name: "a" }, request_latency: {} }"#,
    )
    .unwrap();
    let single = syn::parse_str::<AppMetrics>("{ enable: false }").unwrap();
    assert_eq!(quote!(#repeated).to_string(), quote!(#single).to_string());
}

#[test]
fn standalone_app_metrics_config_starts_from_default() {
    let config = syn::parse_str::<AppMetricsConfig>("{ enable: true }").unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains("Default"));
    assert!(out.contains(&quote!(__metric.enable =).to_string()));
}

#[test]
fn standalone_label_name_starts_from_default() {
    let config = syn::parse_str::<LabelName>(r#"{ route: "r" }"#).unwrap();
    let out = quote!(#config).to_string();
    assert!(out.contains("Default"));
    assert!(out.contains(&quote!(__label.route =).to_string()));
}

#[test]
fn app_metrics_invalid_input_is_rejected() {
    for src in [
        "",
        "true",
        "{ unknown: true }",
        "{ enable true }",
        "{ request_latency: true }",
        "{ request_latency: { unknown: true } }",
        "{ request_latency: { label_name: true } }",
        r#"{ request_latency: { label_name: { unknown: "x" } } }"#,
        "{},",
    ] {
        assert!(syn::parse_str::<AppMetrics>(src).is_err(), "{src}");
    }
}
