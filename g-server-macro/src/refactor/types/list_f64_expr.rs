use proc_macro2::Span;
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, ExprUnary, Lit, LitFloat, UnOp,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Represents list of float 64.
///
/// Parses:
/// - Literal array: `[1.2, 2, 4.5]` or `&[..]`, all elements are number literals.
/// - Non-literal: path, field, function call, method call, reference; all containing
///   an iterable of values convertible to `f64`.
///
/// Negative values are allowed.
///
/// Parsed literal elements have `f64` suffix.
///
/// Non-literal values are converted into `f64` at runtime, through `Into<f64>`.
/// Both values and references are accepted.
pub(crate) enum ListF64Expr {
    /// Literal form: `[1.0, -2, 3]` or `&[1.0, -2, 3]`.
    Items(Vec<LitFloat>),
    /// Path, field, function call, method call, or a reference to an iterable.
    Expr(Expr),
}

/// Removes any leading `&` and parentheses.
pub(crate) fn peel(mut expr: &Expr) -> &Expr {
    loop {
        expr = match expr {
            Expr::Reference(r) => &r.expr,
            Expr::Paren(p) => &p.expr,
            _ => return expr,
        };
    }
}

/// Path, field, function call or method call.
pub(crate) fn is_value(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Path(_) | Expr::Field(_) | Expr::Call(_) | Expr::MethodCall(_)
    )
}

/// Parses one array element, a number literal with an optional `-`.
fn element(expr: &Expr) -> syn::Result<LitFloat> {
    let (value, span) = number(expr)?;

    // `LitFloat::new` panics on `inf`.
    if !value.is_finite() {
        return Err(syn::Error::new(span, "number out of range"));
    }

    Ok(LitFloat::new(&format!("{value:?}_f64"), span))
}

/// Value and span of a number literal with an optional `-`.
fn number(expr: &Expr) -> syn::Result<(f64, Span)> {
    match peel(expr) {
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => number(expr).map(|(value, span)| (-value, span)),
        Expr::Lit(ExprLit { lit, .. }) => {
            let value = match lit {
                Lit::Int(n) => n.base10_parse()?,
                Lit::Float(n) if n.suffix() == "f32" => f64::from(n.base10_parse::<f32>()?),
                Lit::Float(n) if matches!(n.suffix(), "" | "f64") => n.base10_parse()?,
                _ => return Err(syn::Error::new_spanned(lit, "expected a number literal")),
            };
            Ok((value, lit.span()))
        }
        _ => Err(syn::Error::new_spanned(expr, "expected a number literal")),
    }
}

impl ListF64Expr {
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
            Self::Items(items) => quote!(::std::vec::Vec::<f64>::from([#(#items),*])),
            Self::Expr(expr) => {
                // Variables and fields are cloned so the caller keeps them.
                let source = match expr {
                    Expr::Path(_) | Expr::Field(_) => {
                        quote_spanned!(expr.span()=> ::core::clone::Clone::clone(&(#expr)))
                    }
                    _ => quote!(#expr),
                };
                quote_spanned! {expr.span()=>
                    ::core::iter::IntoIterator::into_iter(#source)
                        .map(|__v| ::core::convert::Into::<f64>::into(__v.clone()))
                        .collect::<::std::vec::Vec<f64>>()
                }
            }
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
