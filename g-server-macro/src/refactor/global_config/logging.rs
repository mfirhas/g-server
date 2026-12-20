use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Ident, Token, braced};

use crate::refactor::types::{
    bool_expr::BoolExpr, duration_expr::DurationExpr, str_expr::StrExpr, uint_expr::UIntExpr,
};

mod log_level;
#[cfg(test)]
mod log_level_test;

mod log_format;
#[cfg(test)]
mod log_format_test;

mod log_output;
#[cfg(test)]
mod log_output_test;

mod log_time_offset;
#[cfg(test)]
mod log_time_offset_test;

mod logger_init;
#[cfg(test)]
mod logger_init_test;

/// Parses a field value into `slot`, rejecting duplicates.
fn set_field<T: Parse>(
    slot: &mut Option<T>,
    key: &Ident,
    input: ParseStream<'_>,
) -> syn::Result<()> {
    if slot.is_some() {
        return Err(syn::Error::new(
            key.span(),
            format!("duplicate field `{key}`"),
        ));
    }
    *slot = Some(input.parse()?);
    Ok(())
}

/// Logging config:
///
/// # Example:
///
/// *Note: commas are optional
///
/// ```ignored
/// logging: {
///     enable: true,
///     level: info,
///     format: pretty,
///     time_offset: utc,
///     target: stdout,
///     init_fn: path::to::my_init_async_fn,
///     otel: {
///         enable: true,
///         endpoint: "http://api.otel.com/v1/...",
///         transport: http,
///         headers: [("key1", "val"), (path::to::KEY, VAL), ...],
///         resource_attributes: IterableContainingKeyVals,
///         buffered: true,
///         scheduled_delay: 5000ms,
///         export_timeout: 2s,
///         max_queue_size: 500,
///         max_export_batch_size: 250,
///         flush_timeout : 5s,
///     },
/// }
/// ```
///
/// Parsed into:
/// `::g_server::__gen::config::logging::Logging`
/// ```rust,ignored
/// pub struct Logging {
///     pub enable: bool,
///     /// Max log level.
///     ///
///     /// All levels above this won't be logged.
///     pub level: LogLevel,
///     /// Logging format: default(normal oneline log), pretty(multiline), json.
///     pub format: LogFormat,
///     /// Timestamp offset: utc(0) or local
///     pub time_offset: LogTimeOffset,
///     /// Set logs target: stdout, stderr, or directly to file
///     pub target: LogOutput,
///     /// `init()` function to initializes the logger
///     pub init_fn: fn(
///         LoggerInitParams,
///     ) -> std::pin::Pin<
///         std::boxed::Box<dyn std::future::Future<Output = Result<(), String>> + Send>,
///     >,
///     pub otel: Option<OTelLogging>,
/// }
/// ```
/// It implements default, so make it default first, then assign non-None config fields.
pub(crate) struct Logging {
    pub enable: Option<BoolExpr>,
    /// Max log level.
    ///
    /// All levels above this won't be logged.
    pub level: Option<log_level::LogLevel>,
    /// Logging format: default(normal oneline log), pretty(multiline), json.
    pub format: Option<log_format::LogFormat>,
    /// Timestamp offset: utc(0) or local
    pub time_offset: Option<log_time_offset::LogTimeOffset>,
    /// Set logs target: stdout, stderr, or directly to file
    pub target: Option<log_output::LogOutput>,

    /// `init()` function to initializes the logger
    pub init_fn: Option<logger_init::LogInitFn>,
    pub otel: Option<OTelLogging>,
}

