use super::logging::{Logging, OTelLogging};
use quote::quote;

// ============================================================
// Logging
// ============================================================

#[test]
fn logging_empty_block_emits_default_with_no_assignments() {
    // Only asserts the emitted tokens: `Default::default()` and no field assignments.
    // The actual default values are decided at runtime by `Logging::default()`.
    let h: Logging = syn::parse_str("{}").unwrap();
    assert!(h.enable.is_none());
    assert!(h.level.is_none());
    assert!(h.format.is_none());
    assert!(h.time_offset.is_none());
    assert!(h.target.is_none());
    assert!(h.init_fn.is_none());
    assert!(h.otel.is_none());
    assert_eq!(
        quote!(#h).to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __logging =
                <::g_server::__gen::config::logging::Logging as ::core::default::Default>::default(
                );
            __logging
        })
        .to_string()
    );
}

#[test]
fn logging_enable() {
    let h: Logging = syn::parse_str("{ enable: true }").unwrap();
    let v = h.enable.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.enable = #v;).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_level() {
    let h: Logging = syn::parse_str("{ level: info }").unwrap();
    let v = h.level.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.level = #v;).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_format() {
    let h: Logging = syn::parse_str("{ format: pretty }").unwrap();
    let v = h.format.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.format = #v;).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_time_offset() {
    let h: Logging = syn::parse_str("{ time_offset: utc }").unwrap();
    let v = h.time_offset.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.time_offset = #v;).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_target() {
    let h: Logging = syn::parse_str("{ target: stdout }").unwrap();
    let v = h.target.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.target = #v;).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_init_fn() {
    let h: Logging = syn::parse_str("{ init_fn: path::to::my_init_async_fn }").unwrap();
    let v = h.init_fn.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.init_fn = #v;).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_otel_is_wrapped_in_some() {
    let h: Logging = syn::parse_str("{ otel: { enable: true } }").unwrap();
    let v = h.otel.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__logging.otel = ::core::option::Option::Some(#v);).to_string()));
    assert_eq!(out.matches("__logging .").count(), 1);
}

#[test]
fn logging_all_fields_from_doc_example() {
    let h: Logging = syn::parse_str(
        r#"{
            enable: true,
            level: info,
            format: pretty,
            time_offset: utc,
            target: stdout,
            init_fn: path::to::my_init_async_fn,
            otel: {
                enable: true,
                endpoint: "http://api.otel.com/v1/...",
                transport: http,
                headers: [("key1", "val"), (path::to::KEY, VAL)],
                resource_attributes: IterableContainingKeyVals,
                buffered: true,
                scheduled_delay: 5000ms,
                export_timeout: 2s,
                max_queue_size: 500,
                max_export_batch_size: 250,
                flush_timeout : 5s,
            },
        }"#,
    )
    .unwrap();
    let enable = h.enable.as_ref().unwrap();
    let level = h.level.as_ref().unwrap();
    let format = h.format.as_ref().unwrap();
    let time_offset = h.time_offset.as_ref().unwrap();
    let target = h.target.as_ref().unwrap();
    let init_fn = h.init_fn.as_ref().unwrap();
    let otel = h.otel.as_ref().unwrap();
    assert_eq!(
        quote!(#h).to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __logging =
                <::g_server::__gen::config::logging::Logging as ::core::default::Default>::default();
            __logging.enable = #enable;
            __logging.level = #level;
            __logging.format = #format;
            __logging.time_offset = #time_offset;
            __logging.target = #target;
            __logging.init_fn = #init_fn;
            __logging.otel = ::core::option::Option::Some(#otel);
            __logging
        })
        .to_string()
    );
}

