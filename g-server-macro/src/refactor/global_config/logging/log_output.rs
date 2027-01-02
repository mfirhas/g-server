use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Accepted outputs:
/// StdOut
/// StdErr
/// File(path)
///
/// From: literal, path, field, function call, method call, reference.
/// It also take value from literal without double-quotes: stdout, StdOut, stderr, StdErr, etc.
/// Bare `stdout` / `stderr` are turned into a string literal. Any other identifier is
/// an expression (e.g. a const or static) evaluated to a string at runtime.
/// Any other string (literal or evaluated) is a file path, e.g. "logs/app.log".
pub(crate) struct LogOutput(Expr);

/// `stdout` / `stderr` (any case, `_` ignored so `std_out` works too).
fn variant(output: &str) -> Option<TokenStream> {
    match output.trim().to_ascii_lowercase().as_str() {
        "stdout" => Some(quote!(StdOut)),
        "stderr" => Some(quote!(StdErr)),
        _ => None,
    }
}

impl LogOutput {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "stdout" or "logs/app.log"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                if s.value().trim().is_empty() {
                    return Err(syn::Error::new(s.span(), "log file path cannot be empty"));
                }
                Ok(Self(expr))
            }
            // stdout / StdErr: a bare literal. Any other lone identifier is left as an expression.
            Expr::Path(ExprPath {
                qself: None, path, ..
            }) if path.get_ident().is_some() => {
                let id: &Ident = path.get_ident().unwrap();
                if variant(&id.to_string()).is_none() {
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

    /// Target: g_server::__gen::config::logging::LogOutput
    /// ```rust,ignore
    /// #[derive(Debug, Clone, Default)]
    /// pub enum LogOutput {
    ///     #[default]
    ///     StdOut,
    ///     StdErr,
    ///     File(std::path::PathBuf),
    /// }
    /// ```
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let span = expr.span();
        let ty = quote!(::g_server::__gen::config::logging::LogOutput);

        // Literal (bare or quoted): resolved now.
        if let Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) = expr
        {
            return match variant(&s.value()) {
                Some(v) => quote!(#ty::#v),
                None => quote!(#ty::File(::std::path::PathBuf::from(#s))),
            };
        }

        // Anything else: resolved when the generated code runs.
        quote_spanned! {span =>
            match ::core::convert::AsRef::<str>::as_ref(&(#expr)) {
                __s if __s.trim().eq_ignore_ascii_case("stdout") => #ty::StdOut,
                __s if __s.trim().eq_ignore_ascii_case("stderr") => #ty::StdErr,
                __s => #ty::File(::std::path::PathBuf::from(__s)),
            }
        }
    }
}

impl Parse for LogOutput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LogOutput {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
