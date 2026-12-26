use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
};

/// Accepted formats:
/// Http
/// Grpc
///
/// From: literal, path, field, function call, method call, reference.
/// It also takes value from literal without double-quotes: http, Http, grpc, Grpc, etc.
/// Bare format names are turned into a string literal; any other expression
/// must evaluate to a string matching one of the transports.
#[derive(Debug)]
pub(crate) struct OTelTransport(Expr);

fn variant(transport: &str, span: Span) -> syn::Result<TokenStream> {
    match transport.trim().to_ascii_lowercase().as_str() {
        "http" => Ok(quote!(Http)),
        "grpc" => Ok(quote!(Grpc)),
        _ => Err(syn::Error::new(
            span,
            "invalid OTel transport, expected: http or grpc",
        )),
    }
}

impl OTelTransport {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "grpc"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                variant(&s.value(), s.span())?;
                Ok(Self(expr))
            }
            // grpc / Grpc: a lone identifier is a bare literal.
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

    /// Target: g_server::__gen::config::otel::OTelTransport
    /// ```rust,ignore
    /// #[derive(Debug, Clone, Default)]
    /// pub enum OTelTransport {
    ///     Http,
    ///     #[default]
    ///     Grpc,
    /// }
    /// ```
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let ty = quote!(::g_server::__gen::config::otel::OTelTransport);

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
        quote! {
            match ::core::convert::AsRef::<str>::as_ref(&(#expr)).trim() {
                __s if __s.eq_ignore_ascii_case("http") => #ty::Http,
                __s if __s.eq_ignore_ascii_case("grpc") => #ty::Grpc,
                __s => ::core::panic!(
                    "invalid OTel transport `{}`, expected one of: Http, Grpc",
                    __s
                ),
            }
        }
    }
}

impl Parse for OTelTransport {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTelTransport {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
