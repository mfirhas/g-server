use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_UINT_EXPR: &str = "expected a uint literal, path, field access, function/method call, or reference giving a value convertible to u64";

/// Represents Unsigned integers up to 64 bit.
///
/// Parses:
/// - Literal unsigned numbers.
/// - Non-literal: path, field, function call, method call, reference; all containing unsigned numbers.
pub(crate) struct UIntExpr {
    expr: Expr,
    lit: Option<u64>,
}

impl UIntExpr {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.expr
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.expr
    }

    pub(crate) fn get_lit(&self) -> Option<u64> {
        self.lit
    }

    pub(crate) fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        Self::validate(&expr)?;

        let lit = Self::extract_lit(&expr);
        let span = expr.span();
        let mut inner = &expr;
        while let Expr::Paren(p) = inner {
            inner = &p.expr;
        }
        let wrapped: Expr = match (lit, inner) {
            (Some(v), _) => parse_quote_spanned! {span => #v },
            // `clone` turns `&T` into `T`, which is then converted
            (None, Expr::Reference(_)) => parse_quote_spanned! {span =>
                ::core::convert::Into::<u64>::into(::core::clone::Clone::clone(#inner))
            },
            (None, _) => parse_quote_spanned! {span =>
                ::core::convert::Into::<u64>::into(#inner)
            },
        };

        Ok(Self { expr: wrapped, lit })
    }

    /// Extract the integer literal if the expression is `42`,
    /// looking through parens, so `(42)` is a literal too.
    fn extract_lit(expr: &Expr) -> Option<u64> {
        let mut inner = expr;
        while let Expr::Paren(p) = inner {
            inner = &p.expr;
        }
        match inner {
            Expr::Lit(ExprLit {
                lit: Lit::Int(i), ..
            }) => i.base10_parse::<u64>().ok(),
            _ => None,
        }
    }

    fn validate(expr: &Expr) -> syn::Result<()> {
        match expr {
            // 42
            Expr::Lit(ExprLit {
                lit: Lit::Int(i), ..
            }) => i.base10_parse::<u64>().map(|_| ()),
            // NUMBER, config::NUMBER, var
            Expr::Path(_) => Ok(()),
            // obj.field_uint64, self.a.b
            Expr::Field(_) => Ok(()),
            // obj.return_uint64(), a.b().c()
            Expr::MethodCall(_) => Ok(()),
            // get_uint64(), config::get(), u64::from(x)
            Expr::Call(_) => Ok(()),
            // &var, &obj.field, &get()
            Expr::Reference(_) => Ok(()),
            // (x) — check what's inside the parens
            Expr::Paren(p) => Self::validate(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_UINT_EXPR)),
        }
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let span = self.expr.span();
        let expr = &self.expr;

        ::quote::quote_spanned! {span =>
            #expr
        }
    }
}

impl Parse for UIntExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for UIntExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
