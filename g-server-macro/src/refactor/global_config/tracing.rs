use super::super::utils::consume_comma;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{Expr, ExprCall, ExprLit, ExprPath, Ident, Lit, LitStr, Path, Token, braced};

use super::super::types::{duration_expr::DurationExpr, str_expr::StrExpr, uint_expr::UIntExpr};
use super::otel::otel_headers_attributes::OTelHeadersAttributes;
use super::otel::otel_tracing_sampling_strategy::OTelTracingSamplingStrategy;
use super::otel::otel_transport::OTelTransport;

use super::super::types::bool_expr::BoolExpr;
use super::logging::set_field; // in logging.rs: `pub(super) fn set_field`
use super::logging::{LogFormat, LogLevel, LogOutput, LogTimeOffset};

/// Represents tracing configs.
///
/// Parses tracing config's object.
///
/// Each of fields already implemented `Parse` and `ToTokens`.
///
/// Generation is by defaulting it first, then assign each non-none fields.
///
/// Commas are optional. A repeated key overwrites the earlier one (last wins).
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
    /// Parses `{ key: value, ... }`. Commas are optional, a repeated key overwrites.
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut level = None;
        let mut format = None;
        let mut time_offset = None;
        let mut target = None;
        let mut capture_log = None;
        let mut correlation_id = None;
        let mut otel = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => set_field(&mut enable, &content)?,
                "level" => set_field(&mut level, &content)?,
                "format" => set_field(&mut format, &content)?,
                "time_offset" => set_field(&mut time_offset, &content)?,
                "target" => set_field(&mut target, &content)?,
                "capture_log" => set_field(&mut capture_log, &content)?,
                "correlation_id" => set_field(&mut correlation_id, &content)?,
                "otel" => set_field(&mut otel, &content)?,
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown tracing field `{key}`, expected one of: enable, level, \
                             format, time_offset, target, capture_log, correlation_id, otel"
                        ),
                    ));
                }
            }

            // Optional comma.
            consume_comma(&content)?;
        }

        Ok(Self {
            enable,
            level,
            format,
            time_offset,
            target,
            capture_log,
            correlation_id,
            otel,
        })
    }

    /// Target: g_server::__gen::config::tracing::Tracing
    ///
    /// Starts from `Default`, then assigns only the fields that were configured.
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let ty = quote!(::g_server::__gen::config::tracing::Tracing);

        let mut assigns: Vec<TokenStream> = Vec::new();

        if let Some(v) = &self.enable {
            assigns.push(quote_spanned!(v.span()=> __tracing.enable = #v;));
        }
        if let Some(v) = &self.level {
            assigns.push(quote_spanned!(v.span()=> __tracing.level = #v;));
        }
        if let Some(v) = &self.format {
            assigns.push(quote_spanned!(v.span()=> __tracing.format = #v;));
        }
        if let Some(v) = &self.time_offset {
            assigns.push(quote_spanned!(v.span()=> __tracing.time_offset = #v;));
        }
        if let Some(v) = &self.target {
            assigns.push(quote_spanned!(v.span()=> __tracing.target = #v;));
        }
        if let Some(v) = &self.capture_log {
            assigns.push(quote_spanned!(v.span()=> __tracing.capture_log = #v;));
        }
        if let Some(v) = &self.correlation_id {
            assigns.push(quote_spanned!(v.span()=> __tracing.correlation_id = #v;));
        }

        // `otel` is `Option<OTelTracing>` in the target, so wrap it.
        if let Some(v) = &self.otel {
            assigns.push(quote_spanned! {
                v.span()=>
                __tracing.otel = ::core::option::Option::Some(#v);
            });
        }

        quote! {{
            #[allow(unused_mut)]
            let mut __tracing = <#ty as ::core::default::Default>::default();
            #(#assigns)*
            __tracing
        }}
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

// ---------------------------------- correlation id ----------------------------------

/// Parse one of these(after `:`):
/// - correlation_id: uuid_v4
/// - correlation_id: uuid_v7
/// - correlation_id: custom(some::path::to::function)
///
/// Note: parser accepts:
/// - literal string: "uuid_v4", "uuid_v7", "custom(some::path::to::function)"
/// - literal unquoted: uuid_v4, uuid_v7, custom(some::path::to::function)
/// - path, field, function call, method call, reference: all return values of literal string
///   (runtime: only "uuid_v4" / "uuid_v7"; a function path can't come from a string)
///
/// Into this:
/// uuid_v4 -> ::g_server::__gen::config::tracing::CorrelationId::default()
/// uuid_v7 -> ::g_server::__gen::config::tracing::CorrelationId::new_uuid_v7()
/// custom(some::path::to::function) -> ::g_server::__gen::config::tracing::CorrelationId::new_custom(some::path::to::function)
///
/// custom function signature is: `fn() -> Result<g_server::http::HeaderValue, String>`
pub(crate) struct CorrelationId(Expr);

/// Compile-time validation + tokens for the string form of a correlation id.
fn correlation_id_variant(strategy: &str, span: Span) -> syn::Result<TokenStream> {
    let ty = quote!(::g_server::__gen::config::tracing::CorrelationId);
    let err = |msg: String| syn::Error::new(span, msg);
    let s = strategy.trim();

    let (name, arg) = match s.split_once('(') {
        Some((n, rest)) => {
            let a = rest
                .strip_suffix(')')
                .ok_or_else(|| err("missing closing `)`".into()))?;
            (n.trim().to_ascii_lowercase(), Some(a.trim()))
        }
        None => (s.to_ascii_lowercase(), None),
    };

    match (name.as_str(), arg) {
        ("uuid_v4", None) => Ok(quote!(#ty::default())),
        ("uuid_v7", None) => Ok(quote!(#ty::new_uuid_v7())),
        ("uuid_v4" | "uuid_v7", Some(_)) => Err(err(format!("`{name}` does not take an argument"))),
        ("custom", Some(a)) => {
            let path: Path = syn::parse_str(a)
                .map_err(|e| err(format!("invalid custom function path `{a}`: {e}")))?;
            Ok(quote!(#ty::new_custom(#path)))
        }
        ("custom", None) => Err(err(
            "`custom` requires a function path, e.g. custom(my::function)".into(),
        )),
        _ => Err(err(
            "invalid correlation id, expected: uuid_v4, uuid_v7 or custom(path::to::function)"
                .into(),
        )),
    }
}

/// `custom(..)` callee.
fn is_custom_callee(func: &Expr) -> bool {
    matches!(
        func,
        Expr::Path(ExprPath { qself: None, path, .. }) if path.is_ident("custom")
    )
}

impl CorrelationId {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "uuid_v4", "uuid_v7", "custom(some::path)"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                correlation_id_variant(&s.value(), s.span())?;
                Ok(Self(expr))
            }
            // uuid_v4 / uuid_v7: a lone identifier is a bare literal.
            Expr::Path(ExprPath {
                qself: None, path, ..
            }) if path.get_ident().is_some() => {
                let id: &Ident = path.get_ident().unwrap();
                let name = id.to_string();

                if name.eq_ignore_ascii_case("custom") {
                    return Err(syn::Error::new(
                        id.span(),
                        "`custom` requires a function path, e.g. custom(my::function)",
                    ));
                }
                if correlation_id_variant(&name, id.span()).is_err() {
                    // Some other variable: checked at runtime.
                    return Ok(Self(expr));
                }
                let lit = LitStr::new(&name, id.span());
                Ok(Self(Expr::Lit(ExprLit {
                    attrs: vec![],
                    lit: Lit::Str(lit),
                })))
            }
            // custom(some::path::to::function): kept as a call, emitted as `new_custom(path)`.
            Expr::Call(ExprCall { func, args, .. }) if is_custom_callee(func) => {
                let is_path =
                    matches!(args.first(), Some(Expr::Path(ExprPath { qself: None, .. })));
                if args.len() != 1 || !is_path {
                    return Err(syn::Error::new(
                        args.span(),
                        "`custom` expects exactly one function path, e.g. custom(my::function)",
                    ));
                }
                Ok(Self(expr))
            }
            // Field, other call, method call, reference, multi-segment path: checked at runtime.
            _ => Ok(Self(expr)),
        }
    }

    /// Target: g_server::__gen::config::tracing::CorrelationId
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let ty = quote!(::g_server::__gen::config::tracing::CorrelationId);

        // Literal (bare or quoted): already validated in `parse`.
        if let Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) = expr
        {
            if let Ok(v) = correlation_id_variant(&s.value(), s.span()) {
                return v;
            }
        }

        // custom(path::to::function)
        if let Expr::Call(ExprCall { func, args, .. }) = expr {
            if is_custom_callee(func) {
                if let Some(Expr::Path(ExprPath { path, .. })) = args.first() {
                    return quote_spanned! {expr.span()=>
                        #ty::new_custom(#path)
                    };
                }
            }
        }

        // Anything else: resolved when the generated code runs.
        // A function path can't come from a string, so `custom(..)` must be a literal.
        quote_spanned! {expr.span()=>
            match ::core::convert::AsRef::<str>::as_ref(&(#expr))
                .trim()
                .to_ascii_lowercase()
                .as_str()
            {
                "uuid_v4" => #ty::default(),
                "uuid_v7" => #ty::new_uuid_v7(),
                __s => ::core::panic!(
                    "invalid correlation id `{}`, expected one of: uuid_v4, uuid_v7 \
                     (custom(path::to::function) must be written literally)",
                    __s
                ),
            }
        }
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
    /// Parses `{ key: value, ... }`. Commas are optional, a repeated key overwrites.
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut endpoint = None;
        let mut sampling_strategy = None;
        let mut distributed = None;
        let mut transport = None;
        let mut headers = None;
        let mut resource_attributes = None;
        let mut buffered = None;
        let mut scheduled_delay = None;
        let mut export_timeout = None;
        let mut max_queue_size = None;
        let mut max_export_batch_size = None;
        let mut flush_timeout = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => set_field(&mut enable, &content)?,
                "endpoint" => set_field(&mut endpoint, &content)?,
                "sampling_strategy" => set_field(&mut sampling_strategy, &content)?,
                "distributed" => set_field(&mut distributed, &content)?,
                "transport" => set_field(&mut transport, &content)?,
                "headers" => set_field(&mut headers, &content)?,
                "resource_attributes" => set_field(&mut resource_attributes, &content)?,
                "buffered" => set_field(&mut buffered, &content)?,
                "scheduled_delay" => set_field(&mut scheduled_delay, &content)?,
                "export_timeout" => set_field(&mut export_timeout, &content)?,
                "max_queue_size" => set_field(&mut max_queue_size, &content)?,
                "max_export_batch_size" => set_field(&mut max_export_batch_size, &content)?,
                "flush_timeout" => set_field(&mut flush_timeout, &content)?,
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown otel tracing field `{key}`, expected one of: enable, \
                             endpoint, sampling_strategy, distributed, transport, headers, \
                             resource_attributes, buffered, scheduled_delay, export_timeout, \
                             max_queue_size, max_export_batch_size, flush_timeout"
                        ),
                    ));
                }
            }

            // Optional comma.
            consume_comma(&content)?;
        }

        Ok(Self {
            enable,
            endpoint,
            sampling_strategy,
            distributed,
            transport,
            headers,
            resource_attributes,
            buffered,
            scheduled_delay,
            export_timeout,
            max_queue_size,
            max_export_batch_size,
            flush_timeout,
        })
    }

    /// Target: g_server::__gen::config::tracing::OTelTracing
    ///
    /// Starts from `Default`, then assigns only the fields that were configured.
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let ty = quote!(::g_server::__gen::config::tracing::OTelTracing);

        let mut assigns: Vec<TokenStream> = Vec::new();

        if let Some(v) = &self.enable {
            assigns.push(quote_spanned!(v.span()=> __otel.enable = #v;));
        }
        if let Some(v) = &self.endpoint {
            assigns.push(quote_spanned!(v.span()=> __otel.endpoint = #v;));
        }
        if let Some(v) = &self.sampling_strategy {
            assigns.push(quote_spanned!(v.span()=> __otel.sampling_strategy = #v;));
        }
        if let Some(v) = &self.distributed {
            assigns.push(quote_spanned!(v.span()=> __otel.distributed = #v;));
        }
        if let Some(v) = &self.transport {
            assigns.push(quote_spanned!(v.span()=> __otel.transport = #v;));
        }
        if let Some(v) = &self.headers {
            assigns.push(quote_spanned!(v.span()=> __otel.headers = #v;));
        }
        if let Some(v) = &self.resource_attributes {
            assigns.push(quote_spanned!(v.span()=> __otel.resource_attributes = #v;));
        }
        if let Some(v) = &self.buffered {
            assigns.push(quote_spanned!(v.span()=> __otel.buffered = #v;));
        }
        if let Some(v) = &self.scheduled_delay {
            assigns.push(quote_spanned!(v.span()=> __otel.scheduled_delay = #v;));
        }
        if let Some(v) = &self.export_timeout {
            assigns.push(quote_spanned!(v.span()=> __otel.export_timeout = #v;));
        }
        if let Some(v) = &self.max_queue_size {
            assigns.push(quote_spanned!(v.span()=> __otel.max_queue_size = #v;));
        }
        if let Some(v) = &self.max_export_batch_size {
            assigns.push(quote_spanned!(v.span()=> __otel.max_export_batch_size = #v;));
        }
        if let Some(v) = &self.flush_timeout {
            assigns.push(quote_spanned!(v.span()=> __otel.flush_timeout = #v;));
        }

        quote! {{
            #[allow(unused_mut)]
            let mut __otel = <#ty as ::core::default::Default>::default();
            #(#assigns)*
            __otel
        }}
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
