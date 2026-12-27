use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, ExprUnary, Lit, LitFloat, UnOp,
    parse::{Parse, ParseStream},
};

/// Parses list of f64
pub(crate) enum ListF64Expr {
    /// Literal form: `[a, b, c]` or `&[a, b, c]`
    /// Expr can be literal f64, or from path, field, function call, method call, or reference
    Items(Vec<Expr>),
    /// path, field, function call, method call, or a reference to iterable of f64 list.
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

/// Validates one element. Integer literals become `f64` literals.
fn item(expr: &Expr) -> syn::Result<Expr> {
    let mut expr = peel(expr).clone();

    match &mut expr {
        Expr::Lit(ExprLit {
            lit: Lit::Float(_), ..
        }) => {}
        Expr::Lit(ExprLit { lit, .. }) if matches!(lit, Lit::Int(_)) => {
            if let Lit::Int(n) = lit {
                let value: f64 = n.base10_parse()?;
                *lit = Lit::Float(LitFloat::new(&format!("{value:?}_f64"), n.span()));
            }
        }
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr: inner,
            ..
        }) => **inner = item(inner)?,
        e if is_value(e) => {}
        _ => {
            return Err(syn::Error::new_spanned(
                &expr,
                "expected a number, path, field, function call, method call, or reference",
            ));
        }
    }

    Ok(expr)
}

/// A float literal, optionally negated.
fn is_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Lit(_) => true,
        Expr::Unary(u) => is_literal(&u.expr),
        _ => false,
    }
}

impl ListF64Expr {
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
                        // Accepts f64 and &f64.
                        quote!(*::core::borrow::Borrow::<f64>::borrow(&(#item)))
                    }
                });
                quote!(::std::vec::Vec::<f64>::from([#(#items),*]))
            }
            // Accepts any `IntoIterator` of f64 or &f64.
            Self::Expr(expr) => quote! {
                ::core::iter::IntoIterator::into_iter(#expr)
                    .map(|__v| *::core::borrow::Borrow::<f64>::borrow(&__v))
                    .collect::<::std::vec::Vec<f64>>()
            },
        }
    }
}

impl Parse for ListF64Expr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for ListF64Expr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
