use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Accepted time offsets:
/// UTC
/// Local
///
/// From: literal, path, field, function call, method call, reference.
/// It also take value from literal without double-quotes: utc, UTC, local, Local, etc.
/// Bare time offset names are turned into a string literal; any other expression
/// must evaluate to a string matching one of the time offsets.
pub(crate) struct LogTimeOffset(Expr);

fn variant(offset: &str, span: Span) -> syn::Result<TokenStream> {
    match offset.trim().to_ascii_lowercase().as_str() {
        "utc" => Ok(quote!(UTC)),
        "local" => Ok(quote!(Local)),
        _ => Err(syn::Error::new(
            span,
            "invalid log time offset, expected: utc or local",
        )),
    }
}

impl LogTimeOffset {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "utc"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                variant(&s.value(), s.span())?;
                Ok(Self(expr))
            }
            // utc / UTC: a lone identifier is a bare literal.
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

    /// Target: g_server::__gen::config::logging::LogTimeOffset
    /// ```rust,ignore
    /// #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    /// pub enum LogTimeOffset {
    ///     #[default]
    ///     UTC,
    ///     Local,
    /// }
    /// ```
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let span = expr.span();
        let ty = quote!(::g_server::__gen::config::logging::LogTimeOffset);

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
                __s if __s.eq_ignore_ascii_case("utc") => #ty::UTC,
                __s if __s.eq_ignore_ascii_case("local") => #ty::Local,
                __s => ::core::panic!(
                    "invalid log time offset `{}`, expected one of: UTC, Local",
                    __s
                ),
            }
        }
    }
}

impl Parse for LogTimeOffset {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LogTimeOffset {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
