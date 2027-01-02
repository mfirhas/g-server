use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

use super::list_f64_expr::{is_value, peel};

/// Represents list of strings.
///
/// Parses:
/// - Literal array of literal strings: `["a", "b", "c"]`.
/// - Non-literal: path, field, function call, method call, reference; all containing iterable of strings.
pub(crate) enum ListStringExpr {
    /// Literal form: `["a", "b", "c"]` or `&["a", "b", "c"]`.
    Items(Vec<LitStr>),
    /// Path, field, function call, method call, or a reference to an iterable of strings.
    Expr(Expr),
}

/// Parses one array element, a string literal.
fn element(expr: &Expr) -> syn::Result<LitStr> {
    match peel(expr) {
        Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        }) => Ok(lit.clone()),
        other => Err(syn::Error::new_spanned(other, "expected a string literal")),
    }
}

impl ListStringExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match peel(&expr) {
            Expr::Array(array) => array
                .elems
                .iter()
                .map(element)
                .collect::<syn::Result<_>>()
                .map(Self::Items),
            e if is_value(e) => Ok(Self::Expr(expr)),
            _ => Err(syn::Error::new_spanned(
                &expr,
                "expected an array, path, field, function call, method call, or reference",
            )),
        }
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        match self {
            Self::Items(items) => quote! {
                ::std::vec::Vec::<::std::string::String>::from([
                    #(::std::string::String::from(#items)),*
                ])
            },
            Self::Expr(expr) => {
                let mut inner = expr;
                while let Expr::Paren(p) = inner {
                    inner = &p.expr;
                }

                // Variables and fields are cloned so the caller keeps them.
                let source = match inner {
                    Expr::Path(_) | Expr::Field(_) => {
                        quote_spanned!(expr.span()=> ::core::clone::Clone::clone(&(#expr)))
                    }
                    _ => quote!(#expr),
                };
                // `AsRef<str>` accepts `String`, `&str` and references to them.
                quote_spanned! {expr.span()=>
                    ::core::iter::IntoIterator::into_iter(#source)
                        .map(|__v| ::std::string::String::from(
                            ::core::convert::AsRef::<str>::as_ref(&__v),
                        ))
                        .collect::<::std::vec::Vec<::std::string::String>>()
                }
            }
        }
    }
}

impl Parse for ListStringExpr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for ListStringExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
