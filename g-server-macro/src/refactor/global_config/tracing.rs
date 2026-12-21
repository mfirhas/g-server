use quote::ToTokens;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Path};

use super::super::types::{duration_expr::DurationExpr, str_expr::StrExpr, uint_expr::UIntExpr};
use super::otel::otel_headers_attributes::OTelHeadersAttributes;
use super::otel::otel_tracing_sampling_strategy::OTelTracingSamplingStrategy;
use super::otel::otel_transport::OTelTransport;

use super::super::types::bool_expr::BoolExpr;
use super::logging::{LogFormat, LogLevel, LogOutput, LogTimeOffset};

/// Tracing configs
///
/// Each of fields already implemented `Parse` and `ToTokens`.
///
/// Generation is by defaulting it first, then assign each non-none fields.
///
/// To be parsed(after `:`):
///
/// ```ignore
/// tracing: {
///     enable: true,
///     level: info,
///     format: pretty,
///     time_offset: utc,
///     target: stdout,
///     capture_log: true,
///     correlation_id: uuid_v4,
///     otel: {
///         enable: true,
///         endpoint: "http:://...",
///         sampling_strategy: parent_based_always_on,
///         distributed: true,
///         transport: grpc,
///         headers: [(k, v), ...],
///         resource_attributes: [(k, v), ...],
///         buffered: true,
///         scheduled_delay: 500ms,
///         export_timeout: 400ms,
///         max_queue_size: 123,
///         max_export_batch_size: 256,
///         flush_timeout: 1s,
///     },
/// }
/// ```
pub struct Tracing {
    pub enable: Option<BoolExpr>,
    /// Setup maximum tracing level: error -> warn -> info -> debug, -> trace,
    ///
    /// error is minimum level.
    ///
    /// trace is maximum level.
    ///
    /// RUST_LOG is listened, then smallest wins.
    ///
    /// Default is `info`
    pub level: Option<LogLevel>,

    /// Tracing logs format:
    ///
    /// - `default`: normal one-line log format. (default)
    /// - `pretty`: pretty multi-line log format.
    /// - `json`: json format
    pub format: Option<LogFormat>,

    /// Trace logs timestamp offset.
    ///
    /// Time format is RFC 3339.
    ///
    /// Defaults to `utc`.
    pub time_offset: Option<LogTimeOffset>,

    pub target: Option<LogOutput>,

    pub capture_log: Option<BoolExpr>,

    pub correlation_id: Option<CorrelationId>,

    pub otel: Option<OTelTracing>,
}

impl Tracing {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        todo!()
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        todo!()
    }
}

impl Parse for Tracing {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Tracing {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

/// Parse one of these(after `:`):
/// - correlation_id: uuid_v4
/// - correlation_id: uuid_v7
/// - correlation_id: custom(some::path::to::function)
///
/// Note: parser accepts:
/// - literal string: "uuid_v4", "uuid_v7", "custom(some::path::to::function)"
/// - literal unquoted: uuid_v4, uuid_v7, custom(some::path::to::function)
/// - path, field, function call, method call, reference: all return values of literal string
///
/// Into this:
/// uuid_v4 -> ::g_server::__gen::config::tracing::CorrelationId::default()
/// uuid_v7 -> ::g_server::__gen::config::tracing::CorrelationId::new_uuid_v7()
/// custom(some::path::to::function) -> ::g_server::__gen::config::tracing::CorrelationId::new_custom(some::path::to::function)
///
/// custom function signature is: `fn() -> Result<g_server::http::HeaderValue, String>`
pub(crate) struct CorrelationId(Path);

impl CorrelationId {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        todo!()
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        todo!()
    }
}

impl Parse for CorrelationId {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for CorrelationId {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// ---------------------------------- otel tracing ----------------------------------

/// Each of fields already implemented Parse and ToTokens
pub(crate) struct OTelTracing {
    pub enable: Option<BoolExpr>,
    pub endpoint: Option<StrExpr>,
    pub sampling_strategy: Option<OTelTracingSamplingStrategy>,
    /// `true`: accept traceparent header, connecting multiple distributed traces.
    /// `false`: traces are isolated, no inbound, no outbound.
    pub distributed: Option<BoolExpr>,
    /// Transport protocol for export
    pub transport: Option<OTelTransport>,

    /// Headers to be sent to otel collector, if needed
    pub headers: Option<OTelHeadersAttributes>,
    pub resource_attributes: Option<OTelHeadersAttributes>,

    /// Buffer the exports in batches
    pub buffered: Option<BoolExpr>,
    pub scheduled_delay: Option<DurationExpr>,
    pub export_timeout: Option<DurationExpr>,
    pub max_queue_size: Option<UIntExpr>,
    pub max_export_batch_size: Option<UIntExpr>,

    /// Timeout for flush operation before shutting down
    pub flush_timeout: Option<DurationExpr>,
}

impl OTelTracing {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        todo!()
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        todo!()
    }
}

impl Parse for OTelTracing {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTelTracing {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
