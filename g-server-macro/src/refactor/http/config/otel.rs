use super::super::super::utils::consume_comma;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Ident, Token, braced};

use super::super::super::types::str_expr::StrExpr;

/// Shared OpenTelemetry service info.
///
/// Parses:
/// ```ignore
/// otel: {
///     service_name: "my-service",
///     service_version: "1.0.0",
///     environment: "production",
/// }
/// ```
///
/// The caller consumes `otel:`, and this parses the braced block.
///
/// Target: `::g_server::__gen::http::config::otel::OTel`.
///
/// Every field is optional. Unset fields keep their `Default` value.
///
/// Comma delimiter is optional.
///
/// Repeating keys overwrite. Unknown keys are errors.
pub(crate) struct OTel {
    // ignored for now
    // pub tls_collector: todo!("mTLS config for authenticated otel collector"),
    /// Service name
    pub service_name: Option<StrExpr>,
    /// Service version
    pub service_version: Option<StrExpr>,
    /// Environment
    pub environment: Option<StrExpr>,
}

impl OTel {
    /// Parses `{ key: value, ... }`. Commas are optional, and a repeated key overwrites.
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut service_name = None;
        let mut service_version = None;
        let mut environment = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "service_name" => service_name = Some(content.parse()?),
                "service_version" => service_version = Some(content.parse()?),
                "environment" => environment = Some(content.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown otel field `{key}`, expected one of: service_name, \
                             service_version, environment"
                        ),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self {
            service_name,
            service_version,
            environment,
        })
    }

    /// Target: `::g_server::__gen::http::config::otel::OTel`
    ///
    /// Starts from `Default`, then assigns only the fields that were configured.
    fn to_tokens(&self) -> TokenStream {
        let ty = quote!(::g_server::__gen::http::config::otel::OTel);
        let default = quote!(<#ty as ::core::default::Default>::default());

        // Avoids an unused `mut` in the generated code.
        if self.service_name.is_none()
            && self.service_version.is_none()
            && self.environment.is_none()
        {
            return default;
        }

        let service_name = self
            .service_name
            .as_ref()
            .map(|v| quote!(__otel.service_name = #v;));
        let service_version = self
            .service_version
            .as_ref()
            .map(|v| quote!(__otel.service_version = #v;));
        let environment = self
            .environment
            .as_ref()
            .map(|v| quote!(__otel.environment = #v;));

        quote! {{
            let mut __otel = #default;
            #service_name
            #service_version
            #environment
            __otel
        }}
    }
}

impl Parse for OTel {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTel {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
