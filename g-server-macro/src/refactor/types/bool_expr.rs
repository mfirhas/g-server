use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_BOOL_EXPR: &str =
    "expected true, false, path, field access, or method call returning bool";

pub(crate) struct BoolExpr(Expr);

impl BoolExpr {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.0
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
            // obj.is_enabled(), a.b().c()
            Expr::MethodCall(_) => Ok(()),
            // (x): check what's inside the parens
            Expr::Paren(p) => Self::validate(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_BOOL_EXPR)),
        }
    }
}

impl Parse for BoolExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;
        Self::validate(&expr)?;

        let span = expr.span();
        let wrapped: Expr = parse_quote_spanned! {span =>
            ::core::convert::identity::<bool>(#expr)
        };

        Ok(Self(wrapped))
    }
}

impl ToTokens for BoolExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.0.to_tokens(tokens);
    }
}