impl Logging {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut level = None;
        let mut format = None;
        let mut time_offset = None;
        let mut target = None;
        let mut init_fn = None;
        let mut otel = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => set_field(&mut enable, &key, &content)?,
                "level" => set_field(&mut level, &key, &content)?,
                "format" => set_field(&mut format, &key, &content)?,
                "time_offset" => set_field(&mut time_offset, &key, &content)?,
                "target" => set_field(&mut target, &key, &content)?,
                "init_fn" => set_field(&mut init_fn, &key, &content)?,
                "otel" => set_field(&mut otel, &key, &content)?,
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown logging field `{key}`, expected one of: enable, level, \
                             format, time_offset, target, init_fn, otel"
                        ),
                    ));
                }
            }

            // Optional comma.
            if content.peek(Token![,]) {
                content.parse::<Token![,]>()?;
            }
        }

        Ok(Self {
            enable,
            level,
            format,
            time_offset,
            target,
            init_fn,
            otel,
        })
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let ty = quote!(::g_server::__gen::config::logging::Logging);

        let mut assigns: Vec<TokenStream> = Vec::new();

        if let Some(v) = &self.enable {
            assigns.push(quote!(__logging.enable = #v;));
        }
        if let Some(v) = &self.level {
            assigns.push(quote!(__logging.level = #v;));
        }
        if let Some(v) = &self.format {
            assigns.push(quote!(__logging.format = #v;));
        }
        if let Some(v) = &self.time_offset {
            assigns.push(quote!(__logging.time_offset = #v;));
        }
        if let Some(v) = &self.target {
            assigns.push(quote!(__logging.target = #v;));
        }
        if let Some(v) = &self.init_fn {
            assigns.push(quote!(__logging.init_fn = #v;));
        }
        // `otel` is `Option<OTelLogging>` in the target, so wrap it.
        if let Some(v) = &self.otel {
            assigns.push(quote!(__logging.otel = ::core::option::Option::Some(#v);));
        }

        quote! {{
            #[allow(unused_mut)]
            let mut __logging = <#ty as ::core::default::Default>::default();
            #(#assigns)*
            __logging
        }}
    }
}

impl Parse for Logging {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Logging {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// --------------------------------------------------------------------------------------------------
// ------------------------------------------ otel logging ------------------------------------------
// --------------------------------------------------------------------------------------------------
use super::otel::{otel_headers_attributes::OTelHeadersAttributes, otel_transport::OTelTransport};

pub(crate) struct OTelLogging {
    pub enable: Option<BoolExpr>,
    pub endpoint: Option<StrExpr>,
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

impl OTelLogging {
    /// Parses `{ key: value, ... }`. Commas are optional.
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut endpoint = None;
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
                "enable" => set_field(&mut enable, &key, &content)?,
                "endpoint" => set_field(&mut endpoint, &key, &content)?,
                "transport" => set_field(&mut transport, &key, &content)?,
                "headers" => set_field(&mut headers, &key, &content)?,
                "resource_attributes" => set_field(&mut resource_attributes, &key, &content)?,
                "buffered" => set_field(&mut buffered, &key, &content)?,
                "scheduled_delay" => set_field(&mut scheduled_delay, &key, &content)?,
                "export_timeout" => set_field(&mut export_timeout, &key, &content)?,
                "max_queue_size" => set_field(&mut max_queue_size, &key, &content)?,
                "max_export_batch_size" => set_field(&mut max_export_batch_size, &key, &content)?,
                "flush_timeout" => set_field(&mut flush_timeout, &key, &content)?,
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown otel logging field `{key}`, expected one of: enable, \
                             endpoint, transport, headers, resource_attributes, buffered, \
                             scheduled_delay, export_timeout, max_queue_size, \
                             max_export_batch_size, flush_timeout"
                        ),
                    ));
                }
            }

            // Optional comma.
            if content.peek(Token![,]) {
                content.parse::<Token![,]>()?;
            }
        }

        Ok(Self {
            enable,
            endpoint,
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

    /// Target: g_server::__gen::config::logging::OTelLogging
    ///
    /// Starts from `Default`, then assigns only the fields that were configured.
    fn to_tokens(&self) -> TokenStream {
        let ty = quote!(::g_server::__gen::config::logging::OTelLogging);

        let mut assigns: Vec<TokenStream> = Vec::new();

        if let Some(v) = &self.enable {
            assigns.push(quote!(__otel.enable = #v;));
        }
        if let Some(v) = &self.endpoint {
            assigns.push(quote!(__otel.endpoint = #v;));
        }
        if let Some(v) = &self.transport {
            assigns.push(quote!(__otel.transport = #v;));
        }
        if let Some(v) = &self.headers {
            assigns.push(quote!(__otel.headers = #v;));
        }
        if let Some(v) = &self.resource_attributes {
            assigns.push(quote!(__otel.resource_attributes = #v;));
        }
        if let Some(v) = &self.buffered {
            assigns.push(quote!(__otel.buffered = #v;));
        }
        if let Some(v) = &self.scheduled_delay {
            assigns.push(quote!(__otel.scheduled_delay = #v;));
        }
        if let Some(v) = &self.export_timeout {
            assigns.push(quote!(__otel.export_timeout = #v;));
        }
        if let Some(v) = &self.max_queue_size {
            assigns.push(quote!(__otel.max_queue_size = #v;));
        }
        if let Some(v) = &self.max_export_batch_size {
            assigns.push(quote!(__otel.max_export_batch_size = #v;));
        }
        if let Some(v) = &self.flush_timeout {
            assigns.push(quote!(__otel.flush_timeout = #v;));
        }

        quote! {{
            #[allow(unused_mut)]
            let mut __otel = <#ty as ::core::default::Default>::default();
            #(#assigns)*
            __otel
        }}
    }
}

impl Parse for OTelLogging {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTelLogging {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
