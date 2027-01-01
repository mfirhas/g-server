use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, Lit,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_STR_EXPR: &str = "expected a string literal, path, field access, function or method call returning value convertible to String(Display)";

/// Represents string expression.
///
/// Parses:
/// - Literal string: `"the string"`.
/// - Non-literal: path, field, function call, method call, reference; containing thing convertible to string/Display.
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

    pub(crate) fn get_lit(&self) -> Option<&str> {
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
            Expr::Call(_) => Ok(()),
            // obj.return_str(), a.b().c()
            Expr::MethodCall(_) => Ok(()),
            // &x, &obj.field — check what's inside the reference
            Expr::Reference(r) => Self::validate(&r.expr),
            // (x) — check what's inside the parens
            Expr::Paren(p) => Self::validate(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_STR_EXPR)),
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

impl Parse for StrExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for StrExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
