use super::super::utils::consume_comma;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{Ident, Token, braced};

use crate::refactor::types::{
    bool_expr::BoolExpr, duration_expr::DurationExpr, str_expr::StrExpr, uint_expr::UIntExpr,
};

mod log_level;
pub(crate) use log_level::LogLevel;
#[cfg(test)]
mod log_level_test;

mod log_format;
pub(crate) use log_format::LogFormat;
#[cfg(test)]
mod log_format_test;

mod log_output;
pub(crate) use log_output::LogOutput;
#[cfg(test)]
mod log_output_test;

mod log_time_offset;
pub(crate) use log_time_offset::LogTimeOffset;
#[cfg(test)]
mod log_time_offset_test;

mod logger_init;
#[cfg(test)]
mod logger_init_test;

/// Parses a field value into `slot`. A repeated key overwrites the earlier one (last wins).
pub(crate) fn set_field<T: Parse>(slot: &mut Option<T>, input: ParseStream<'_>) -> syn::Result<()> {
    *slot = Some(input.parse()?);
    Ok(())
}

/// Represents logging config.
///
/// Parses logging config's object.
///
/// # Example:
///
/// *Note: comma delimiters are optional
///
/// ```ignore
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
/// ```rust,ignore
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
                "enable" => set_field(&mut enable, &content)?,
                "level" => set_field(&mut level, &content)?,
                "format" => set_field(&mut format, &content)?,
                "time_offset" => set_field(&mut time_offset, &content)?,
                "target" => set_field(&mut target, &content)?,
                "init_fn" => set_field(&mut init_fn, &content)?,
                "otel" => set_field(&mut otel, &content)?,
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
            consume_comma(&content)?;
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
            assigns.push(quote_spanned!(v.span()=> __logging.enable = #v;));
        }
        if let Some(v) = &self.level {
            assigns.push(quote_spanned!(v.span()=> __logging.level = #v;));
        }
        if let Some(v) = &self.format {
            assigns.push(quote_spanned!(v.span()=> __logging.format = #v;));
        }
        if let Some(v) = &self.time_offset {
            assigns.push(quote_spanned!(v.span()=> __logging.time_offset = #v;));
        }
        if let Some(v) = &self.target {
            assigns.push(quote_spanned!(v.span()=> __logging.target = #v;));
        }
        if let Some(v) = &self.init_fn {
            assigns.push(quote_spanned!(v.span()=> __logging.init_fn = #v;));
        }

        // `otel` is `Option<OTelLogging>` in the target, so wrap it.
        if let Some(v) = &self.otel {
            assigns.push(quote_spanned! {
                v.span()=>
                __logging.otel = ::core::option::Option::Some(#v);
            });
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
                "enable" => set_field(&mut enable, &content)?,
                "endpoint" => set_field(&mut endpoint, &content)?,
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
                            "unknown otel logging field `{key}`, expected one of: enable, \
                             endpoint, transport, headers, resource_attributes, buffered, \
                             scheduled_delay, export_timeout, max_queue_size, \
                             max_export_batch_size, flush_timeout"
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
            assigns.push(quote_spanned!(v.span()=> __otel.enable = #v;));
        }
        if let Some(v) = &self.endpoint {
            assigns.push(quote_spanned!(v.span()=> __otel.endpoint = #v;));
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
