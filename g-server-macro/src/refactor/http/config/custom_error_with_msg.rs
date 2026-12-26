use proc_macro2::Ident;
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, parenthesized,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Parses (keywords are case-insensitive):
///
/// - `json(expr)`
/// - `text(expr)` or `string(expr)`
/// - `html(expr)`
///
/// Where `expr` is anything satisfying `Into<::g_server::http::Response<T>>`.
///
/// Generates `|err: &str| (#wrapped_expr).err_msg(err).the_method()`, usable as
/// `fn(&str) -> ::axum::response::Response`, where the method is one of:
/// - `.into_axum_json()`
/// - `.into_axum_string()`
/// - `.into_axum_html()`
///
/// `.err_msg(err)` comes from a trait the user implements.
pub(crate) struct CustomErrorWithMsg(Ident, Expr);

impl CustomErrorWithMsg {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name: Ident = input.parse()?;

        if !matches!(
            name.to_string().to_ascii_lowercase().as_str(),
            "json" | "text" | "string" | "html"
        ) {
            return Err(syn::Error::new(
                name.span(),
                "expected `json`, `text`, `string`, or `html` (any case)",
            ));
        }

        let content;
        parenthesized!(content in input);

        Ok(Self(name, content.parse()?))
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let Self(name, expr) = self;

        let method = match name.to_string().to_ascii_lowercase().as_str() {
            "json" => quote!(into_axum_json),
            "text" | "string" => quote!(into_axum_string),
            "html" => quote!(into_axum_html),
            _ => unreachable!(
                "invalid response type, expected `json`, `text`, `string`, or `html` (any case)"
            ),
        };

        // Spanned to `expr`, so a failed `Into` bound points at the user's code
        quote_spanned! {expr.span()=>
            |err: &str| (::core::convert::Into::<::g_server::http::Response<_>>::into(#expr)).err_msg(err).#method()
        }
    }
}

impl Parse for CustomErrorWithMsg {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for CustomErrorWithMsg {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
