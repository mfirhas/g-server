use ::quote::ToTokens;
use ::syn::Expr;
use syn::{
    ExprLit, ExprUnary, Lit, LitInt, UnOp,
    parse::{Parse, ParseStream},
    parse_quote, parse_quote_spanned,
    spanned::Spanned,
};

pub(super) const ERR_PARSE_BYTE_SIZE_EXPR: &str = "expected a byte size: a string like \"10KiB\", a literal like 10KiB (units: B, KiB, MiB, case-insensitive; default B), or a path, field access, or function/method call giving a u64 (bytes) or something convertible to a string like \"10KiB\"";

/// Represents byte size in bytes, kibibytes, and mebibytes.
///
/// Parses:
/// - Literal string: "1B", "2KiB", "40MiB", "500"(default to bytes).
/// - Literal unquoted: 1B, 2KiB, 40MiB, 500(default to bytes).
/// - Non-literal: path, field, function call, method call, reference; containing thing convertible to above string values.
pub(crate) struct ByteSizeExpr {
    expr: Expr,
    lit: Option<u64>,
}

impl ByteSizeExpr {
    /// The size in bytes, known at compile time.
    pub(crate) fn get_lit(&self) -> Option<u64> {
        self.lit
    }

    /// For literals: the size as a typed `u64` literal, e.g. `10240u64`.
    /// For paths, fields and calls: a block that converts the value with
    /// `ToString` and parses it as a size at runtime, giving a `u64`.
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.expr
    }

    pub(crate) fn to_expr(self) -> Expr {
        self.expr
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input
            .parse()
            .map_err(|e| syn::Error::new(e.span(), ERR_PARSE_BYTE_SIZE_EXPR))?;

        let (expr, lit) = Self::convert(&expr)?;

        let span = expr.span();
        let expr: Expr = parse_quote_spanned! {span => #expr };

        Ok(Self { expr, lit })
    }

    fn from_number_and_unit(n: u64, unit: &str) -> Result<u64, String> {
        let too_large = || format!("size is too large: {n}{unit}");

        match unit.to_ascii_lowercase().as_str() {
            "" | "b" => Ok(n),
            "kib" => n.checked_mul(1 << 10).ok_or_else(too_large),
            "mib" => n.checked_mul(1 << 20).ok_or_else(too_large),
            _ => Err(format!(
                "unknown/unsupported size unit `{unit}`, expected one of: B, KiB, MiB"
            )),
        }
    }

    /// "10B", "10KiB", "10MiB", "10" (no unit means bytes)
    fn parse_str(s: &str) -> Result<u64, String> {
        // surrounding spaces are trimmed, spaces inside are rejected
        let s = s.trim();

        if s.contains(char::is_whitespace) {
            return Err(format!("no spaces allowed inside a size: `{s}`"));
        }

        let split = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let (digits, unit) = s.split_at(split);

        if digits.is_empty() {
            return Err(format!("expected a number like \"10KiB\", got `{s}`"));
        }

        let n = digits
            .parse::<u64>()
            .map_err(|_| format!("number too large: {digits}"))?;

        Self::from_number_and_unit(n, unit)
    }

    /// 10B, 10KiB, 10MiB, 10 (the unit is the literal's suffix)
    fn parse_int(i: &LitInt) -> Result<u64, String> {
        let digits = i.base10_digits();

        let n = digits
            .parse::<u64>()
            .map_err(|_| format!("number too large: {digits}"))?;

        Self::from_number_and_unit(n, i.suffix())
    }

    /// Validates `expr` and returns the size in bytes.
    fn convert(expr: &Expr) -> syn::Result<(Expr, Option<u64>)> {
        match expr {
            // "10KiB", 10KiB, 10
            Expr::Lit(ExprLit { lit, .. }) => {
                let size = match lit {
                    Lit::Str(s) => Self::parse_str(&s.value()),
                    Lit::Int(i) => Self::parse_int(i),
                    Lit::Float(_) => Err(
                        "fractional sizes are not supported, use a smaller unit (1536B instead of 1.5KB)"
                            .to_owned(),
                    ),
                    _ => Err(ERR_PARSE_BYTE_SIZE_EXPR.to_owned()),
                }
                .map_err(|msg| syn::Error::new_spanned(lit, msg))?;

                // a typed literal (`10240u64`), so it never falls back to i32
                let wrapped: Expr = parse_quote!(#size);

                Ok((wrapped, Some(size)))
            }
            // -10KiB, -10, -1.5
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
                Err(syn::Error::new_spanned(expr, "sizes cannot be negative"))
            }
            // (x): look inside the parentheses
            Expr::Paren(p) => Self::convert(&p.expr),

            // NAME, config::NAME, var / obj.field / obj.get() / get() / &x
            // Anything convertible to a string: converted with `ToString`
            // and parsed as a size string at runtime ("10KiB", "512", or a
            // `u64` printed as digits, which is just that many bytes).
            Expr::Path(_)
            | Expr::Field(_)
            | Expr::MethodCall(_)
            | Expr::Call(_)
            | Expr::Reference(_) => {
                let wrapped: Expr = parse_quote! {
                    {
                        let __s: ::std::string::String =
                            ::std::string::ToString::to_string(&(#expr));
                        let __t = __s.trim();

                        if __t.contains(::core::primitive::char::is_whitespace) {
                            ::core::panic!(
                                "invalid byte size {:?}: no spaces allowed inside a size", __s
                            );
                        }

                        let (__digits, __unit) = __t.split_at(
                            __t.find(|__c: ::core::primitive::char| !__c.is_ascii_digit())
                                .unwrap_or(__t.len()),
                        );

                        if __digits.is_empty() {
                            ::core::panic!(
                                "invalid byte size {:?}: expected a number like \"10KiB\"", __s
                            );
                        }

                        let __n: u64 = match __digits.parse::<u64>() {
                            ::core::result::Result::Ok(__n) => __n,
                            ::core::result::Result::Err(_) => ::core::panic!(
                                "invalid byte size {:?}: number too large", __s
                            ),
                        };

                        let __scale: u64 = match __unit.to_ascii_lowercase().as_str() {
                            "" | "b" => 1,
                            "kib" => 1 << 10,
                            "mib" => 1 << 20,
                            _ => ::core::panic!(
                                "invalid byte size {:?}: unknown size unit `{}`, expected one of: B, KiB, MiB (case-insensitive)",
                                __s, __unit
                            ),
                        };

                        let __size: u64 = match __n.checked_mul(__scale) {
                            ::core::option::Option::Some(__v) => __v,
                            ::core::option::Option::None => ::core::panic!(
                                "invalid byte size {:?}: size is too large exceeding u64", __s
                            ),
                        };

                        __size
                    }
                };

                Ok((wrapped, None))
            }

            other => Err(syn::Error::new_spanned(other, ERR_PARSE_BYTE_SIZE_EXPR)),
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

impl Parse for ByteSizeExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for ByteSizeExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
