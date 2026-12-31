use ::quote::{ToTokens, quote_spanned};
use ::syn::Expr;
use std::time::Duration;
use syn::{
    ExprLit, ExprUnary, Lit, LitInt, UnOp,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

pub(super) const ERR_PARSE_DURATION_EXPR: &str = "expected a duration: a string like \"1500ms\", a literal like 1500ms (units: us, ms, s, m, h; default ms), or a path, field access or function/method call returning a string, or a reference to a string";

/// Represents expressions for durations.
///
/// Parses values:
/// - Literal string: "1ms", "1" (default ms), "2s", "234us", "40m", "4h".
/// - Literal integer: 1ms, 1 (default ms), 2s, 234us, 40m, 4h.
/// - Non-literal: path, field, function call, method call, and reference,
///   containing string values like the examples above.
///
/// Non-literals values are converted to Duration at runtime.
#[derive(Debug, Clone)]
pub(crate) struct DurationExpr {
    /// The original expression supplied by the user.
    expr: Expr,
    /// The duration, if it is known at compile time (literals only).
    lit: Option<Duration>,
}

impl DurationExpr {
    /// The duration, if it is known at compile time (literals only).
    pub(crate) fn duration(&self) -> Option<Duration> {
        self.lit
    }

    /// Returns the original user expression.
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.expr
    }

    /// Returns the original user expression.
    pub(crate) fn to_expr(self) -> Expr {
        self.expr
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input
            .parse()
            .map_err(|e| syn::Error::new(e.span(), ERR_PARSE_DURATION_EXPR))?;

        let lit = Self::convert(&expr)?;

        Ok(Self { expr, lit })
    }

    fn from_number_and_unit(n: u64, unit: &str) -> Result<Duration, String> {
        let too_large = || format!("duration is too large: {n}{unit}");

        match unit {
            "" | "ms" => Ok(Duration::from_millis(n)),
            "us" => Ok(Duration::from_micros(n)),
            "s" => Ok(Duration::from_secs(n)),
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

    /// "1500ms", "2s", "100" (no unit means ms).
    fn parse_str(s: &str) -> Result<Duration, String> {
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

    /// 1500ms, 2s, 100 (the unit is the literal's suffix).
    fn parse_int(i: &LitInt) -> Result<Duration, String> {
        let digits = i.base10_digits();

        let n = digits
            .parse::<u64>()
            .map_err(|_| format!("number too large: {digits}"))?;

        Self::from_number_and_unit(n, i.suffix())
    }

    /// Validates the expression and returns its compile-time duration, if any.
    fn convert(expr: &Expr) -> syn::Result<Option<Duration>> {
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

                Ok(Some(duration))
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

            // NAME, config::NAME
            // obj.field
            // obj.get(), a.b().c(), get()
            // &value, &obj.field, &get()
            //
            // These expressions must evaluate to something implementing
            // AsRef<str>. The actual conversion happens in ToTokens.
            Expr::Path(_)
            | Expr::Field(_)
            | Expr::MethodCall(_)
            | Expr::Call(_)
            | Expr::Reference(_) => Ok(None),

            // Parentheses are redundant.
            Expr::Paren(p) => Self::convert(&p.expr),

            other => Err(syn::Error::new_spanned(other, ERR_PARSE_DURATION_EXPR)),
        }
    }

    /// Generates the Duration expression.
    ///
    /// Literals are converted at compile time.
    /// Non-literals are parsed from strings at runtime.
    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let span = self.expr.span();

        // Literal: generate Duration::new(secs, nanos).
        if let Some(duration) = self.lit {
            let secs = duration.as_secs();
            let nanos = duration.subsec_nanos();

            return quote_spanned! {span=>
                ::core::time::Duration::new(#secs, #nanos)
            };
        }

        // Non-literal: evaluate the user's expression once and parse its string.
        let expr = &self.expr;

        quote_spanned! {span=>
            {
                let __g_server_duration_value = #expr;
                let __g_server_duration_value =
                    ::core::convert::AsRef::<str>::as_ref(
                        &__g_server_duration_value
                    ).trim();

                if __g_server_duration_value.contains(|c: char| c.is_whitespace()) {
                    panic!("no spaces allowed inside a duration");
                }

                if __g_server_duration_value.starts_with('-') {
                    panic!("durations cannot be negative");
                }

                let __g_server_duration_split = __g_server_duration_value
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(__g_server_duration_value.len());

                let (__g_server_duration_digits, __g_server_duration_unit) =
                    __g_server_duration_value.split_at(
                        __g_server_duration_split
                    );

                if __g_server_duration_digits.is_empty() {
                    panic!("expected a duration number like \"1500ms\"");
                }

                let __g_server_duration_n =
                    match __g_server_duration_digits.parse::<u64>() {
                        Ok(n) => n,
                        Err(_) => panic!("duration number is too large"),
                    };

                match __g_server_duration_unit {
                    "" | "ms" => {
                        ::core::time::Duration::from_millis(
                            __g_server_duration_n
                        )
                    }

                    "us" => {
                        ::core::time::Duration::from_micros(
                            __g_server_duration_n
                        )
                    }

                    "s" => {
                        ::core::time::Duration::from_secs(
                            __g_server_duration_n
                        )
                    }

                    "m" => {
                        let __g_server_duration_secs =
                            match __g_server_duration_n.checked_mul(60) {
                                Some(n) => n,
                                None => panic!("duration is too large"),
                            };

                        ::core::time::Duration::from_secs(
                            __g_server_duration_secs
                        )
                    }

                    "h" => {
                        let __g_server_duration_secs =
                            match __g_server_duration_n.checked_mul(3600) {
                                Some(n) => n,
                                None => panic!("duration is too large"),
                            };

                        ::core::time::Duration::from_secs(
                            __g_server_duration_secs
                        )
                    }

                    other if other.starts_with('.') => {
                        panic!(
                            "fractional durations are not supported, use a smaller unit"
                        );
                    }

                    other => {
                        panic!(
                            "unknown duration unit `{}`, expected one of: us, ms, s, m, h",
                            other
                        );
                    }
                }
            }
        }
    }
}

impl Parse for DurationExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for DurationExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
