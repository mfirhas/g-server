use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, ExprUnary, Lit, LitStr, UnOp,
    parse::{Parse, ParseStream},
};

/// Parses list of strings.
pub(crate) enum ListStringExpr {
    /// Literal form: `["a", "b", "c"]` or `&["a", "b", "c"]`
    /// Expr can be a string literal, path, field, function call, method call, or reference.
    Items(Vec<Expr>),
    /// Path, field, function call, method call, or a reference to an iterable of strings.
    Expr(Expr),
}

/// Removes any leading `&`.
fn peel(mut expr: &Expr) -> &Expr {
    while let Expr::Reference(r) = expr {
        expr = &r.expr;
    }
    expr
}

/// Path, field, function call or method call.
fn is_value(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Path(_) | Expr::Field(_) | Expr::Call(_) | Expr::MethodCall(_)
    )
}

/// Validates one element.
fn item(expr: &Expr) -> syn::Result<Expr> {
    let expr = peel(expr).clone();

    match &expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(_), ..
        }) => {}
        e if is_value(e) => {}
        _ => {
            return Err(syn::Error::new_spanned(
                &expr,
                "expected a string literal, path, field, function call, method call, or reference",
            ));
        }
    }

    Ok(expr)
}

/// A string literal.
fn is_literal(expr: &Expr) -> bool {
    matches!(
        peel(expr),
        Expr::Lit(ExprLit {
            lit: Lit::Str(_),
            ..
        })
    )
}

impl ListStringExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match peel(&expr) {
            Expr::Array(array) => array
                .elems
                .iter()
                .map(item)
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
            Self::Items(items) => {
                let items = items.iter().map(|item| {
                    if is_literal(item) {
                        quote!(#item)
                    } else {
                        // Accepts String, &String, str, and &str.
                        quote!(
                            ::std::string::String::from(
                                ::core::borrow::Borrow::<str>::borrow(&(#item))
                            )
                        )
                    }
                });

                quote!(::std::vec::Vec::<::std::string::String>::from([
                    #(#items),*
                ]))
            }
            // Accepts any IntoIterator of String or &String.
            Self::Expr(expr) => quote! {
                ::core::iter::IntoIterator::into_iter(#expr)
                    .map(|__v| {
                        ::std::string::String::from(
                            ::core::borrow::Borrow::<str>::borrow(&__v)
                        )
                    })
                    .collect::<::std::vec::Vec<::std::string::String>>()
            },
        }
    }
}

impl Parse for ListStringExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for ListStringExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
