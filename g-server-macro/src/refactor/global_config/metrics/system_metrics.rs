use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Ident, Token, braced,
    parse::{Parse, ParseStream},
};

use super::super::super::utils::consume_comma;

use super::super::super::types::{
    bool_expr::BoolExpr, duration_expr::DurationExpr, str_expr::StrExpr,
};

use super::super::otel::otel_headers_attributes::OTelHeadersAttributes;

use super::metrics_type::MetricType;

/// Parses(after `:`):
/// ```ignore
/// system_metrics: {
///     enable: ...,
///     refresh_duration: ...,
///     cpu_usage: {
///         enable: ...,
///         name: ...,
///         metric_type: ...,
///         labels: ...,
///     },
///     memory_usage: { ... },
///     memory_avail: { ... },
///     disk_usage: { ... },
///     disk_avail: { ... },
///     network_received: { ... },
///     network_sent: { ... },
/// }
/// ```
///
/// Into: `::g_server::__gen::config::metrics::SystemMetrics` struct.
///
/// All keys are optional; omitted ones keep their defaults.
///
/// Comma delimiter is optional(use `consume_comma`).
///
/// Repeating keys are allowed and overwrite previous ones.
pub(crate) struct SystemMetrics {
    pub enable: Option<BoolExpr>,
    pub refresh_duration: Option<DurationExpr>,
    pub cpu_usage: Option<MetricsConfig>,
    pub memory_usage: Option<MetricsConfig>,
    pub memory_avail: Option<MetricsConfig>,
    pub disk_usage: Option<MetricsConfig>,
    pub disk_avail: Option<MetricsConfig>,
    pub network_received: Option<MetricsConfig>,
    pub network_sent: Option<MetricsConfig>,
}

impl SystemMetrics {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut refresh_duration = None;
        let mut cpu_usage = None;
        let mut memory_usage = None;
        let mut memory_avail = None;
        let mut disk_usage = None;
        let mut disk_avail = None;
        let mut network_received = None;
        let mut network_sent = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => enable = Some(content.parse()?),
                "refresh_duration" => refresh_duration = Some(content.parse()?),
                "cpu_usage" => cpu_usage = Some(content.parse()?),
                "memory_usage" => memory_usage = Some(content.parse()?),
                "memory_avail" => memory_avail = Some(content.parse()?),
                "disk_usage" => disk_usage = Some(content.parse()?),
                "disk_avail" => disk_avail = Some(content.parse()?),
                "network_received" => network_received = Some(content.parse()?),
                "network_sent" => network_sent = Some(content.parse()?),
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!("unknown `system_metrics` key `{other}`"),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self {
            enable,
            refresh_duration,
            cpu_usage,
            memory_usage,
            memory_avail,
            disk_usage,
            disk_avail,
            network_received,
            network_sent,
        })
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let enable = self.enable.as_ref().map(|v| quote!(__system.enable = #v;));
        let refresh_duration = self
            .refresh_duration
            .as_ref()
            .map(|v| quote!(__system.refresh_duration = #v;));

        let cpu_usage = self
            .cpu_usage
            .as_ref()
            .map(|m| m.assignments(quote!(__system.cpu_usage)));
        let memory_usage = self
            .memory_usage
            .as_ref()
            .map(|m| m.assignments(quote!(__system.memory_usage)));
        let memory_avail = self
            .memory_avail
            .as_ref()
            .map(|m| m.assignments(quote!(__system.memory_avail)));
        let disk_usage = self
            .disk_usage
            .as_ref()
            .map(|m| m.assignments(quote!(__system.disk_usage)));
        let disk_avail = self
            .disk_avail
            .as_ref()
            .map(|m| m.assignments(quote!(__system.disk_avail)));
        let network_received = self
            .network_received
            .as_ref()
            .map(|m| m.assignments(quote!(__system.network_received)));
        let network_sent = self
            .network_sent
            .as_ref()
            .map(|m| m.assignments(quote!(__system.network_sent)));

        quote! {{
            let mut __system = <::g_server::__gen::config::metrics::SystemMetrics
                as ::core::default::Default>::default();
            #enable
            #refresh_duration
            #cpu_usage
            #memory_usage
            #memory_avail
            #disk_usage
            #disk_avail
            #network_received
            #network_sent
            __system
        }}
    }
}

impl Parse for SystemMetrics {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for SystemMetrics {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// `MetricsConfig`

pub(crate) struct MetricsConfig {
    pub enable: Option<BoolExpr>,
    pub name: Option<StrExpr>,
    pub metric_type: Option<MetricType>,
    // labels is Vec<(String, String)>
    pub labels: Option<OTelHeadersAttributes>,
}

impl MetricsConfig {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut name = None;
        let mut metric_type = None;
        let mut labels = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => enable = Some(content.parse()?),
                "name" => name = Some(content.parse()?),
                "metric_type" => metric_type = Some(content.parse()?),
                "labels" => labels = Some(content.parse()?),
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown metric key `{other}`, expected: \
                             enable, name, metric_type, or labels"
                        ),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self {
            enable,
            name,
            metric_type,
            labels,
        })
    }

    /// Assigns only the keys the user wrote onto `target`, so that the
    /// defaults of that particular metric survive for the rest.
    fn assignments(&self, target: TokenStream) -> TokenStream {
        let enable = self.enable.as_ref().map(|v| quote!(#target.enable = #v;));
        let name = self
            .name
            .as_ref()
            .map(|v| quote!(#target.name = ::core::convert::Into::into(#v);));
        let metric_type = self
            .metric_type
            .as_ref()
            .map(|v| quote!(#target.metric_type = #v;));
        let labels = self.labels.as_ref().map(|v| quote!(#target.labels = #v;));

        quote! {
            #enable
            #name
            #metric_type
            #labels
        }
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let assignments = self.assignments(quote!(__metric));

        quote! {{
            let mut __metric = <::g_server::__gen::config::metrics::MetricsConfig
                as ::core::default::Default>::default();
            #assignments
            __metric
        }}
    }
}

impl Parse for MetricsConfig {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for MetricsConfig {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
