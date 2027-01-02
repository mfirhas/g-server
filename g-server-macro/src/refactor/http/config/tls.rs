use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};

use super::super::super::types::{
    list_string_expr::ListStringExpr, str_expr::StrExpr, uint_expr::UIntExpr,
};
use super::super::super::utils::consume_comma;

/// Parses (after `tls:`):
/// ```ignore
/// tls: {
///     cert: ...,
///     key: ...,
///     redirect_from_port: ...,
///     client_cas: ...,
/// }
/// ```
///
/// Comma delimiters are optional.
///
/// Target: `::g_server::__gen::http::config::tls::Tls`
pub(crate) struct Tls {
    /// file path to certificate
    pub cert: Option<StrExpr>,
    /// file path to private key
    pub key: Option<StrExpr>,
    /// http port as source of redirection to https
    pub redirect_from_port: Option<UIntExpr>,
    /// list of client ca's certs for mTLS
    pub client_cas: Option<ListStringExpr>,
}

impl Tls {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        syn::braced!(content in input);

        let mut tls = Self {
            cert: None,
            key: None,
            redirect_from_port: None,
            client_cas: None,
        };

        while !content.is_empty() {
            let field: syn::Ident = content.parse()?;
            content.parse::<syn::Token![:]>()?;

            match field.to_string().as_str() {
                "cert" => tls.cert = Some(content.parse()?),
                "key" => tls.key = Some(content.parse()?),
                "redirect_from_port" => tls.redirect_from_port = Some(content.parse()?),
                "client_cas" => tls.client_cas = Some(content.parse()?),
                _ => {
                    return Err(syn::Error::new_spanned(
                        field,
                        "unknown TLS field; expected `cert`, `key`, `redirect_from_port`, or `client_cas`",
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(tls)
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let cert = self.cert.as_ref().map(|value| quote!(tls.cert = #value;));

        let key = self.key.as_ref().map(|value| quote!(tls.key = #value;));

        let redirect_from_port = self
            .redirect_from_port
            .as_ref()
            .map(|value| quote!(tls.redirect_from_port = Some(#value);));

        let client_cas = self
            .client_cas
            .as_ref()
            .map(|value| quote!(tls.client_cas = Some(#value);));

        quote! {
            {
                let mut tls = ::g_server::__gen::http::config::tls::Tls::default();

                #cert
                #key
                #redirect_from_port
                #client_cas

                tls
            }
        }
    }
}

impl Parse for Tls {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Tls {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
