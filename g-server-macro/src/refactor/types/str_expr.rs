use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_STR_EXPR: &str = "expected a string literal, path, field access, function or method call returning value convertible to String(Display)";

/// Supports literal and non-literal strings(constants, statics, fields, function or method calls)
pub(crate) struct StrExpr {
    expr: Expr,
    lit: Option<String>,
}

impl StrExpr {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.expr
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.expr
    }

    /// `Some("...")` if the input was a bare string literal, otherwise `None`.
    pub(crate) fn as_lit(&self) -> Option<&str> {
        self.lit.as_deref()
    }

    pub(crate) fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        Self::validate(&expr)?;

        let lit = Self::extract_lit(&expr);
        let span = expr.span();
        let wrapped: Expr = parse_quote_spanned! {span =>
            ::std::string::ToString::to_string(&(#expr))
        };

        Ok(Self { expr: wrapped, lit })
    }

    /// Extract the string literal if the expression is a bare `"..."`.
    /// Does *not* look through `&` or parens — `("x")` and `&"x"` stay non-literal.
    fn extract_lit(expr: &Expr) -> Option<String> {
        let mut inner = expr;
        while let Expr::Paren(p) = inner {
            inner = &p.expr;
        }
        match inner {
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => Some(s.value()),
            _ => None,
        }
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
            // func(), module::func(), Type::assoc()
            Expr::Call(c) => match &*c.func {
                Expr::Path(_) => Ok(()),
                other => Err(syn::Error::new_spanned(other, ERR_PARSE_STR_EXPR)),
            },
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
        self.expr.to_tokens(tokens);
    }
}
