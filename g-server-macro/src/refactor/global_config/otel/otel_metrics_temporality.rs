use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    parse_quote,
};

/// It parses into key `temporality`:
/// ```rust,ignore
/// #[derive(Debug, Clone, Copy, Default)]
/// pub enum Temporality {
///     #[default]
///     Cumulative,
///     Delta,
/// }
/// ```
///
/// Accepts:
/// - literal string
/// - literal unquoted
/// - path, field, function call, method call, reference
///
/// All values(literals or inside non-literals) are snake_case and case-insensitive.
pub(crate) struct Temporality(Expr);

/// Maps a case-insensitive temporality name to its variant identifier.
fn variant(name: &str, span: Span) -> syn::Result<TokenStream> {
    match name.trim().to_ascii_lowercase().as_str() {
        "cumulative" => Ok(quote!(Cumulative)),
        "delta" => Ok(quote!(Delta)),
        _ => Err(syn::Error::new(
            span,
            "invalid temporality, expected: cumulative or delta",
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
            "invalid temporality, expected: cumulative, delta, \
             a string literal, path, field, function call, method call, or reference",
        )),
    }
}

impl Temporality {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut expr: Expr = input.parse()?;

        check(&expr)?;

        // cumulative / delta (any case): rewrite to a string literal.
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

    fn to_tokens(&self) -> TokenStream {
        let expr = &self.0;
        let ty = quote!(::g_server::__gen::config::metrics::Temporality);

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
                __s if __s.eq_ignore_ascii_case("cumulative") => #ty::Cumulative,
                __s if __s.eq_ignore_ascii_case("delta") => #ty::Delta,
                __s => ::core::panic!(
                    "invalid temporality `{}`, expected one of: cumulative, delta",
                    __s
                ),
            }
        }
    }
}

impl Default for Temporality {
    fn default() -> Self {
        Self(parse_quote!("cumulative"))
    }
}

impl Parse for Temporality {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Temporality {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
