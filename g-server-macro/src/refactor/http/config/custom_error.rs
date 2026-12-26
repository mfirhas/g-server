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
/// Generates `|| (#wrapped_expr).the_method()`, usable as
/// `fn() -> ::axum::response::Response`, where the method is one of:
/// - `.into_axum_json()`
/// - `.into_axum_string()`
/// - `.into_axum_html()`
pub(crate) struct CustomError(Ident, Expr);

impl CustomError {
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
            || (::core::convert::Into::<::g_server::http::Response<_>>::into(#expr)).#method()
        }
    }
}

impl Parse for CustomError {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for CustomError {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
