use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Represents `metric_type`.
///
/// Parses
///
/// It parses into key `metric_type`:
/// ```rust,ignore
/// #[derive(Debug, Clone, Copy)]
/// pub enum MetricType {
///     Gauge,
///     Counter,
///     Histogram,
/// }
/// ```
///
/// Accepts:
/// - literal string
/// - literal unquoted
/// - path, field, function call, method call, reference
///
/// All values(literals or inside non-literals) are snake_case and case-insensitive.
pub(crate) struct MetricType(Expr);

/// Maps a case-insensitive metric type name to its variant identifier.
fn variant(name: &str, span: Span) -> syn::Result<TokenStream> {
    match name.trim().to_ascii_lowercase().as_str() {
        "gauge" => Ok(quote!(Gauge)),
        "counter" => Ok(quote!(Counter)),
        "histogram" => Ok(quote!(Histogram)),
        _ => Err(syn::Error::new(
            span,
            "invalid metric type, expected: gauge, counter, or histogram",
        )),
    }
}

/// Rejects every expression kind that is not in the accepted list.
fn check(expr: &Expr) -> syn::Result<()> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) => variant(&s.value(), s.span()).map(drop),
        Expr::Path(_) | Expr::Field(_) | Expr::Call(_) | Expr::MethodCall(_) => Ok(()),
        Expr::Reference(r) => check(&r.expr),
        _ => Err(syn::Error::new_spanned(
            expr,
            "invalid metric type, expected: gauge, counter, histogram, \
             a string literal, path, field, function call, method call, or reference",
        )),
    }
}

impl MetricType {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut expr: Expr = input.parse()?;

        check(&expr)?;

        // gauge / counter / histogram (any case): rewrite to a string literal.
        // Every other path stays a path.
        if let Expr::Path(ExprPath {
            qself: None, path, ..
        }) = &expr
        {
            if let Some(id) = path.get_ident() {
                let (name, span) = (id.to_string(), Ident::span(id));
                if variant(&name, span).is_ok() {
                    expr = Expr::Lit(ExprLit {
                        attrs: vec![],
                        lit: Lit::Str(LitStr::new(&name, span)),
                    });
                }
            }
        }

        Ok(Self(expr))
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let ty = quote!(::g_server::__gen::config::metrics::MetricType);

        // Literal (bare or quoted): already validated in `parse`, emit the variant directly.
        if let Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) = expr
        {
            if let Ok(v) = variant(&s.value(), s.span()) {
                return quote_spanned!(s.span() => #ty::#v);
            }
        }

        let span = expr.span();
        // Anything else: resolved when the generated code runs.
        quote_spanned! {span =>
            match ::core::convert::AsRef::<str>::as_ref(&(#expr)).trim() {
                __s if __s.eq_ignore_ascii_case("gauge") => #ty::Gauge,
                __s if __s.eq_ignore_ascii_case("counter") => #ty::Counter,
                __s if __s.eq_ignore_ascii_case("histogram") => #ty::Histogram,
                __s => ::core::panic!(
                    "invalid metric type `{}`, expected one of: gauge, counter, histogram",
                    __s
                ),
            }
        }
    }
}

impl Parse for MetricType {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for MetricType {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
