use super::super::utils::consume_comma;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{Ident, Token, braced};

use super::super::types::{bool_expr::BoolExpr, duration_expr::DurationExpr, str_expr::StrExpr};
use super::logging::set_field;
use super::otel::{
    otel_headers_attributes::OTelHeadersAttributes, otel_metrics_bucket_histogram::BucketHistogram,
    otel_metrics_temporality::Temporality, otel_transport::OTelTransport,
};

mod system_metrics;
#[cfg(test)]
mod system_metrics_test;

mod metrics_type;
#[cfg(test)]
mod metrics_type_test;

mod app_metrics;
#[cfg(test)]
mod app_metrics_test;

mod prometheus;
#[cfg(test)]
mod prometheus_test;

mod metrics_init;
#[cfg(test)]
mod metrics_init_test;

// --------------------------------------------------------------------------------------------------
// --------------------------------------------- metrics --------------------------------------------
// --------------------------------------------------------------------------------------------------

/// Represents metrics config.
///
/// Parses metrics config's object.
///
/// Metrics config. Commas are optional, and a repeated key overwrites the earlier one.
///
/// ```ignore
/// metrics: {
///     enable: true,
///     system_metrics: ...,
///     app_metrics: ...,
///     prometheus: ...,
///     init_fn: path::to::my_init_fn,
///     otel: { ... },
/// }
/// ```
///
/// Parsed into `::g_server::__gen::config::metrics::Metrics`.
pub(crate) struct Metrics {
    pub enable: Option<BoolExpr>,

    pub system_metrics: Option<system_metrics::SystemMetrics>,

    pub app_metrics: Option<app_metrics::AppMetrics>,

    pub prometheus: Option<prometheus::Prometheus>,

    /// `init()` function to initializes the metrics recorder
    pub init_fn: Option<metrics_init::InitFn>,

    pub otel: Option<OTelMetrics>,
}

