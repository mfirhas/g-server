use quote::ToTokens;
use syn::parse::{Parse, ParseStream};

use super::super::types::{
    bool_expr::BoolExpr, byte_size_expr::ByteSizeExpr, duration_expr::DurationExpr,
    str_expr::StrExpr, uint_expr::UIntExpr,
};

use super::super::utils::consume_comma;

mod otel;
#[cfg(test)]
mod otel_test;

mod compression;
#[cfg(test)]
mod compression_test;

mod tls;
#[cfg(test)]
mod tls_test;

mod custom_error;
#[cfg(test)]
mod custom_error_test;

mod custom_error_with_msg;
#[cfg(test)]
mod custom_error_with_msg_test;

mod request_id;
#[cfg(test)]
mod request_id_test;

mod cors;
#[cfg(test)]
mod cors_test;

mod rate_limit;
#[cfg(test)]
mod rate_limit_test;

pub(crate) struct Config {
    /// Timeout in ms, default 5000 ms
    /// Accepts:
    /// - literal string, "20ms", "34s", "12"(default to ms)
    /// - literal unquoted, 20ms, 34s, 12(default to ms)
    /// - path, field, function call, method call, or reference containing string
    pub timeout: Option<DurationExpr>,
    /// Max concurrent requests
    pub concurrency_limit: Option<UIntExpr>,
    /// Request body limit in bytes, default: 2 MiB
    pub body_limit: Option<ByteSizeExpr>,
    /// Response body compression method: default all
    pub compression: Option<compression::Compression>,
    /// Remove repeated slash(es)
    pub normalize_endpoint: Option<BoolExpr>,

    /// Open Telemetry config
    pub otel: Option<otel::OTel>,

    /// TLS config
    pub tls: Option<tls::Tls>,

    /// Panic error
    pub panic_error: Option<custom_error_with_msg::CustomErrorWithMsg>,
    /// Custom timeout error
    pub timeout_error: Option<custom_error::CustomError>,
    /// Custom concurrency limit error
    pub concurrency_limit_error: Option<custom_error::CustomError>,
    /// Custom bad request error
    pub bad_request_error: Option<custom_error_with_msg::CustomErrorWithMsg>,
    /// Fallback error
    pub fallback_error: Option<custom_error::CustomError>,

    /// Request id
    pub request_id: Option<request_id::RequestId>,

    /// Cors
    pub cors: Option<cors::Cors>,

    /// rate limit using GCRA(leaky bucket)
    pub rate_limit: Option<rate_limit::RateLimit>,

    // file server configs
    /// directory to be served
    pub dir: Option<StrExpr>,
    /// fallback file in case file not found
    pub fallback_file: Option<StrExpr>,
    /// toggle filesystem embed,
    /// `dir` then is embedded into binary
    pub embed: Option<BoolExpr>,
}

impl Config {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        syn::braced!(content in input);

        let mut config = Self {
            timeout: None,
            concurrency_limit: None,
            body_limit: None,
            compression: None,
            normalize_endpoint: None,
            otel: None,
            tls: None,
            panic_error: None,
            timeout_error: None,
            concurrency_limit_error: None,
            bad_request_error: None,
            fallback_error: None,
            request_id: None,
            cors: None,
            rate_limit: None,
            dir: None,
            fallback_file: None,
            embed: None,
        };

        while !content.is_empty() {
            let key: syn::Ident = content.parse()?;
            content.parse::<syn::Token![:]>()?;

            match key.to_string().as_str() {
                "timeout" => config.timeout = Some(content.parse()?),
                "concurrency_limit" => config.concurrency_limit = Some(content.parse()?),
                "body_limit" => config.body_limit = Some(content.parse()?),
                "compression" => config.compression = Some(content.parse()?),
                "normalize_endpoint" => config.normalize_endpoint = Some(content.parse()?),
                "otel" => config.otel = Some(content.parse()?),
                "tls" => config.tls = Some(content.parse()?),
                "panic_error" => config.panic_error = Some(content.parse()?),
                "timeout_error" => config.timeout_error = Some(content.parse()?),
                "concurrency_limit_error" => {
                    config.concurrency_limit_error = Some(content.parse()?)
                }
                "bad_request_error" => config.bad_request_error = Some(content.parse()?),
                "fallback_error" => config.fallback_error = Some(content.parse()?),
                "request_id" => config.request_id = Some(content.parse()?),
                "cors" => config.cors = Some(content.parse()?),
                "rate_limit" => config.rate_limit = Some(content.parse()?),
                "dir" => config.dir = Some(content.parse()?),
                "fallback_file" => config.fallback_file = Some(content.parse()?),
                "embed" => config.embed = Some(content.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!("unknown config key `{key}`"),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(config)
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let timeout = self.timeout.as_ref().map(|value| {
            quote::quote! { config.timeout = Some(#value); }
        });
        let concurrency_limit = self.concurrency_limit.as_ref().map(|value| {
            quote::quote! { config.concurrency_limit = Some(#value); }
        });
        let body_limit = self.body_limit.as_ref().map(|value| {
            quote::quote! { config.body_limit = Some(#value); }
        });
        let compression = self.compression.as_ref().map(|value| {
            quote::quote! { config.compression = Some(#value); }
        });
        let normalize_endpoint = self.normalize_endpoint.as_ref().map(|value| {
            quote::quote! { config.normalize_endpoint = Some(#value); }
        });
        let otel = self.otel.as_ref().map(|value| {
            quote::quote! { config.otel = Some(#value); }
        });
        let tls = self.tls.as_ref().map(|value| {
            quote::quote! { config.tls = Some(#value); }
        });
        let panic_error = self.panic_error.as_ref().map(|value| {
            quote::quote! { config.panic_error = Some(#value); }
        });
        let timeout_error = self.timeout_error.as_ref().map(|value| {
            quote::quote! { config.timeout_error = Some(#value); }
        });
        let concurrency_limit_error = self.concurrency_limit_error.as_ref().map(|value| {
            quote::quote! { config.concurrency_limit_error = Some(#value); }
        });
        let bad_request_error = self.bad_request_error.as_ref().map(|value| {
            quote::quote! { config.bad_request_error = Some(#value); }
        });
        let fallback_error = self.fallback_error.as_ref().map(|value| {
            quote::quote! { config.fallback_error = Some(#value); }
        });
        let request_id = self.request_id.as_ref().map(|value| {
            quote::quote! { config.request_id = Some(#value); }
        });
        let cors = self.cors.as_ref().map(|value| {
            quote::quote! { config.cors = Some(#value); }
        });
        let rate_limit = self.rate_limit.as_ref().map(|value| {
            quote::quote! { config.rate_limit = Some(#value); }
        });
        let dir = self.dir.as_ref().map(|value| {
            quote::quote! { config.dir = Some(#value); }
        });
        let fallback_file = self.fallback_file.as_ref().map(|value| {
            quote::quote! { config.fallback_file = Some(#value); }
        });
        let embed = self.embed.as_ref().map(|value| {
            quote::quote! { config.embed = Some(#value); }
        });

        quote::quote! {
            {
                let mut config = ::g_server::__gen::config::Config::default();

                #timeout
                #concurrency_limit
                #body_limit
                #compression
                #normalize_endpoint
                #otel
                #tls
                #panic_error
                #timeout_error
                #concurrency_limit_error
                #bad_request_error
                #fallback_error
                #request_id
                #cors
                #rate_limit
                #dir
                #fallback_file
                #embed

                config
            }
        }
    }
}

impl Parse for Config {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Config {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
