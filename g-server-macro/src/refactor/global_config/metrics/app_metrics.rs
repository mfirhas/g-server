use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Ident, Token, braced,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

use super::super::super::types::bool_expr::BoolExpr;
use super::super::super::types::str_expr::StrExpr;
use super::super::super::utils::consume_comma;
use super::metrics_type::MetricType;

/// Represents metrics app config.
///
/// Parses `app_metrics` config's object.
///
/// Parses(after `app_metrics:`):
/// ```ignore
/// app_metrics: {
///     enable: ...,
///     request_latency: {
///         enable: ...,
///         name: ...,
///         metric_type: ...,
///         label_name: {
///             method: ...,
///             route: ...,
///             status: ...,
///         },
///     },
///     requests_count: { ... },
///     active_requests: { ... },
///     request_body_size: { ... },
///     response_body_size: { ... },
/// }
/// ```
///
/// Into: `::g_server::__gen::config::metrics::AppMetrics` struct.
///
/// Default first, then assign.
///
/// Comma delimiter is optional.
///
/// Repeated keys overwrite previous ones.
///
/// `BoolExpr`, `StrExpr`, `MetricType` all already implemented `Parse` and `ToTokens`.
pub(crate) struct AppMetrics {
    pub enable: Option<BoolExpr>,
    pub request_latency: Option<AppMetricsConfig>,
    pub requests_count: Option<AppMetricsConfig>,
    pub active_requests: Option<AppMetricsConfig>,
    pub request_body_size: Option<AppMetricsConfig>,
    pub response_body_size: Option<AppMetricsConfig>,
}

impl AppMetrics {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut request_latency = None;
        let mut requests_count = None;
        let mut active_requests = None;
        let mut request_body_size = None;
        let mut response_body_size = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => enable = Some(content.parse()?),
                "request_latency" => request_latency = Some(content.parse()?),
                "requests_count" => requests_count = Some(content.parse()?),
                "active_requests" => active_requests = Some(content.parse()?),
                "request_body_size" => request_body_size = Some(content.parse()?),
                "response_body_size" => response_body_size = Some(content.parse()?),
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!("unknown `app_metrics` key `{other}`"),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self {
            enable,
            request_latency,
            requests_count,
            active_requests,
            request_body_size,
            response_body_size,
        })
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let enable = self.enable.as_ref().map(|v| quote!(__app.enable = #v;));
        let request_latency = self
            .request_latency
            .as_ref()
            .map(|m| m.assignments(quote_spanned!(m.span() => __app.request_latency)));
        let requests_count = self
            .requests_count
            .as_ref()
            .map(|m| m.assignments(quote_spanned!(m.span() => __app.requests_count)));
        let active_requests = self
            .active_requests
            .as_ref()
            .map(|m| m.assignments(quote_spanned!(m.span() => __app.active_requests)));
        let request_body_size = self
            .request_body_size
            .as_ref()
            .map(|m| m.assignments(quote_spanned!(m.span() => __app.request_body_size)));
        let response_body_size = self
            .response_body_size
            .as_ref()
            .map(|m| m.assignments(quote_spanned!(m.span() => __app.response_body_size)));

        quote! {{
            let mut __app = <::g_server::__gen::config::metrics::AppMetrics
                as ::core::default::Default>::default();
            #enable
            #request_latency
            #requests_count
            #active_requests
            #request_body_size
            #response_body_size
            __app
        }}
    }
}

impl Parse for AppMetrics {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for AppMetrics {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// -------------- AppMetricsConfig --------------

pub(crate) struct AppMetricsConfig {
    pub enable: Option<BoolExpr>,
    pub name: Option<StrExpr>,
    pub metric_type: Option<MetricType>,
    pub label_name: Option<LabelName>,
}

impl AppMetricsConfig {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut name = None;
        let mut metric_type = None;
        let mut label_name = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => enable = Some(content.parse()?),
                "name" => name = Some(content.parse()?),
                "metric_type" => metric_type = Some(content.parse()?),
                "label_name" => label_name = Some(content.parse()?),
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown metric key `{other}`, expected: \
                             enable, name, metric_type, or label_name"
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
            label_name,
        })
    }

    /// Assigns only the keys the user wrote onto `target`.
    fn assignments(&self, target: TokenStream) -> TokenStream {
        let enable = self.enable.as_ref().map(|v| quote!(#target.enable = #v;));
        let name = self
            .name
            .as_ref()
            .map(|v| quote_spanned!(v.span() => #target.name = ::core::convert::Into::into(#v);));
        let metric_type = self
            .metric_type
            .as_ref()
            .map(|v| quote_spanned!(v.span() => #target.metric_type = #v;));
        let label_name = self
            .label_name
            .as_ref()
            .map(|l| l.assignments(quote_spanned!(l.span() => #target.label_name)));

        quote! {
            #enable
            #name
            #metric_type
            #label_name
        }
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let assignments = self.assignments(quote!(__metric));

        quote! {{
            let mut __metric = <::g_server::__gen::config::metrics::AppMetricsConfig
                as ::core::default::Default>::default();
            #assignments
            __metric
        }}
    }
}

impl Parse for AppMetricsConfig {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for AppMetricsConfig {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// ---------------- LabelName ----------------

pub(crate) struct LabelName {
    pub method: Option<StrExpr>,
    pub route: Option<StrExpr>,
    pub status: Option<StrExpr>,
}

impl LabelName {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut method = None;
        let mut route = None;
        let mut status = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "method" => method = Some(content.parse()?),
                "route" => route = Some(content.parse()?),
                "status" => status = Some(content.parse()?),
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown `label_name` key `{other}`, expected: \
                             method, route, or status"
                        ),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self {
            method,
            route,
            status,
        })
    }

    /// Assigns only the keys the user wrote onto `target`.
    fn assignments(&self, target: TokenStream) -> TokenStream {
        let method = self
            .method
            .as_ref()
            .map(|v| quote_spanned!(v.span() => #target.method = ::core::convert::Into::into(#v);));
        let route = self
            .route
            .as_ref()
            .map(|v| quote_spanned!(v.span() => #target.route = ::core::convert::Into::into(#v);));
        let status = self
            .status
            .as_ref()
            .map(|v| quote_spanned!(v.span() => #target.status = ::core::convert::Into::into(#v);));

        quote! {
            #method
            #route
            #status
        }
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let assignments = self.assignments(quote!(__label));

        quote! {{
            let mut __label = <::g_server::__gen::config::metrics::LabelName
                as ::core::default::Default>::default();
            #assignments
            __label
        }}
    }
}

impl Parse for LabelName {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LabelName {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
