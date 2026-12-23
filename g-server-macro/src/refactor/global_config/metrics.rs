use quote::ToTokens;
use syn::parse::{Parse, ParseStream};

use super::super::types::{bool_expr::BoolExpr, duration_expr::DurationExpr, str_expr::StrExpr};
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

// Metrics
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
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        todo!()
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        todo!()
    }
}

impl Parse for Metrics {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Metrics {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// OTelMetrics

pub(crate) struct OTelMetrics {
    pub enable: Option<BoolExpr>,
    pub endpoint: Option<StrExpr>,
    pub temporality: Option<Temporality>,
    pub aggregation: Option<BucketHistogram>,
    pub transport: Option<OTelTransport>,

    /// Headers to be sent to otel collector, if needed
    pub headers: Option<OTelHeadersAttributes>,
    pub resource_attributes: Option<OTelHeadersAttributes>,

    pub scheduled_delay: Option<DurationExpr>,
    pub export_timeout: Option<DurationExpr>,

    /// Timeout for flush operation before shutting down
    pub flush_timeout: Option<DurationExpr>,
}
