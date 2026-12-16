use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_UINT_EXPR: &str = "expected a uint literal, path, field access, or method call returning value convertible to uint64";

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

    /// `Some(42)` if the input was a bare integer literal, otherwise `None`.
    pub(crate) fn as_lit(&self) -> Option<u64> {
        self.lit
    }

    pub(crate) fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        Self::validate(&expr)?;

        let lit = Self::extract_lit(&expr)?;
        let span = expr.span();
        let mut inner = &expr;
        while let Expr::Paren(p) = inner {
            inner = &p.expr;
        }
        let wrapped: Expr = match inner {
            Expr::Lit(ExprLit {
                lit: Lit::Int(i), ..
            }) => {
                let v = i.base10_parse::<u64>()?;
                parse_quote_spanned! {span => #v }
            }
            _ => parse_quote_spanned! {span =>
                ::core::convert::Into::<u64>::into(#expr)
            },
        };

        Ok(Self { expr: wrapped, lit })
    }

    /// Extract the integer literal if the expression is a bare `42`.
    /// Does *not* look through parens — `(42)` stays non-literal.
    fn extract_lit(expr: &Expr) -> syn::Result<Option<u64>> {
        let mut inner = expr;
        while let Expr::Paren(p) = inner {
            inner = &p.expr;
        }
        match inner {
            Expr::Lit(ExprLit {
                lit: Lit::Int(i), ..
            }) => i.base10_parse::<u64>().map(Some),
            _ => Ok(None),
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
            // (x) — check what's inside the parens
            Expr::Paren(p) => Self::validate(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_UINT_EXPR)),
        }
    }
}

impl Parse for UIntExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        UIntExpr::parse(input)
    }
}

impl ToTokens for UIntExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.expr.to_tokens(tokens);
    }
}
