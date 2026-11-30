use crate::opentelemetry::{
    Key, StringValue,
    baggage::{BaggageExt, BaggageMetadata, KeyValueMetadata},
    global,
};
use crate::opentelemetry_http::HeaderInjector;
use crate::tracing_opentelemetry::OpenTelemetrySpanExt;

/// Injects the current OpenTelemetry context into HTTP headers.
///
/// Uses the globally configured text map propagator to inject trace context
/// and baggage into the provided headers.
///
/// # Example
///
/// ```rust,ignore
/// let mut request = client.get(url).build()?;
/// otel_inject_trace_context(request.headers_mut());
/// let response = client.execute(request).await?;
/// ```
///
/// # References
///
/// - [W3C Trace Context](https://www.w3.org/TR/trace-context/)
/// - [W3C Baggage](https://www.w3.org/TR/baggage/)
pub fn otel_inject_trace_context(headers: &mut crate::http::HeaderMap) {
    let context = crate::tracing::Span::current().context();

    global::get_text_map_propagator(|p| {
        p.inject_context(&context, &mut HeaderInjector(headers));
    });
}

/// Uses the globally configured text map propagator to inject the span's trace context,
/// and any baggage on it, into the provided headers.
///
/// The entries are merged into the baggage of the current span context.
/// Existing entries are kept, and entries with the same key are overwritten.
/// Nothing is attached to the current context, so later calls are unaffected.
///
/// # Example
///
/// ```rust,ignore
/// otel_inject_trace_context_with_baggage(
///     request.headers_mut(),
///     [("tenant_id", "456"), ("user_id", "123")],
/// );
/// ```
///
/// # References
///
/// - [W3C Baggage](https://www.w3.org/TR/baggage/)
/// - [W3C Trace Context](https://www.w3.org/TR/trace-context/)
pub fn otel_inject_trace_context_with_baggage<I, K, V>(
    headers: &mut crate::http::HeaderMap,
    baggage: I,
) where
    I: IntoIterator<Item = (K, V)>,
    K: Into<Key>,
    V: Into<StringValue>,
{
    let context = crate::tracing::Span::current().context().with_baggage(
        baggage
            .into_iter()
            .map(|(k, v)| KeyValueMetadata::new(k, v, BaggageMetadata::default())),
    );

    global::get_text_map_propagator(|p| {
        p.inject_context(&context, &mut HeaderInjector(headers));
    });
}
