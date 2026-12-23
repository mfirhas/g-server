use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_BOOL_EXPR: &str = "expected true, false, path, field access, \
     function call, method call, or reference returning bool";

#[derive(Debug, Clone)]
pub(crate) struct BoolExpr {
    expr: Expr,
    lit: Option<bool>,
}

impl BoolExpr {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.expr
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.expr
    }

    /// `Some(true)`/`Some(false)` if the input was a literal bool,
    /// otherwise `None`.
    pub(crate) fn as_lit(&self) -> Option<bool> {
        self.lit
    }

    fn validate(expr: &Expr) -> syn::Result<()> {
        match expr {
            // true, false
            Expr::Lit(ExprLit {
                lit: Lit::Bool(_), ..
            }) => Ok(()),
            // FLAG, config::FLAG, var
            Expr::Path(_) => Ok(()),
            // obj.enabled, self.a.b
            Expr::Field(_) => Ok(()),
            // is_enabled(), config::is_enabled()
            Expr::Call(_) => Ok(()),
            // obj.is_enabled(), a.b().c()
            Expr::MethodCall(_) => Ok(()),
            // &x: check what's behind the reference
            Expr::Reference(r) => Self::validate(&r.expr),
            // (x): check what's inside the parens
            Expr::Paren(p) => Self::validate(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_BOOL_EXPR)),
        }
    }

    /// Removes `&`, including inside parens, because `identity::<bool>` rejects `&bool`.
    fn strip_refs(expr: Expr) -> Expr {
        match expr {
            Expr::Reference(r) => Self::strip_refs(*r.expr),
            Expr::Paren(mut p) => {
                p.expr = Box::new(Self::strip_refs(*p.expr));
                Expr::Paren(p)
            }
            other => other,
        }
    }

    /// Extract the literal bool if the expression is a bare `true`/`false`.
    /// Does *not* look through parens — `(true)` stays a non-literal.
    fn extract_lit(expr: &Expr) -> Option<bool> {
        match expr {
            Expr::Lit(ExprLit {
                lit: Lit::Bool(b), ..
            }) => Some(b.value),
            _ => None,
        }
    }
}

impl Parse for BoolExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;
        Self::validate(&expr)?;
        let expr = Self::strip_refs(expr);

        // Literal bools are already guaranteed to be `bool`; no wrapping needed.
        let lit = Self::extract_lit(&expr);

        let span = expr.span();
        let wrapped: Expr = parse_quote_spanned! {span =>
            ::core::convert::identity::<bool>(#expr)
        };

        Ok(Self { expr: wrapped, lit })
    }
}

impl ToTokens for BoolExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.expr.to_tokens(tokens);
    }
}
