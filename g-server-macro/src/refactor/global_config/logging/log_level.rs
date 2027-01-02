use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Accepted levels:
/// Error
/// Warn
/// Info
/// Debug
/// Trace
///
/// From: literal, path, field, function call, method call, reference.
/// It also take value from literal without double-quotes: info, Info, error, Error, etc.
/// Bare level names are turned into a string literal; any other expression
/// must evaluate to a string matching one of the levels.
pub(crate) struct LogLevel(Expr);

fn variant(level: &str, span: Span) -> syn::Result<TokenStream> {
    match level.trim().to_ascii_lowercase().as_str() {
        "error" => Ok(quote!(Error)),
        "warn" => Ok(quote!(Warn)),
        "info" => Ok(quote!(Info)),
        "debug" => Ok(quote!(Debug)),
        "trace" => Ok(quote!(Trace)),
        _ => Err(syn::Error::new(
            span,
            "invalid log level, expected: error, warn, info, debug, or trace",
        )),
    }
}

impl LogLevel {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "info"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                variant(&s.value(), s.span())?;
                Ok(Self(expr))
            }
            // info / Info: a lone identifier is a bare literal(single segment path).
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

    /// Target: g_server::__gen::config::logging::LogLevel
    /// ```rust,ignore
    /// #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    /// pub enum LogLevel {
    ///     Error,
    ///     Warn,
    ///     #[default]
    ///     Info,
    ///     Debug,
    ///     Trace,
    /// }
    ///
    /// ```
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let span = expr.span();
        let ty = quote!(::g_server::__gen::config::logging::LogLevel);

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
                __s if __s.eq_ignore_ascii_case("error") => #ty::Error,
                __s if __s.eq_ignore_ascii_case("warn") => #ty::Warn,
                __s if __s.eq_ignore_ascii_case("info") => #ty::Info,
                __s if __s.eq_ignore_ascii_case("debug") => #ty::Debug,
                __s if __s.eq_ignore_ascii_case("trace") => #ty::Trace,
                __s => ::core::panic!(
                    "invalid log level `{}`, expected one of: Error, Warn, Info, Debug, Trace",
                    __s
                ),
            }
        }
    }
}

impl Parse for LogLevel {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LogLevel {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
