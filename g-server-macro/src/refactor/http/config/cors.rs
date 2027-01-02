use super::super::super::utils::consume_comma;
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Ident, Token};

use super::super::super::types::{
    bool_expr::BoolExpr, duration_expr::DurationExpr, list_http_method_expr::ListMethodExpr,
    list_string_expr::ListStringExpr,
};

/// Parses(after `cors:`):
/// ```ignore
/// cors: {
///     allowed_origins:...,
///     allowed_methods:...,
///     allowed_headers:...,
///     exposed_headers:...,
///     allow_credentials:...,
///     max_age:...,
/// }
/// ```
///
/// Comma delimiters are optional.
/// Use `consume_comma`.
///
/// Repeated keys overwrite previous ones.
///
/// Default first, then assign non-none fields.
///
/// Each of fields types already implemented `Parse` and `ToTokens`.
#[derive(Default)]
pub(crate) struct Cors {
    pub allowed_origins: Option<ListStringExpr>,
    pub allowed_methods: Option<ListMethodExpr>,
    pub allowed_headers: Option<ListStringExpr>,
    pub exposed_headers: Option<ListStringExpr>,
    pub allow_credentials: Option<BoolExpr>,
    pub max_age: Option<DurationExpr>,
}

impl Cors {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        syn::braced!(content in input);

        let mut cors = Self::default();
        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "allowed_origins" => cors.allowed_origins = Some(content.parse()?),
                "allowed_methods" => cors.allowed_methods = Some(content.parse()?),
                "allowed_headers" => cors.allowed_headers = Some(content.parse()?),
                "exposed_headers" => cors.exposed_headers = Some(content.parse()?),
                "allow_credentials" => cors.allow_credentials = Some(content.parse()?),
                "max_age" => cors.max_age = Some(content.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown `cors` field `{key}`, expected one of: allowed_origins, \
                             allowed_methods, allowed_headers, exposed_headers, \
                             allow_credentials, max_age"
                        ),
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(cors)
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let Self {
            allowed_origins,
            allowed_methods,
            allowed_headers,
            exposed_headers,
            allow_credentials,
            max_age,
        } = self;

        let allowed_origins = allowed_origins
            .as_ref()
            .map(|v| quote!(__cors.allowed_origins = #v;));
        let allowed_methods = allowed_methods
            .as_ref()
            .map(|v| quote!(__cors.allowed_methods = #v;));
        let allowed_headers = allowed_headers
            .as_ref()
            .map(|v| quote!(__cors.allowed_headers = #v;));
        let exposed_headers = exposed_headers
            .as_ref()
            .map(|v| quote!(__cors.exposed_headers = #v;));
        let allow_credentials = allow_credentials
            .as_ref()
            .map(|v| quote!(__cors.allow_credentials = #v;));
        let max_age = max_age.as_ref().map(|v| quote!(__cors.max_age = #v;));

        quote! {{
            #[allow(unused_mut)]
            let mut __cors = <::g_server::http::Cors as ::core::default::Default>::default();
            #allowed_origins
            #allowed_methods
            #allowed_headers
            #exposed_headers
            #allow_credentials
            #max_age
            __cors
        }}
    }
}

impl Parse for Cors {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Cors {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
