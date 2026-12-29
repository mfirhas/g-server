use super::utils::consume_comma;
use quote::ToTokens;
use syn::parse::{Parse, ParseStream};

pub(crate) mod graceful_shutdown;
#[cfg(test)]
mod graceful_shutdown_test;

pub(crate) mod logging;
#[cfg(test)]
mod logging_test;

pub(crate) mod metrics;
#[cfg(test)]
mod metrics_test;

pub(crate) mod tracing;
#[cfg(test)]
mod tracing_test;

mod otel;

pub(crate) struct GlobalConfig {
    /// toggle graceful shutdown
    pub graceful_shutdown: Option<graceful_shutdown::GracefulShutdown>,

    /// Logging config
    pub logging: Option<logging::Logging>,

    /// Tracing config
    pub tracing: Option<tracing::Tracing>,

    /// Metrics config
    pub metrics: Option<metrics::Metrics>,
}

impl GlobalConfig {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        syn::braced!(content in input);

        let mut config = Self {
            graceful_shutdown: None,
            logging: None,
            tracing: None,
            metrics: None,
        };

        while !content.is_empty() {
            let key: syn::Ident = content.parse()?;
            content.parse::<syn::Token![:]>()?;

            match key.to_string().as_str() {
                "graceful_shutdown" => {
                    config.graceful_shutdown = Some(content.parse()?);
                }
                "logging" => {
                    config.logging = Some(content.parse()?);
                }
                "tracing" => {
                    config.tracing = Some(content.parse()?);
                }
                "metrics" => {
                    config.metrics = Some(content.parse()?);
                }
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!("unknown global config key `{key}`"),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(config)
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let graceful_shutdown = self.graceful_shutdown.as_ref().map(|value| {
            quote::quote! {
                config.graceful_shutdown = Some(#value);
            }
        });

        let logging = self.logging.as_ref().map(|value| {
            quote::quote! {
                config.logging = Some(#value);
            }
        });

        let tracing = self.tracing.as_ref().map(|value| {
            quote::quote! {
                config.tracing = Some(#value);
            }
        });

        let metrics = self.metrics.as_ref().map(|value| {
            quote::quote! {
                config.metrics = Some(#value);
            }
        });

        quote::quote! {
            {
                let mut config = ::g_server::__gen::global_config::GlobalConfig::default();

                #graceful_shutdown
                #logging
                #tracing
                #metrics

                config
            }
        }
    }
}

impl Parse for GlobalConfig {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for GlobalConfig {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
