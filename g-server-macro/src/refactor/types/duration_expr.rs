use ::quote::ToTokens;
use ::syn::Expr;
use std::time::Duration;
use syn::{
    ExprLit, ExprUnary, Lit, LitInt, UnOp,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_DURATION_EXPR: &str = "expected a duration: a string like \"1500ms\", a literal like 1500ms (units: us, ms, s, m, h; default ms), or a path, field access or function/method call returning a Duration, or a reference to a Duration";

#[derive(Debug, Clone)]
pub(crate) struct DurationExpr {
    expr: Expr,
    lit: Option<Duration>,
}

impl DurationExpr {
    /// The duration, if it is known at compile time (literals only).
    pub(crate) fn duration(&self) -> Option<Duration> {
        self.lit
    }

    /// `Duration::new(secs, nanos)` for literals, or the user's expression
    /// checked to be a `Duration` for paths, fields and calls. References are
    /// cloned, so every form gives an owned `Duration`.
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.expr
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.expr
    }

    fn from_number_and_unit(n: u64, unit: &str) -> Result<Duration, String> {
        let too_large = || format!("duration is too large: {n}{unit}");

        match unit {
            "" | "ms" => Ok(Duration::from_millis(n)),
            "us" => Ok(Duration::from_micros(n)),
            "s" => Ok(Duration::from_secs(n)),
            // from_mins/from_hours panic on overflow, so check first
            "m" => n
                .checked_mul(60)
                .map(|_| Duration::from_mins(n))
                .ok_or_else(too_large),
            "h" => n
                .checked_mul(3600)
                .map(|_| Duration::from_hours(n))
                .ok_or_else(too_large),
            other => Err(format!(
                "unknown duration unit `{other}`, expected one of: us, ms, s, m, h"
            )),
        }
    }

    /// "1500ms", "2s", "100" (no unit means ms)
    fn parse_str(s: &str) -> Result<Duration, String> {
        // surrounding spaces are trimmed, spaces inside are rejected
        let s = s.trim();

        if s.contains(char::is_whitespace) {
            return Err(format!("no spaces allowed inside a duration: `{s}`"));
        }

        let split = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let (digits, unit) = s.split_at(split);

        if digits.is_empty() {
            return Err(format!("expected a number like \"1500ms\", got `{s}`"));
        }

        let n = digits
            .parse::<u64>()
            .map_err(|_| format!("number too large: {digits}"))?;

        Self::from_number_and_unit(n, unit)
    }

    /// 1500ms, 2s, 100 (the unit is the literal's suffix)
    fn parse_int(i: &LitInt) -> Result<Duration, String> {
        let digits = i.base10_digits();

        let n = digits
            .parse::<u64>()
            .map_err(|_| format!("number too large: {digits}"))?;

        Self::from_number_and_unit(n, i.suffix())
    }

    /// Validates `expr`, returning its compile-time duration (if it has one)
    /// and the expression to emit.
    fn convert(expr: &Expr) -> syn::Result<(Expr, Option<Duration>)> {
        let span = expr.span();

        match expr {
            // "1500ms", 1500ms, 1500
            Expr::Lit(ExprLit { lit, .. }) => {
                let duration = match lit {
                    Lit::Str(s) => Self::parse_str(&s.value()),
                    Lit::Int(i) => Self::parse_int(i),
                    Lit::Float(_) => Err(
                        "fractional durations are not supported, use a smaller unit (1500ms instead of 1.5s)"
                            .to_owned(),
                    ),
                    _ => Err(ERR_PARSE_DURATION_EXPR.to_owned()),
                }
                .map_err(|msg| syn::Error::new_spanned(lit, msg))?;

                let secs = duration.as_secs();
                let nanos = duration.subsec_nanos();
                let wrapped: Expr = parse_quote_spanned! {span =>
                    ::core::time::Duration::new(#secs, #nanos)
                };

                Ok((wrapped, Some(duration)))
            }
            // -5s, -5, -1.5
            Expr::Unary(ExprUnary {
                op: UnOp::Neg(_),
                expr: inner,
                ..
            }) if matches!(
                **inner,
                Expr::Lit(ExprLit {
                    lit: Lit::Int(_) | Lit::Float(_),
                    ..
                })
            ) =>
            {
                Err(syn::Error::new_spanned(
                    expr,
                    "durations cannot be negative",
                ))
            }
            // NAME, config::NAME, var / obj.field / obj.get(), a.b().c() / get()
            // The value must already be a Duration: the call below makes the
            // compiler check that, with the error pointing at the user's code.
            Expr::Path(_) | Expr::Field(_) | Expr::MethodCall(_) | Expr::Call(_) => {
                let wrapped: Expr = parse_quote_spanned! {span =>
                    ::core::convert::identity::<::core::time::Duration>(#expr)
                };

                Ok((wrapped, None))
            }
            // &x, &obj.field, &get()
            // `clone` takes a `&Duration`, so deref coercion also accepts
            // `&&Duration`, `&Box<Duration>` and the like.
            Expr::Reference(_) => {
                let wrapped: Expr = parse_quote_spanned! {span =>
                    <::core::time::Duration as ::core::clone::Clone>::clone(#expr)
                };

                Ok((wrapped, None))
            }
            // (x): the parentheses are redundant after conversion
            Expr::Paren(p) => Self::convert(&p.expr),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_DURATION_EXPR)),
        }
    }
}

impl Parse for DurationExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input
            .parse()
            .map_err(|e| syn::Error::new(e.span(), ERR_PARSE_DURATION_EXPR))?;

        let (expr, lit) = Self::convert(&expr)?;

        Ok(Self { expr, lit })
    }
}

impl ToTokens for DurationExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.expr.to_tokens(tokens);
    }
}