impl Metrics {
    /// Parses `{ key: value, ... }`. Commas are optional.
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut system_metrics = None;
        let mut app_metrics = None;
        let mut prometheus = None;
        let mut init_fn = None;
        let mut otel = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => set_field(&mut enable, &content)?,
                "system_metrics" => set_field(&mut system_metrics, &content)?,
                "app_metrics" => set_field(&mut app_metrics, &content)?,
                "prometheus" => set_field(&mut prometheus, &content)?,
                "init_fn" => set_field(&mut init_fn, &content)?,
                "otel" => set_field(&mut otel, &content)?,
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown metrics field `{key}`, expected one of: enable, \
                             system_metrics, app_metrics, prometheus, init_fn, otel"
                        ),
                    ));
                }
            }

            // Optional comma.
            consume_comma(&content)?;
        }

        Ok(Self {
            enable,
            system_metrics,
            app_metrics,
            prometheus,
            init_fn,
            otel,
        })
    }

    /// Target: g_server::__gen::config::metrics::Metrics
    ///
    /// Starts from `Default`, then assigns only the fields that were configured.
    fn to_tokens(&self) -> TokenStream {
        let ty = quote!(::g_server::__gen::config::metrics::Metrics);

        let mut assigns: Vec<TokenStream> = Vec::new();

        if let Some(v) = &self.enable {
            assigns.push(quote_spanned!(v.span()=> __metrics.enable = #v;));
        }
        if let Some(v) = &self.system_metrics {
            assigns.push(quote_spanned!(v.span()=> __metrics.system_metrics = #v;));
        }
        if let Some(v) = &self.app_metrics {
            assigns.push(quote_spanned!(v.span()=> __metrics.app_metrics = #v;));
        }
        if let Some(v) = &self.prometheus {
            assigns.push(quote_spanned!(v.span()=> __metrics.prometheus = #v;));
        }
        if let Some(v) = &self.init_fn {
            assigns.push(quote_spanned!(v.span()=> __metrics.init_fn = #v;));
        }

        // `otel` is `Option<OTelMetrics>` in the target, so wrap it.
        if let Some(v) = &self.otel {
            assigns.push(quote_spanned! {
                v.span()=>
                __metrics.otel = ::core::option::Option::Some(#v);
            });
        }

        quote! {{
            #[allow(unused_mut)]
            let mut __metrics = <#ty as ::core::default::Default>::default();
            #(#assigns)*
            __metrics
        }}
    }
}

impl Parse for Metrics {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Metrics {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// --------------------------------------------------------------------------------------------------
// ------------------------------------------ otel metrics ------------------------------------------
// --------------------------------------------------------------------------------------------------

pub(crate) struct OTelMetrics {
    pub enable: Option<BoolExpr>,
    pub endpoint: Option<StrExpr>,
    pub temporality: Option<Temporality>,
    pub aggregation: Option<BucketHistogram>,
    /// Transport protocol for export
    pub transport: Option<OTelTransport>,

    /// Headers to be sent to otel collector, if needed
    pub headers: Option<OTelHeadersAttributes>,
    pub resource_attributes: Option<OTelHeadersAttributes>,

    pub scheduled_delay: Option<DurationExpr>,
    pub export_timeout: Option<DurationExpr>,

    /// Timeout for flush operation before shutting down
    pub flush_timeout: Option<DurationExpr>,
}

impl OTelMetrics {
    /// Parses `{ key: value, ... }`. Commas are optional.
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut endpoint = None;
        let mut temporality = None;
        let mut aggregation = None;
        let mut transport = None;
        let mut headers = None;
        let mut resource_attributes = None;
        let mut scheduled_delay = None;
        let mut export_timeout = None;
        let mut flush_timeout = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => set_field(&mut enable, &content)?,
                "endpoint" => set_field(&mut endpoint, &content)?,
                "temporality" => set_field(&mut temporality, &content)?,
                "aggregation" => set_field(&mut aggregation, &content)?,
                "transport" => set_field(&mut transport, &content)?,
                "headers" => set_field(&mut headers, &content)?,
                "resource_attributes" => set_field(&mut resource_attributes, &content)?,
                "scheduled_delay" => set_field(&mut scheduled_delay, &content)?,
                "export_timeout" => set_field(&mut export_timeout, &content)?,
                "flush_timeout" => set_field(&mut flush_timeout, &content)?,
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown otel metrics field `{key}`, expected one of: enable, \
                             endpoint, temporality, aggregation, transport, headers, \
                             resource_attributes, scheduled_delay, export_timeout, flush_timeout"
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
            temporality,
            aggregation,
            transport,
            headers,
            resource_attributes,
            scheduled_delay,
            export_timeout,
            flush_timeout,
        })
    }

    /// Target: g_server::__gen::config::metrics::OTelMetrics
    ///
    /// Starts from `Default`, then assigns only the fields that were configured.
    fn to_tokens(&self) -> TokenStream {
        let ty = quote!(::g_server::__gen::config::metrics::OTelMetrics);

        let mut assigns: Vec<TokenStream> = Vec::new();

        if let Some(v) = &self.enable {
            assigns.push(quote_spanned!(v.span()=> __otel.enable = #v;));
        }
        if let Some(v) = &self.endpoint {
            assigns.push(quote_spanned!(v.span()=> __otel.endpoint = #v;));
        }
        if let Some(v) = &self.temporality {
            assigns.push(quote_spanned!(v.span()=> __otel.temporality = #v;));
        }
        if let Some(v) = &self.aggregation {
            assigns.push(quote_spanned!(v.span()=> __otel.aggregation = #v;));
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
        if let Some(v) = &self.scheduled_delay {
            assigns.push(quote_spanned!(v.span()=> __otel.scheduled_delay = #v;));
        }
        if let Some(v) = &self.export_timeout {
            assigns.push(quote_spanned!(v.span()=> __otel.export_timeout = #v;));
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

impl Parse for OTelMetrics {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTelMetrics {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
