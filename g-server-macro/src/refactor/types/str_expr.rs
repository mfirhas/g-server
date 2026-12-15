use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_STR_EXPR: &str = "expected a string literal, path, field access, or method call returning value convertible to String";

/// Supports literal and non-literal strings(constants, statics, fields, or method calls)
pub(crate) struct StrExpr(Expr);

impl StrExpr {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.0
    }

    pub(crate) fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        Self::validate(&expr)?;

        let span = expr.span();
        let wrapped: Expr = parse_quote_spanned! {span =>
            ::std::string::ToString::to_string(&(#expr))
        };

        Ok(Self(wrapped))
    }

    fn validate(expr: &Expr) -> syn::Result<()> {
        match expr {
            // "hello"
            Expr::Lit(ExprLit {
                lit: Lit::Str(_), ..
            }) => Ok(()),
            // NAME, config::NAME, var
            Expr::Path(_) => Ok(()),
            // obj.field_str, self.a.b
            Expr::Field(_) => Ok(()),
            // obj.return_str(), a.b().c()
            Expr::MethodCall(_) => Ok(()),
            // &x, &obj.field — check what's inside the reference
            Expr::Reference(r) => Self::validate(&r.expr),
            // (x) — check what's inside the parens
            Expr::Paren(p) => Self::validate(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_STR_EXPR)),
        }
    }
}

impl Parse for StrExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        StrExpr::parse(input)
    }
}

impl ToTokens for StrExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.0.to_tokens(tokens);
    }
}
