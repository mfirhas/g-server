use super::tracing::{CorrelationId, OTelTracing, Tracing};
use quote::quote;
use syn::{Expr, ExprLit, Lit};

// ============================================================
// Tracing
// ============================================================

#[test]
fn tracing_empty_block_emits_default_with_no_assignments() {
    // Only asserts the emitted tokens: `Default::default()` and no field assignments.
    // The actual default values are decided at runtime by `Tracing::default()`.
    let h: Tracing = syn::parse_str("{}").unwrap();
    assert!(h.enable.is_none());
    assert!(h.level.is_none());
    assert!(h.format.is_none());
    assert!(h.time_offset.is_none());
    assert!(h.target.is_none());
    assert!(h.capture_log.is_none());
    assert!(h.correlation_id.is_none());
    assert!(h.otel.is_none());
    assert_eq!(
        quote!(#h).to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __tracing =
                <::g_server::__gen::config::tracing::Tracing as ::core::default::Default>::default(
                );
            __tracing
        })
        .to_string()
    );
}

#[test]
fn tracing_enable() {
    let h: Tracing = syn::parse_str("{ enable: true }").unwrap();
    let v = h.enable.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.enable = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_level() {
    let h: Tracing = syn::parse_str("{ level: info }").unwrap();
    let v = h.level.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.level = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_format() {
    let h: Tracing = syn::parse_str("{ format: pretty }").unwrap();
    let v = h.format.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.format = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_time_offset() {
    let h: Tracing = syn::parse_str("{ time_offset: utc }").unwrap();
    let v = h.time_offset.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.time_offset = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_target() {
    let h: Tracing = syn::parse_str("{ target: stdout }").unwrap();
    let v = h.target.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.target = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_capture_log() {
    let h: Tracing = syn::parse_str("{ capture_log: true }").unwrap();
    let v = h.capture_log.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.capture_log = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_correlation_id() {
    let h: Tracing = syn::parse_str("{ correlation_id: uuid_v4 }").unwrap();
    let v = h.correlation_id.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.correlation_id = #v;).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_otel_is_wrapped_in_some() {
    let h: Tracing = syn::parse_str("{ otel: { enable: true } }").unwrap();
    let v = h.otel.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__tracing.otel = ::core::option::Option::Some(#v);).to_string()));
    assert_eq!(out.matches("__tracing .").count(), 1);
}

#[test]
fn tracing_all_fields_from_doc_example() {
    let h: Tracing = syn::parse_str(
        r#"{
            enable: true,
            level: info,
            format: pretty,
            time_offset: utc,
            target: stdout,
            capture_log: true,
            correlation_id: uuid_v4,
            otel: {
                enable: true,
                endpoint: "http://localhost:4317",
                sampling_strategy: parent_based_always_on,
                distributed: true,
                transport: grpc,
                headers: [("k", "v")],
                resource_attributes: [("k", "v")],
                buffered: true,
                scheduled_delay: 500ms,
                export_timeout: 400ms,
                max_queue_size: 123,
                max_export_batch_size: 256,
                flush_timeout: 1s,
            },
        }"#,
    )
    .unwrap();
    let enable = h.enable.as_ref().unwrap();
    let level = h.level.as_ref().unwrap();
    let format = h.format.as_ref().unwrap();
    let time_offset = h.time_offset.as_ref().unwrap();
    let target = h.target.as_ref().unwrap();
    let capture_log = h.capture_log.as_ref().unwrap();
    let correlation_id = h.correlation_id.as_ref().unwrap();
    let otel = h.otel.as_ref().unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __tracing =
                <::g_server::__gen::config::tracing::Tracing as ::core::default::Default>::default();
            __tracing.enable = #enable;
            __tracing.level = #level;
            __tracing.format = #format;
            __tracing.time_offset = #time_offset;
            __tracing.target = #target;
            __tracing.capture_log = #capture_log;
            __tracing.correlation_id = #correlation_id;
            __tracing.otel = ::core::option::Option::Some(#otel);
            __tracing
        })
        .to_string()
    );
}

#[test]
fn tracing_commas_are_optional() {
    let with: Tracing = syn::parse_str("{ enable: true, level: info, format: pretty }").unwrap();
    let without: Tracing = syn::parse_str("{ enable: true level: info format: pretty }").unwrap();
    let newlines: Tracing =
        syn::parse_str("{\n enable: true\n level: info\n format: pretty\n }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
    assert_eq!(quote!(#with).to_string(), quote!(#newlines).to_string());
}

#[test]
fn tracing_commas_optional_around_correlation_id() {
    let with: Tracing =
        syn::parse_str("{ correlation_id: uuid_v7, capture_log: true, otel: { enable: true } }")
            .unwrap();
    let without: Tracing =
        syn::parse_str("{ correlation_id: uuid_v7 capture_log: true otel: { enable: true } }")
            .unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn tracing_commas_optional_after_custom_correlation_id() {
    let with: Tracing = syn::parse_str(
        "{ correlation_id: custom(my::my_awesome_corr_id_gen_fn), capture_log: true }",
    )
    .unwrap();
    let without: Tracing = syn::parse_str(
        "{ correlation_id: custom(my::my_awesome_corr_id_gen_fn) capture_log: true }",
    )
    .unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn tracing_trailing_comma() {
    let with: Tracing = syn::parse_str("{ enable: true, level: info, }").unwrap();
    let without: Tracing = syn::parse_str("{ enable: true, level: info }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn tracing_field_order_does_not_matter() {
    let a: Tracing = syn::parse_str(
        "{ otel: { enable: true }, correlation_id: uuid_v4, capture_log: true, enable: true }",
    )
    .unwrap();
    let b: Tracing = syn::parse_str(
        "{ enable: true, capture_log: true, correlation_id: uuid_v4, otel: { enable: true } }",
    )
    .unwrap();
    assert_eq!(quote!(#a).to_string(), quote!(#b).to_string());
}

// ---------- Tracing: repeated keys, last one wins ----------

#[test]
fn tracing_duplicate_field_last_wins() {
    let dup: Tracing = syn::parse_str("{ enable: true, enable: false }").unwrap();
    let last: Tracing = syn::parse_str("{ enable: false }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn tracing_duplicate_field_three_times_last_wins() {
    let dup: Tracing = syn::parse_str("{ level: info, level: debug, level: trace }").unwrap();
    let last: Tracing = syn::parse_str("{ level: trace }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn tracing_duplicate_field_with_other_fields_between() {
    let dup: Tracing = syn::parse_str("{ enable: true, level: info, enable: false }").unwrap();
    let last: Tracing = syn::parse_str("{ level: info, enable: false }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn tracing_duplicate_field_keeps_a_single_assignment() {
    let h: Tracing = syn::parse_str("{ capture_log: true, capture_log: false }").unwrap();
    let out = quote!(#h).to_string();
    assert_eq!(out.matches("__tracing . capture_log").count(), 1);
}

#[test]
fn tracing_duplicate_correlation_id_last_wins() {
    let dup: Tracing =
        syn::parse_str("{ correlation_id: uuid_v4, correlation_id: uuid_v7 }").unwrap();
    let last: Tracing = syn::parse_str("{ correlation_id: uuid_v7 }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn tracing_duplicate_otel_replaces_whole_block() {
    let dup: Tracing =
        syn::parse_str(r#"{ otel: { enable: true, endpoint: "a" }, otel: { buffered: true } }"#)
            .unwrap();
    let last: Tracing = syn::parse_str("{ otel: { buffered: true } }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
    assert!(dup.otel.as_ref().unwrap().enable.is_none());
    assert!(dup.otel.as_ref().unwrap().endpoint.is_none());
}

#[test]
fn tracing_otel_duplicate_inner_field_last_wins() {
    let dup: Tracing = syn::parse_str("{ otel: { enable: true, enable: false } }").unwrap();
    let last: Tracing = syn::parse_str("{ otel: { enable: false } }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

// ---------- Tracing: errors ----------

#[test]
fn tracing_error_unknown_field() {
    let e = syn::parse_str::<Tracing>("{ foo: true }").err().unwrap();
    assert!(e.to_string().contains("unknown tracing field `foo`"));
}

#[test]
fn tracing_error_unknown_field_lists_expected() {
    let e = syn::parse_str::<Tracing>("{ foo: true }").err().unwrap();
    assert!(e.to_string().contains("time_offset"));
    assert!(e.to_string().contains("capture_log"));
    assert!(e.to_string().contains("correlation_id"));
    assert!(e.to_string().contains("otel"));
}

#[test]
fn tracing_error_otel_only_field_is_not_accepted() {
    let e = syn::parse_str::<Tracing>("{ endpoint: \"x\" }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown tracing field `endpoint`"));
}

#[test]
fn tracing_error_logging_only_field_is_not_accepted() {
    let e = syn::parse_str::<Tracing>("{ init_fn: my_fn }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown tracing field `init_fn`"));
}

#[test]
fn tracing_error_missing_colon() {
    let e = syn::parse_str::<Tracing>("{ enable true }").err().unwrap();
    assert!(e.to_string().contains("expected `:`"));
}

#[test]
fn tracing_error_missing_value() {
    assert!(syn::parse_str::<Tracing>("{ enable: }").is_err());
}

#[test]
fn tracing_error_string_key() {
    assert!(syn::parse_str::<Tracing>(r#"{ "enable": true }"#).is_err());
}

#[test]
fn tracing_error_missing_braces() {
    assert!(syn::parse_str::<Tracing>("enable: true").is_err());
}

#[test]
fn tracing_error_square_brackets_instead_of_braces() {
    assert!(syn::parse_str::<Tracing>("[enable: true]").is_err());
}

#[test]
fn tracing_error_empty_input() {
    assert!(syn::parse_str::<Tracing>("").is_err());
}

#[test]
fn tracing_error_trailing_tokens() {
    assert!(syn::parse_str::<Tracing>("{ enable: true } extra").is_err());
}

#[test]
fn tracing_error_otel_not_braced() {
    assert!(syn::parse_str::<Tracing>("{ otel: true }").is_err());
}

#[test]
fn tracing_error_otel_unknown_field() {
    let e = syn::parse_str::<Tracing>("{ otel: { nope: true } }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown otel tracing field `nope`"));
}

#[test]
fn tracing_error_invalid_correlation_id() {
    let e = syn::parse_str::<Tracing>(r#"{ correlation_id: "sometimes" }"#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("invalid correlation id"));
}

// ============================================================
// CorrelationId
// ============================================================

#[test]
fn correlation_id_bare_uuid_v4() {
    let h: CorrelationId = syn::parse_str("uuid_v4").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::default()).to_string()
    );
}

#[test]
fn correlation_id_bare_uuid_v7() {
    let h: CorrelationId = syn::parse_str("uuid_v7").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::new_uuid_v7()).to_string()
    );
}

#[test]
fn correlation_id_bare_ident_becomes_string_literal() {
    let h: CorrelationId = syn::parse_str("uuid_v4").unwrap();
    match h.as_expr() {
        Expr::Lit(ExprLit {
            lit: Lit::Str(l), ..
        }) => assert_eq!(l.value(), "uuid_v4"),
        other => panic!("expected string literal, got {other:?}"),
    }
}

#[test]
fn correlation_id_bare_ident_is_case_insensitive() {
    let h: CorrelationId = syn::parse_str("UUID_V4").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::default()).to_string()
    );
    let h: CorrelationId = syn::parse_str("Uuid_V7").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::new_uuid_v7()).to_string()
    );
}

#[test]
fn correlation_id_quoted_uuid_v4() {
    let h: CorrelationId = syn::parse_str(r#""uuid_v4""#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::default()).to_string()
    );
}

#[test]
fn correlation_id_quoted_uuid_v7() {
    let h: CorrelationId = syn::parse_str(r#""uuid_v7""#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::new_uuid_v7()).to_string()
    );
}

#[test]
fn correlation_id_quoted_trims_and_ignores_case() {
    let h: CorrelationId = syn::parse_str(r#""  UUID_V7  ""#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::new_uuid_v7()).to_string()
    );
}

#[test]
fn correlation_id_bare_custom_call() {
    let h: CorrelationId = syn::parse_str("custom(some::path::to::function)").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(
            ::g_server::__gen::config::tracing::CorrelationId::new_custom(some::path::to::function)
        )
        .to_string()
    );
}

#[test]
fn correlation_id_bare_custom_call_single_ident_path() {
    let h: CorrelationId = syn::parse_str("custom(my_fn)").unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::new_custom(my_fn)).to_string()
    );
}

#[test]
fn correlation_id_bare_custom_call_stays_a_call_expr() {
    let h: CorrelationId = syn::parse_str("custom(my::my_awesome_corr_id_gen_fn)").unwrap();
    assert!(matches!(h.as_expr(), Expr::Call(_)));
}

#[test]
fn correlation_id_quoted_custom() {
    let h: CorrelationId = syn::parse_str(r#""custom(some::path::to::function)""#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(
            ::g_server::__gen::config::tracing::CorrelationId::new_custom(some::path::to::function)
        )
        .to_string()
    );
}

#[test]
fn correlation_id_quoted_custom_name_is_case_insensitive_path_is_not() {
    let h: CorrelationId = syn::parse_str(r#"" Custom( My::Fn ) ""#).unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!(::g_server::__gen::config::tracing::CorrelationId::new_custom(My::Fn)).to_string()
    );
}

#[test]
fn correlation_id_runtime_ident() {
    let h: CorrelationId = syn::parse_str("my_strategy").unwrap();
    assert!(matches!(h.as_expr(), Expr::Path(_)));
    let out = quote!(#h).to_string();
    assert!(out.starts_with("match"));
    assert!(out.contains("AsRef"));
    assert!(out.contains("to_ascii_lowercase"));
}

#[test]
fn correlation_id_runtime_multi_segment_path() {
    let h: CorrelationId = syn::parse_str("Defaults::ID").unwrap();
    assert!(quote!(#h).to_string().starts_with("match"));
}

#[test]
fn correlation_id_runtime_field() {
    let h: CorrelationId = syn::parse_str("cfg.id").unwrap();
    assert!(matches!(h.as_expr(), Expr::Field(_)));
    assert!(quote!(#h).to_string().starts_with("match"));
}

#[test]
fn correlation_id_runtime_function_call() {
    let h: CorrelationId = syn::parse_str("make_id()").unwrap();
    assert!(matches!(h.as_expr(), Expr::Call(_)));
    assert!(quote!(#h).to_string().starts_with("match"));
}

#[test]
fn correlation_id_runtime_other_function_call_with_argument() {
    let h: CorrelationId = syn::parse_str("build(kind)").unwrap();
    assert!(quote!(#h).to_string().starts_with("match"));
}

#[test]
fn correlation_id_runtime_method_call() {
    let h: CorrelationId = syn::parse_str("cfg.id()").unwrap();
    assert!(matches!(h.as_expr(), Expr::MethodCall(_)));
    assert!(quote!(#h).to_string().starts_with("match"));
}

#[test]
fn correlation_id_runtime_reference() {
    let h: CorrelationId = syn::parse_str("&id").unwrap();
    assert!(matches!(h.as_expr(), Expr::Reference(_)));
    assert!(quote!(#h).to_string().starts_with("match"));
}

#[test]
fn correlation_id_runtime_handles_only_uuid_variants() {
    let h: CorrelationId = syn::parse_str("my_strategy").unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains("\"uuid_v4\""));
    assert!(out.contains("\"uuid_v7\""));
    assert!(out.contains("must be written literally"));
    assert!(!out.contains("new_custom"));
}

#[test]
fn correlation_id_error_bare_custom() {
    let e = syn::parse_str::<CorrelationId>("custom").err().unwrap();
    assert!(e.to_string().contains("requires a function path"));
}

#[test]
fn correlation_id_error_bare_custom_is_case_insensitive() {
    let e = syn::parse_str::<CorrelationId>("Custom").err().unwrap();
    assert!(e.to_string().contains("requires a function path"));
}

#[test]
fn correlation_id_error_custom_without_arguments() {
    let e = syn::parse_str::<CorrelationId>("custom()").err().unwrap();
    assert!(e.to_string().contains("exactly one function path"));
}

#[test]
fn correlation_id_error_custom_with_two_arguments() {
    let e = syn::parse_str::<CorrelationId>("custom(a::b, c::d)")
        .err()
        .unwrap();
    assert!(e.to_string().contains("exactly one function path"));
}

#[test]
fn correlation_id_error_custom_with_literal_argument() {
    let e = syn::parse_str::<CorrelationId>("custom(1)").err().unwrap();
    assert!(e.to_string().contains("exactly one function path"));
}

#[test]
fn correlation_id_error_custom_with_non_path_argument() {
    let e = syn::parse_str::<CorrelationId>("custom(cfg.handler)")
        .err()
        .unwrap();
    assert!(e.to_string().contains("exactly one function path"));
}

#[test]
fn correlation_id_error_unknown_string() {
    let e = syn::parse_str::<CorrelationId>(r#""sometimes""#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("invalid correlation id"));
}

#[test]
fn correlation_id_error_empty_string() {
    let e = syn::parse_str::<CorrelationId>(r#""""#).err().unwrap();
    assert!(e.to_string().contains("invalid correlation id"));
}

#[test]
fn correlation_id_error_uuid_with_argument() {
    let e = syn::parse_str::<CorrelationId>(r#""uuid_v4(1)""#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("does not take an argument"));
}

#[test]
fn correlation_id_error_quoted_custom_without_path() {
    let e = syn::parse_str::<CorrelationId>(r#""custom""#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("requires a function path"));
}

#[test]
fn correlation_id_error_quoted_custom_empty_path() {
    let e = syn::parse_str::<CorrelationId>(r#""custom()""#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("invalid custom function path"));
}

#[test]
fn correlation_id_error_quoted_custom_invalid_path() {
    let e = syn::parse_str::<CorrelationId>(r#""custom(not a path)""#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("invalid custom function path"));
}

#[test]
fn correlation_id_error_quoted_missing_closing_paren() {
    let e = syn::parse_str::<CorrelationId>(r#""custom(my::fn""#)
        .err()
        .unwrap();
    assert!(e.to_string().contains("missing closing"));
}

#[test]
fn correlation_id_error_empty_input() {
    assert!(syn::parse_str::<CorrelationId>("").is_err());
}

#[test]
fn correlation_id_error_trailing_tokens() {
    assert!(syn::parse_str::<CorrelationId>("uuid_v4 extra").is_err());
}

// ============================================================
// OTelTracing
// ============================================================

#[test]
fn otel_tracing_empty_block_emits_default_with_no_assignments() {
    // Only asserts the emitted tokens: `Default::default()` and no field assignments.
    // The actual default values are decided at runtime by `OTelTracing::default()`.
    let h: OTelTracing = syn::parse_str("{}").unwrap();
    assert!(h.enable.is_none());
    assert!(h.endpoint.is_none());
    assert!(h.sampling_strategy.is_none());
    assert!(h.distributed.is_none());
    assert!(h.transport.is_none());
    assert!(h.headers.is_none());
    assert!(h.resource_attributes.is_none());
    assert!(h.buffered.is_none());
    assert!(h.scheduled_delay.is_none());
    assert!(h.export_timeout.is_none());
    assert!(h.max_queue_size.is_none());
    assert!(h.max_export_batch_size.is_none());
    assert!(h.flush_timeout.is_none());
    assert_eq!(
        quote!(#h).to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __otel =
                <::g_server::__gen::config::tracing::OTelTracing as ::core::default::Default>::default();
            __otel
        })
        .to_string()
    );
}

#[test]
fn otel_tracing_enable() {
    let h: OTelTracing = syn::parse_str("{ enable: true }").unwrap();
    let v = h.enable.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.enable = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_endpoint() {
    let h: OTelTracing = syn::parse_str(r#"{ endpoint: "http://localhost:4317" }"#).unwrap();
    let v = h.endpoint.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.endpoint = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_sampling_strategy_bare() {
    let h: OTelTracing = syn::parse_str("{ sampling_strategy: parent_based_always_on }").unwrap();
    let v = h.sampling_strategy.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.sampling_strategy = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_sampling_strategy_ratio_call() {
    let h: OTelTracing = syn::parse_str("{ sampling_strategy: trace_id_ratio(0.5) }").unwrap();
    let v = h.sampling_strategy.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.sampling_strategy = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_sampling_strategy_quoted() {
    let h: OTelTracing = syn::parse_str(r#"{ sampling_strategy: "always_off" }"#).unwrap();
    let v = h.sampling_strategy.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.sampling_strategy = #v;).to_string()));
}

#[test]
fn otel_tracing_distributed() {
    let h: OTelTracing = syn::parse_str("{ distributed: true }").unwrap();
    let v = h.distributed.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.distributed = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_transport() {
    let h: OTelTracing = syn::parse_str("{ transport: grpc }").unwrap();
    let v = h.transport.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.transport = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_headers_literal_list() {
    let h: OTelTracing = syn::parse_str(r#"{ headers: [("key1", "val")] }"#).unwrap();
    let v = h.headers.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.headers = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_resource_attributes_outside_expression() {
    let h: OTelTracing =
        syn::parse_str("{ resource_attributes: IterableContainingKeyVals }").unwrap();
    let v = h.resource_attributes.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.resource_attributes = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_headers_and_resource_attributes_are_independent() {
    let h: OTelTracing = syn::parse_str(
        r#"{ headers: [("a", "b")], resource_attributes: [("service.name", "svc")] }"#,
    )
    .unwrap();
    let headers = h.headers.as_ref().unwrap();
    let attrs = h.resource_attributes.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.headers = #headers;).to_string()));
    assert!(out.contains(&quote!(__otel.resource_attributes = #attrs;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 2);
}

#[test]
fn otel_tracing_buffered() {
    let h: OTelTracing = syn::parse_str("{ buffered: true }").unwrap();
    let v = h.buffered.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.buffered = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_scheduled_delay() {
    let h: OTelTracing = syn::parse_str("{ scheduled_delay: 500ms }").unwrap();
    let v = h.scheduled_delay.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.scheduled_delay = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_export_timeout() {
    let h: OTelTracing = syn::parse_str("{ export_timeout: 400ms }").unwrap();
    let v = h.export_timeout.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.export_timeout = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_max_queue_size() {
    let h: OTelTracing = syn::parse_str("{ max_queue_size: 123 }").unwrap();
    let v = h.max_queue_size.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.max_queue_size = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_max_export_batch_size() {
    let h: OTelTracing = syn::parse_str("{ max_export_batch_size: 256 }").unwrap();
    let v = h.max_export_batch_size.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.max_export_batch_size = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_flush_timeout_with_space_before_colon() {
    let h: OTelTracing = syn::parse_str("{ flush_timeout : 1s }").unwrap();
    let v = h.flush_timeout.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.flush_timeout = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_tracing_all_fields_from_doc_example() {
    let h: OTelTracing = syn::parse_str(
        r#"{
            enable: true,
            endpoint: "http://localhost:4317",
            sampling_strategy: parent_based_always_on,
            distributed: true,
            transport: grpc,
            headers: [("k", "v")],
            resource_attributes: [("k", "v")],
            buffered: true,
            scheduled_delay: 500ms,
            export_timeout: 400ms,
            max_queue_size: 123,
            max_export_batch_size: 256,
            flush_timeout: 1s,
        }"#,
    )
    .unwrap();
    let enable = h.enable.as_ref().unwrap();
    let endpoint = h.endpoint.as_ref().unwrap();
    let sampling_strategy = h.sampling_strategy.as_ref().unwrap();
    let distributed = h.distributed.as_ref().unwrap();
    let transport = h.transport.as_ref().unwrap();
    let headers = h.headers.as_ref().unwrap();
    let resource_attributes = h.resource_attributes.as_ref().unwrap();
    let buffered = h.buffered.as_ref().unwrap();
    let scheduled_delay = h.scheduled_delay.as_ref().unwrap();
    let export_timeout = h.export_timeout.as_ref().unwrap();
    let max_queue_size = h.max_queue_size.as_ref().unwrap();
    let max_export_batch_size = h.max_export_batch_size.as_ref().unwrap();
    let flush_timeout = h.flush_timeout.as_ref().unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __otel =
                <::g_server::__gen::config::tracing::OTelTracing as ::core::default::Default>::default();
            __otel.enable = #enable;
            __otel.endpoint = #endpoint;
            __otel.sampling_strategy = #sampling_strategy;
            __otel.distributed = #distributed;
            __otel.transport = #transport;
            __otel.headers = #headers;
            __otel.resource_attributes = #resource_attributes;
            __otel.buffered = #buffered;
            __otel.scheduled_delay = #scheduled_delay;
            __otel.export_timeout = #export_timeout;
            __otel.max_queue_size = #max_queue_size;
            __otel.max_export_batch_size = #max_export_batch_size;
            __otel.flush_timeout = #flush_timeout;
            __otel
        })
        .to_string()
    );
}

#[test]
fn otel_tracing_commas_are_optional() {
    let with: OTelTracing =
        syn::parse_str("{ enable: true, transport: grpc, buffered: true }").unwrap();
    let without: OTelTracing =
        syn::parse_str("{ enable: true transport: grpc buffered: true }").unwrap();
    let newlines: OTelTracing =
        syn::parse_str("{\n enable: true\n transport: grpc\n buffered: true\n }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
    assert_eq!(quote!(#with).to_string(), quote!(#newlines).to_string());
}

#[test]
fn otel_tracing_commas_optional_around_sampling_strategy_call() {
    let with: OTelTracing =
        syn::parse_str("{ sampling_strategy: trace_id_ratio(0.5), distributed: true }").unwrap();
    let without: OTelTracing =
        syn::parse_str("{ sampling_strategy: trace_id_ratio(0.5) distributed: true }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn otel_tracing_trailing_comma() {
    let with: OTelTracing = syn::parse_str("{ enable: true, transport: grpc, }").unwrap();
    let without: OTelTracing = syn::parse_str("{ enable: true, transport: grpc }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn otel_tracing_field_order_does_not_matter() {
    let a: OTelTracing =
        syn::parse_str("{ flush_timeout: 1s, transport: grpc, distributed: true, enable: true }")
            .unwrap();
    let b: OTelTracing =
        syn::parse_str("{ enable: true, distributed: true, transport: grpc, flush_timeout: 1s }")
            .unwrap();
    assert_eq!(quote!(#a).to_string(), quote!(#b).to_string());
}

// ---------- OTelTracing: repeated keys, last one wins ----------

#[test]
fn otel_tracing_duplicate_field_last_wins() {
    let dup: OTelTracing = syn::parse_str("{ enable: true, enable: false }").unwrap();
    let last: OTelTracing = syn::parse_str("{ enable: false }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn otel_tracing_duplicate_sampling_strategy_last_wins() {
    let dup: OTelTracing =
        syn::parse_str("{ sampling_strategy: always_on, sampling_strategy: trace_id_ratio(0.1) }")
            .unwrap();
    let last: OTelTracing = syn::parse_str("{ sampling_strategy: trace_id_ratio(0.1) }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn otel_tracing_duplicate_headers_last_wins() {
    let dup: OTelTracing =
        syn::parse_str(r#"{ headers: [("a", "b")], headers: [("c", "d")] }"#).unwrap();
    let last: OTelTracing = syn::parse_str(r#"{ headers: [("c", "d")] }"#).unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn otel_tracing_duplicate_field_keeps_a_single_assignment() {
    let h: OTelTracing = syn::parse_str("{ flush_timeout: 5s, flush_timeout: 2s }").unwrap();
    let out = quote!(#h).to_string();
    assert_eq!(out.matches("__otel . flush_timeout").count(), 1);
}

#[test]
fn otel_tracing_duplicate_different_field_types_last_wins() {
    let dup: OTelTracing =
        syn::parse_str("{ transport: http, buffered: true, transport: grpc }").unwrap();
    let last: OTelTracing = syn::parse_str("{ buffered: true, transport: grpc }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

// ---------- OTelTracing: errors ----------

#[test]
fn otel_tracing_error_unknown_field() {
    let e = syn::parse_str::<OTelTracing>("{ foo: true }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown otel tracing field `foo`"));
}

#[test]
fn otel_tracing_error_unknown_field_lists_expected() {
    let e = syn::parse_str::<OTelTracing>("{ foo: true }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("sampling_strategy"));
    assert!(e.to_string().contains("distributed"));
    assert!(e.to_string().contains("resource_attributes"));
    assert!(e.to_string().contains("flush_timeout"));
}

#[test]
fn otel_tracing_error_tracing_field_is_not_accepted() {
    let e = syn::parse_str::<OTelTracing>("{ level: info }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown otel tracing field `level`"));
}

#[test]
fn otel_tracing_error_missing_colon() {
    let e = syn::parse_str::<OTelTracing>("{ enable true }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("expected `:`"));
}

#[test]
fn otel_tracing_error_missing_value() {
    assert!(syn::parse_str::<OTelTracing>("{ endpoint: }").is_err());
}

#[test]
fn otel_tracing_error_invalid_sampling_strategy() {
    assert!(syn::parse_str::<OTelTracing>(r#"{ sampling_strategy: "sometimes" }"#).is_err());
}

#[test]
fn otel_tracing_error_ratio_without_argument() {
    assert!(syn::parse_str::<OTelTracing>("{ sampling_strategy: trace_id_ratio }").is_err());
}

#[test]
fn otel_tracing_error_invalid_header_pair() {
    assert!(syn::parse_str::<OTelTracing>(r#"{ headers: [("a")] }"#).is_err());
}

#[test]
fn otel_tracing_error_string_key() {
    assert!(syn::parse_str::<OTelTracing>(r#"{ "enable": true }"#).is_err());
}

#[test]
fn otel_tracing_error_missing_braces() {
    assert!(syn::parse_str::<OTelTracing>("enable: true").is_err());
}

#[test]
fn otel_tracing_error_empty_input() {
    assert!(syn::parse_str::<OTelTracing>("").is_err());
}

#[test]
fn otel_tracing_error_trailing_tokens() {
    assert!(syn::parse_str::<OTelTracing>("{ enable: true } extra").is_err());
}