#[test]
fn logging_commas_are_optional() {
    let with: Logging = syn::parse_str("{ enable: true, level: info, format: pretty }").unwrap();
    let without: Logging = syn::parse_str("{ enable: true level: info format: pretty }").unwrap();
    let newlines: Logging =
        syn::parse_str("{\n enable: true\n level: info\n format: pretty\n }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
    assert_eq!(quote!(#with).to_string(), quote!(#newlines).to_string());
}

#[test]
fn logging_trailing_comma() {
    let with: Logging = syn::parse_str("{ enable: true, level: info, }").unwrap();
    let without: Logging = syn::parse_str("{ enable: true, level: info }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn logging_field_order_does_not_matter() {
    let a: Logging =
        syn::parse_str("{ otel: { enable: true }, target: stdout, enable: true }").unwrap();
    let b: Logging =
        syn::parse_str("{ enable: true, target: stdout, otel: { enable: true } }").unwrap();
    assert_eq!(quote!(#a).to_string(), quote!(#b).to_string());
}

// ---------- Logging: repeated keys, last one wins ----------

#[test]
fn logging_duplicate_field_last_wins() {
    let dup: Logging = syn::parse_str("{ enable: true, enable: false }").unwrap();
    let last: Logging = syn::parse_str("{ enable: false }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn logging_duplicate_field_three_times_last_wins() {
    let dup: Logging = syn::parse_str("{ level: info, level: debug, level: trace }").unwrap();
    let last: Logging = syn::parse_str("{ level: trace }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn logging_duplicate_field_with_other_fields_between() {
    let dup: Logging = syn::parse_str("{ enable: true, level: info, enable: false }").unwrap();
    let last: Logging = syn::parse_str("{ level: info, enable: false }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn logging_duplicate_field_keeps_a_single_assignment() {
    let h: Logging = syn::parse_str("{ enable: true, enable: false }").unwrap();
    let out = quote!(#h).to_string();
    assert_eq!(out.matches("__logging . enable").count(), 1);
}

#[test]
fn logging_duplicate_otel_replaces_whole_block() {
    let dup: Logging =
        syn::parse_str(r#"{ otel: { enable: true, endpoint: "a" }, otel: { buffered: true } }"#)
            .unwrap();
    let last: Logging = syn::parse_str("{ otel: { buffered: true } }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
    assert!(dup.otel.as_ref().unwrap().enable.is_none());
    assert!(dup.otel.as_ref().unwrap().endpoint.is_none());
}

#[test]
fn logging_otel_duplicate_inner_field_last_wins() {
    let dup: Logging = syn::parse_str("{ otel: { enable: true, enable: false } }").unwrap();
    let last: Logging = syn::parse_str("{ otel: { enable: false } }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

// ---------- Logging: errors ----------

#[test]
fn logging_error_unknown_field() {
    let e = syn::parse_str::<Logging>("{ foo: true }").err().unwrap();
    assert!(e.to_string().contains("unknown logging field `foo`"));
}

#[test]
fn logging_error_unknown_field_lists_expected() {
    let e = syn::parse_str::<Logging>("{ foo: true }").err().unwrap();
    assert!(e.to_string().contains("time_offset"));
    assert!(e.to_string().contains("init_fn"));
    assert!(e.to_string().contains("otel"));
}

#[test]
fn logging_error_missing_colon() {
    let e = syn::parse_str::<Logging>("{ enable true }").err().unwrap();
    assert!(e.to_string().contains("expected `:`"));
}

#[test]
fn logging_error_missing_value() {
    assert!(syn::parse_str::<Logging>("{ enable: }").is_err());
}

#[test]
fn logging_error_string_key() {
    assert!(syn::parse_str::<Logging>(r#"{ "enable": true }"#).is_err());
}

#[test]
fn logging_error_missing_braces() {
    assert!(syn::parse_str::<Logging>("enable: true").is_err());
}

#[test]
fn logging_error_square_brackets_instead_of_braces() {
    assert!(syn::parse_str::<Logging>("[enable: true]").is_err());
}

#[test]
fn logging_error_empty_input() {
    assert!(syn::parse_str::<Logging>("").is_err());
}

#[test]
fn logging_error_trailing_tokens() {
    assert!(syn::parse_str::<Logging>("{ enable: true } extra").is_err());
}

#[test]
fn logging_error_otel_not_braced() {
    assert!(syn::parse_str::<Logging>("{ otel: true }").is_err());
}

#[test]
fn logging_error_otel_unknown_field() {
    let e = syn::parse_str::<Logging>("{ otel: { nope: true } }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown otel logging field `nope`"));
}

// ============================================================
// OTelLogging
// ============================================================

#[test]
fn otel_empty_block_emits_default_with_no_assignments() {
    // Only asserts the emitted tokens: `Default::default()` and no field assignments.
    // The actual default values are decided at runtime by `OTelLogging::default()`.
    let h: OTelLogging = syn::parse_str("{}").unwrap();
    assert!(h.enable.is_none());
    assert!(h.endpoint.is_none());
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
                <::g_server::__gen::config::logging::OTelLogging as ::core::default::Default>::default();
            __otel
        })
        .to_string()
    );
}

#[test]
fn otel_enable() {
    let h: OTelLogging = syn::parse_str("{ enable: true }").unwrap();
    let v = h.enable.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.enable = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_endpoint() {
    let h: OTelLogging = syn::parse_str(r#"{ endpoint: "http://api.otel.com/v1/..." }"#).unwrap();
    let v = h.endpoint.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.endpoint = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_transport() {
    let h: OTelLogging = syn::parse_str("{ transport: http }").unwrap();
    let v = h.transport.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.transport = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_headers_literal_list() {
    let h: OTelLogging = syn::parse_str(r#"{ headers: [("key1", "val")] }"#).unwrap();
    let v = h.headers.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.headers = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_headers_with_path_key_and_value() {
    let h: OTelLogging =
        syn::parse_str(r#"{ headers: [("key1", "val"), (path::to::KEY, VAL)] }"#).unwrap();
    let v = h.headers.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.headers = #v;).to_string()));
}

#[test]
fn otel_resource_attributes_outside_expression() {
    let h: OTelLogging =
        syn::parse_str("{ resource_attributes: IterableContainingKeyVals }").unwrap();
    let v = h.resource_attributes.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.resource_attributes = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_headers_and_resource_attributes_are_independent() {
    let h: OTelLogging = syn::parse_str(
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
fn otel_buffered() {
    let h: OTelLogging = syn::parse_str("{ buffered: true }").unwrap();
    let v = h.buffered.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.buffered = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_scheduled_delay() {
    let h: OTelLogging = syn::parse_str("{ scheduled_delay: 5000ms }").unwrap();
    let v = h.scheduled_delay.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.scheduled_delay = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_export_timeout() {
    let h: OTelLogging = syn::parse_str("{ export_timeout: 2s }").unwrap();
    let v = h.export_timeout.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.export_timeout = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_max_queue_size() {
    let h: OTelLogging = syn::parse_str("{ max_queue_size: 500 }").unwrap();
    let v = h.max_queue_size.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.max_queue_size = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_max_export_batch_size() {
    let h: OTelLogging = syn::parse_str("{ max_export_batch_size: 250 }").unwrap();
    let v = h.max_export_batch_size.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.max_export_batch_size = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_flush_timeout_with_space_before_colon() {
    let h: OTelLogging = syn::parse_str("{ flush_timeout : 5s }").unwrap();
    let v = h.flush_timeout.as_ref().unwrap();
    let out = quote!(#h).to_string();
    assert!(out.contains(&quote!(__otel.flush_timeout = #v;).to_string()));
    assert_eq!(out.matches("__otel .").count(), 1);
}

#[test]
fn otel_all_fields_from_doc_example() {
    let h: OTelLogging = syn::parse_str(
        r#"{
            enable: true,
            endpoint: "http://api.otel.com/v1/...",
            transport: http,
            headers: [("key1", "val"), (path::to::KEY, VAL)],
            resource_attributes: IterableContainingKeyVals,
            buffered: true,
            scheduled_delay: 5000ms,
            export_timeout: 2s,
            max_queue_size: 500,
            max_export_batch_size: 250,
            flush_timeout : 5s,
        }"#,
    )
    .unwrap();
    let enable = h.enable.as_ref().unwrap();
    let endpoint = h.endpoint.as_ref().unwrap();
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
                <::g_server::__gen::config::logging::OTelLogging as ::core::default::Default>::default();
            __otel.enable = #enable;
            __otel.endpoint = #endpoint;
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
fn otel_commas_are_optional() {
    let with: OTelLogging =
        syn::parse_str("{ enable: true, transport: http, buffered: true }").unwrap();
    let without: OTelLogging =
        syn::parse_str("{ enable: true transport: http buffered: true }").unwrap();
    let newlines: OTelLogging =
        syn::parse_str("{\n enable: true\n transport: http\n buffered: true\n }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
    assert_eq!(quote!(#with).to_string(), quote!(#newlines).to_string());
}

#[test]
fn otel_trailing_comma() {
    let with: OTelLogging = syn::parse_str("{ enable: true, transport: http, }").unwrap();
    let without: OTelLogging = syn::parse_str("{ enable: true, transport: http }").unwrap();
    assert_eq!(quote!(#with).to_string(), quote!(#without).to_string());
}

#[test]
fn otel_field_order_does_not_matter() {
    let a: OTelLogging =
        syn::parse_str("{ flush_timeout: 5s, transport: http, enable: true }").unwrap();
    let b: OTelLogging =
        syn::parse_str("{ enable: true, transport: http, flush_timeout: 5s }").unwrap();
    assert_eq!(quote!(#a).to_string(), quote!(#b).to_string());
}

// ---------- OTelLogging: repeated keys, last one wins ----------

#[test]
fn otel_duplicate_field_last_wins() {
    let dup: OTelLogging = syn::parse_str("{ enable: true, enable: false }").unwrap();
    let last: OTelLogging = syn::parse_str("{ enable: false }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn otel_duplicate_headers_last_wins() {
    let dup: OTelLogging =
        syn::parse_str(r#"{ headers: [("a", "b")], headers: [("c", "d")] }"#).unwrap();
    let last: OTelLogging = syn::parse_str(r#"{ headers: [("c", "d")] }"#).unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

#[test]
fn otel_duplicate_field_keeps_a_single_assignment() {
    let h: OTelLogging = syn::parse_str("{ flush_timeout: 5s, flush_timeout: 2s }").unwrap();
    let out = quote!(#h).to_string();
    assert_eq!(out.matches("__otel . flush_timeout").count(), 1);
}

#[test]
fn otel_duplicate_different_field_types_last_wins() {
    let dup: OTelLogging =
        syn::parse_str("{ transport: http, buffered: true, transport: grpc }").unwrap();
    let last: OTelLogging = syn::parse_str("{ buffered: true, transport: grpc }").unwrap();
    assert_eq!(quote!(#dup).to_string(), quote!(#last).to_string());
}

// ---------- OTelLogging: errors ----------

#[test]
fn otel_error_unknown_field() {
    let e = syn::parse_str::<OTelLogging>("{ foo: true }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown otel logging field `foo`"));
}

#[test]
fn otel_error_unknown_field_lists_expected() {
    let e = syn::parse_str::<OTelLogging>("{ foo: true }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("resource_attributes"));
    assert!(e.to_string().contains("max_export_batch_size"));
    assert!(e.to_string().contains("flush_timeout"));
}

#[test]
fn otel_error_logging_field_is_not_accepted() {
    let e = syn::parse_str::<OTelLogging>("{ level: info }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("unknown otel logging field `level`"));
}

#[test]
fn otel_error_missing_colon() {
    let e = syn::parse_str::<OTelLogging>("{ enable true }")
        .err()
        .unwrap();
    assert!(e.to_string().contains("expected `:`"));
}

#[test]
fn otel_error_missing_value() {
    assert!(syn::parse_str::<OTelLogging>("{ endpoint: }").is_err());
}

#[test]
fn otel_error_invalid_header_pair() {
    assert!(syn::parse_str::<OTelLogging>(r#"{ headers: [("a")] }"#).is_err());
}

#[test]
fn otel_error_string_key() {
    assert!(syn::parse_str::<OTelLogging>(r#"{ "enable": true }"#).is_err());
}

#[test]
fn otel_error_missing_braces() {
    assert!(syn::parse_str::<OTelLogging>("enable: true").is_err());
}

#[test]
fn otel_error_empty_input() {
    assert!(syn::parse_str::<OTelLogging>("").is_err());
}

#[test]
fn otel_error_trailing_tokens() {
    assert!(syn::parse_str::<OTelLogging>("{ enable: true } extra").is_err());
}
