use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Ident, Token, braced,
    parse::{Parse, ParseStream},
};

use super::super::super::types::{bool_expr::BoolExpr, str_expr::StrExpr};
use super::super::super::utils::consume_comma;

/// Parses(after `:`):
/// ```ignore
/// prometheus: {
///     enable: true,
///     endpoint: "http://"
/// }
/// ```
///
/// Commas are optional
///
/// Duplicate fields overwrite previous ones.
///
/// Use `consume_comma` function to parse comma.
///
/// ToTokens target: ::g_server::__gen::config::metrics::Prometheus
/// ```rust,ignore
/// #[derive(Debug, Clone, Copy)]
/// pub struct Prometheus {
///     pub enable: bool,
///     pub endpoint: &'static str,
/// }
/// ```
///
/// Default it first before assigning non-none configs.
pub(crate) struct Prometheus {
    pub enable: Option<BoolExpr>,
    pub endpoint: Option<StrExpr>,
}

impl Prometheus {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut enable = None;
        let mut endpoint = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "enable" => enable = Some(content.parse::<BoolExpr>()?),
                "endpoint" => endpoint = Some(content.parse::<StrExpr>()?),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!("unknown field `{key}`, expected `enable` or `endpoint`"),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self { enable, endpoint })
    }

    fn to_tokens(&self) -> TokenStream {
        let enable = self
            .enable
            .as_ref()
            .map(|value| quote!(__prometheus.enable = #value;));
        let endpoint = self
            .endpoint
            .as_ref()
            .map(|value| quote!(__prometheus.endpoint = #value;));

        quote! {{
            let mut __prometheus =
                <::g_server::__gen::config::metrics::Prometheus as ::core::default::Default>::default();
            #enable
            #endpoint
            __prometheus
        }}
    }
}

impl Parse for Prometheus {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Prometheus {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
