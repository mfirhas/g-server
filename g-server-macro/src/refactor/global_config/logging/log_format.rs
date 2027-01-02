use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Accepted formats:
/// Default
/// Pretty
/// Json
///
/// From: literal, path, field, function call, method call, reference.
/// It also take value from literal without double-quotes: default, Default, pretty, Pretty, etc.
/// Bare format names are turned into a string literal; any other expression
/// must evaluate to a string matching one of the formats.
pub(crate) struct LogFormat(Expr);

fn variant(format: &str, span: Span) -> syn::Result<TokenStream> {
    match format.trim().to_ascii_lowercase().as_str() {
        "default" => Ok(quote!(Default)),
        "pretty" => Ok(quote!(Pretty)),
        "json" => Ok(quote!(Json)),
        _ => Err(syn::Error::new(
            span,
            "invalid log format, expected: default, pretty, or json",
        )),
    }
}

impl LogFormat {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "json"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                variant(&s.value(), s.span())?;
                Ok(Self(expr))
            }
            // json / Json: a lone identifier is a bare literal(single segment).
            Expr::Path(ExprPath {
                qself: None, path, ..
            }) if path.get_ident().is_some() => {
                let id: &Ident = path.get_ident().unwrap();
                if variant(&id.to_string(), id.span()).is_err() {
                    return Ok(Self(expr));
                }
                let lit = LitStr::new(&id.to_string(), id.span());
                Ok(Self(Expr::Lit(ExprLit {
                    attrs: vec![],
                    lit: Lit::Str(lit),
                })))
            }
            // Field, call, method call, reference, multi-segment path: checked at runtime.
            _ => Ok(Self(expr)),
        }
    }

    /// Target: g_server::__gen::config::logging::LogFormat
    /// ```rust,ignore
    /// #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    /// pub enum LogFormat {
    ///     #[default]
    ///     Default,
    ///     Pretty,
    ///     Json,
    /// }
    /// ```
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let span = expr.span();
        let ty = quote!(::g_server::__gen::config::logging::LogFormat);

        // Literal (bare or quoted): already validated in `parse`, emit the variant directly.
        if let Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) = expr
        {
            if let Ok(v) = variant(&s.value(), s.span()) {
                return quote!(#ty::#v);
            }
        }

        // Anything else: resolved when the generated code runs.
        quote_spanned! {span =>
            match ::core::convert::AsRef::<str>::as_ref(&(#expr)).trim() {
                __s if __s.eq_ignore_ascii_case("default") => #ty::Default,
                __s if __s.eq_ignore_ascii_case("pretty") => #ty::Pretty,
                __s if __s.eq_ignore_ascii_case("json") => #ty::Json,
                __s => ::core::panic!(
                    "invalid log format `{}`, expected one of: Default, Pretty, Json",
                    __s
                ),
            }
        }
    }
}

impl Parse for LogFormat {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LogFormat {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
