use super::duration_expr::{DurationExpr, ERR_PARSE_DURATION_EXPR};
use quote::{ToTokens, quote};
use std::time::Duration;
use syn::Expr;

fn assert_tokens_eq(actual: impl ToTokens, expected: impl ToTokens, message: &str) {
    let actual = actual.to_token_stream().to_string();
    let expected = expected.to_token_stream().to_string();

    assert_eq!(actual, expected, "{message}");
}

fn runtime_expansion(expr: Expr) -> proc_macro2::TokenStream {
    quote! {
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

fn assert_runtime_expansion(input: proc_macro2::TokenStream) {
    let parsed = syn::parse2::<DurationExpr>(input.clone())
        .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));

    let original: Expr = syn::parse2(input.clone()).unwrap();

    assert_eq!(
        parsed.duration(),
        None,
        "`{input}` is not known at compile time"
    );

    assert_tokens_eq(
        parsed.as_expr(),
        &original,
        &format!("`{input}` should preserve the original expression"),
    );

    assert_tokens_eq(
        parsed.to_token_stream(),
        runtime_expansion(original),
        &format!("wrong runtime expansion for `{input}`"),
    );
}

#[test]
fn accepts_strings() {
    let cases = [
        (quote!("1us"), Duration::from_micros(1)),
        (quote!("1ms"), Duration::from_millis(1)),
        (quote!("1s"), Duration::from_secs(1)),
        (quote!("1m"), Duration::from_secs(60)),
        (quote!("1h"), Duration::from_secs(3600)),
        // no unit: milliseconds
        (quote!("100"), Duration::from_millis(100)),
        (quote!("0"), Duration::ZERO),
        // surrounding whitespace is trimmed
        (quote!(" 5s "), Duration::from_secs(5)),
        (quote!("  5s"), Duration::from_secs(5)),
        (quote!("5s  "), Duration::from_secs(5)),
        (quote!("\t5s\n"), Duration::from_secs(5)),
        (quote!(" 5 "), Duration::from_millis(5)),
        // larger values
        (quote!("1500ms"), Duration::from_millis(1500)),
        (quote!("90m"), Duration::from_secs(5400)),
        (quote!("24h"), Duration::from_secs(86400)),
        (quote!("2500000us"), Duration::from_micros(2_500_000)),
        // boundaries that still fit
        (
            quote!("18446744073709551615s"),
            Duration::from_secs(u64::MAX),
        ),
        (
            quote!("307445734561825860m"),
            Duration::from_secs(307445734561825860 * 60),
        ),
        (
            quote!("5124095576030431h"),
            Duration::from_secs(5124095576030431 * 3600),
        ),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<DurationExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));

        assert_eq!(
            parsed.duration(),
            Some(want),
            "wrong duration for `{input}`"
        );

        let secs = want.as_secs();
        let nanos = want.subsec_nanos();

        assert_tokens_eq(
            parsed.to_token_stream(),
            quote!(::core::time::Duration::new(#secs, #nanos)),
            &format!("wrong expansion for `{input}`"),
        );
    }
}

#[test]
fn accepts_literals() {
    let cases = [
        (quote!(1us), Duration::from_micros(1)),
        (quote!(1ms), Duration::from_millis(1)),
        (quote!(1s), Duration::from_secs(1)),
        (quote!(1m), Duration::from_secs(60)),
        (quote!(1h), Duration::from_secs(3600)),
        // no unit: milliseconds
        (quote!(100), Duration::from_millis(100)),
        (quote!(0), Duration::ZERO),
        // larger values, separators, other bases
        (quote!(1500ms), Duration::from_millis(1500)),
        (quote!(1_000ms), Duration::from_secs(1)),
        (quote!(0x10ms), Duration::from_millis(16)),
        (quote!(90m), Duration::from_secs(5400)),
        (quote!(18446744073709551615s), Duration::from_secs(u64::MAX)),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<DurationExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));

        assert_eq!(
            parsed.duration(),
            Some(want),
            "wrong duration for `{input}`"
        );

        let secs = want.as_secs();
        let nanos = want.subsec_nanos();

        assert_tokens_eq(
            parsed.to_token_stream(),
            quote!(::core::time::Duration::new(#secs, #nanos)),
            &format!("wrong expansion for `{input}`"),
        );
    }
}

#[test]
fn accepts_parenthesized_literals() {
    let cases = [
        (quote!(("1s")), Duration::from_secs(1)),
        (quote!((1s)), Duration::from_secs(1)),
        (quote!((1500ms)), Duration::from_millis(1500)),
        (quote!((100)), Duration::from_millis(100)),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<DurationExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));

        assert_eq!(
            parsed.duration(),
            Some(want),
            "wrong duration for `{input}`"
        );

        let secs = want.as_secs();
        let nanos = want.subsec_nanos();

        assert_tokens_eq(
            parsed.to_token_stream(),
            quote!(::core::time::Duration::new(#secs, #nanos)),
            &format!("wrong expansion for `{input}`"),
        );
    }
}

#[test]
fn accepts_paths() {
    let inputs = [
        // variables, consts, statics
        quote!(timeout),
        quote!(TIMEOUT),
        quote!(config::TIMEOUT),
        quote!(crate::config::TIMEOUT),
        quote!(::my_crate::TIMEOUT),
        quote!(Self::TIMEOUT),
        quote!(<T as Trait>::TIMEOUT),
    ];

    for input in inputs {
        assert_runtime_expansion(input);
    }
}

#[test]
fn accepts_field_access() {
    let inputs = [
        quote!(obj.timeout),
        quote!(self.timeout),
        quote!(CONFIG.inner.timeout),
        quote!(tuple.0),
        quote!(config.get().timeout),
    ];

    for input in inputs {
        assert_runtime_expansion(input);
    }
}

#[test]
fn accepts_method_calls() {
    let inputs = [
        quote!(obj.timeout()),
        quote!(a.b().c()),
        quote!(obj.get(1)),
        quote!(x.unwrap_or_default()),
        quote!(obj.get_timeout()),
        quote!(config.get_timeout()),
    ];

    for input in inputs {
        assert_runtime_expansion(input);
    }
}

#[test]
fn accepts_function_calls() {
    let inputs = [
        quote!(get_timeout()),
        quote!(config::timeout()),
        quote!(f(a, b)),
        quote!(<T as Trait>::timeout()),
    ];

    for input in inputs {
        assert_runtime_expansion(input);
    }
}

#[test]
fn accepts_references() {
    let inputs = [
        quote!(&timeout),
        quote!(&mut timeout),
        quote!(&&timeout),
        quote!(&obj.timeout),
        quote!(&config::TIMEOUT),
        quote!(&obj.timeout()),
        quote!(&get_timeout()),
        quote!(&"1s"),
    ];

    for input in inputs {
        assert_runtime_expansion(input);
    }
}

#[test]
fn parentheses_are_preserved() {
    let inputs = [
        quote!((timeout)),
        quote!((obj.timeout)),
        quote!((obj.timeout())),
        quote!((get_timeout())),
        quote!((&timeout)),
        quote!(("1s")),
        quote!((1500ms)),
    ];

    for input in inputs {
        let parsed = syn::parse2::<DurationExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));

        let original: Expr = syn::parse2(input.clone()).unwrap();

        assert_tokens_eq(
            parsed.as_expr(),
            &original,
            &format!("`{input}` should preserve its original expression"),
        );
    }
}

#[test]
fn to_expr_preserves_original_expression() {
    let inputs = [
        quote!(1500ms),
        quote!("1s"),
        quote!(timeout),
        quote!(config.timeout),
        quote!(get_timeout()),
        quote!(config.get_timeout()),
        quote!(&timeout),
        quote!((timeout)),
    ];

    for input in inputs {
        let parsed = syn::parse2::<DurationExpr>(input.clone()).unwrap();
        let original: Expr = syn::parse2(input.clone()).unwrap();

        assert_tokens_eq(
            parsed.to_expr(),
            &original,
            &format!("wrong original expression for `{input}`"),
        );
    }
}

#[test]
fn expands_to_duration_new() {
    let cases = [
        (quote!("1500ms"), 1u64, 500_000_000u32),
        (quote!(1500ms), 1, 500_000_000),
        (quote!(2s), 2, 0),
        (quote!(1us), 0, 1_000),
        (quote!(1h), 3600, 0),
        (quote!(0), 0, 0),
    ];

    for (input, secs, nanos) in cases {
        let parsed = syn::parse2::<DurationExpr>(input.clone()).unwrap();

        assert_tokens_eq(
            parsed.to_token_stream(),
            quote!(::core::time::Duration::new(#secs, #nanos)),
            &format!("wrong expansion for `{input}`"),
        );
    }
}

#[test]
fn expands_non_literals_at_runtime() {
    let inputs = [
        quote!(timeout),
        quote!(config::TIMEOUT),
        quote!(config.timeout),
        quote!(get_timeout()),
        quote!(config.get_timeout()),
        quote!(&config.timeout),
        quote!(&get_timeout()),
    ];

    for input in inputs {
        assert_runtime_expansion(input);
    }
}

#[test]
fn rejects_with_specific_message() {
    let cases = [
        // unknown units
        (quote!("1x"), "unknown duration unit `x`"),
        (quote!("1 xs"), "no spaces allowed"),
        (quote!("5 s"), "no spaces allowed"),
        (quote!("5\ts"), "no spaces allowed"),
        (quote!(" 5 s "), "no spaces allowed"),
        (quote!("1 0s"), "no spaces allowed"),
        (quote!("1s 2s"), "no spaces allowed"),
        (quote!("1S"), "unknown duration unit `S`"),
        (quote!("1.5s"), "unknown duration unit `.5s`"),
        (quote!("5s5"), "unknown duration unit `s5`"),
        (quote!("1_000"), "unknown duration unit `_000`"),
        (quote!(1x), "unknown duration unit `x`"),
        (quote!(5u8), "unknown duration unit `u8`"),
        (quote!(5usize), "unknown duration unit `usize`"),
        (quote!(5S), "unknown duration unit `S`"),
        // no number
        (quote!(""), "expected a number"),
        (quote!("s"), "expected a number"),
        (quote!("abc"), "expected a number"),
        (quote!("-5"), "expected a number"),
        (quote!("  "), "expected a number"),
        (quote!(" "), "expected a number"),
        // negative
        (quote!(-5s), "cannot be negative"),
        (quote!(-5), "cannot be negative"),
        (quote!(-1.5s), "cannot be negative"),
        (quote!((-5s)), "cannot be negative"),
        // fractions
        (quote!(1.5s), "fractional durations are not supported"),
        (quote!(1.5), "fractional durations are not supported"),
        // too large
        (quote!("99999999999999999999"), "number too large"),
        (quote!(99999999999999999999), "number too large"),
        (quote!(307445734561825861m), "duration is too large"),
        (quote!("307445734561825861m"), "duration is too large"),
        (quote!(5124095576030432h), "duration is too large"),
    ];

    for (input, want) in cases {
        let err = syn::parse2::<DurationExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));

        assert!(
            err.to_string().contains(want),
            "`{input}`: expected error containing `{want}`, got `{err}`"
        );
    }
}

#[test]
fn rejects_non_duration_tokens_with_shape_error() {
    let inputs = [
        // other literals
        quote!(true),
        quote!('c'),
        quote!(b"1s"),
        // operators
        quote!(1s + 2s),
        quote!(a + b),
        quote!(-timeout),
        quote!(a == b),
        // other expressions
        quote!(arr[0]),
        quote!(if a { 1s } else { 2s }),
        quote!({ timeout }),
        quote!(|| timeout),
        quote!(x as u64),
        quote!(*timeout),
        quote!(timeout?),
        quote!(*&timeout),
        quote!(&timeout as u64),
        quote!(get_timeout()?),
        quote!(get_timeout() * 2),
        quote!(format!("{}s", 1)),
        // tuples
        quote!((timeout,)),
        quote!((a, b)),
        quote!(()),
        // incomplete
        quote!(a+),
        quote!(),
    ];

    for input in inputs {
        let err = syn::parse2::<DurationExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));

        assert_eq!(
            err.to_string(),
            ERR_PARSE_DURATION_EXPR,
            "wrong error for `{input}`"
        );
    }
}

#[test]
fn rejects_trailing_tokens() {
    for input in [
        quote!(1s extra),
        quote!(1s, 2s),
        quote!("1s" "2s"),
        quote!(timeout extra),
        quote!(obj.timeout, 2s),
        quote!(get_timeout() extra),
        quote!(&timeout extra),
    ] {
        let err = syn::parse2::<DurationExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));

        assert_ne!(err.to_string(), ERR_PARSE_DURATION_EXPR, "`{input}`");
    }
}

#[test]
fn rejection_converts_to_compile_error() {
    let err = syn::parse2::<DurationExpr>(quote!(1x)).err().unwrap();

    let tokens = err.to_compile_error().to_string();

    assert!(tokens.contains("compile_error"));
    assert!(tokens.contains("unknown duration unit"));
}

#[test]
fn to_expr_and_to_tokens_are_distinct() {
    let parsed = syn::parse2::<DurationExpr>(quote!(2s)).unwrap();

    let original = parsed.as_expr().clone();
    let generated = parsed.to_token_stream();

    let original_expr: Expr = syn::parse_quote!(2s);
    let generated_expr: Expr = syn::parse_quote! {
        ::core::time::Duration::new(2u64, 0u32)
    };

    assert_tokens_eq(&original, &original_expr, "wrong original expression");

    assert_tokens_eq(&generated, &generated_expr, "wrong generated expression");

    assert_tokens_eq(
        parsed.to_expr(),
        &original_expr,
        "to_expr should return the original expression",
    );
}

#[test]
fn interpolates_in_quote() {
    let parsed = syn::parse2::<DurationExpr>(quote!(2s)).unwrap();

    let out: Expr = syn::parse_quote! {
        ::my_crate::sleep(#parsed)
    };

    let want: Expr = syn::parse_quote! {
        ::my_crate::sleep(
            ::core::time::Duration::new(2u64, 0u32)
        )
    };

    assert_tokens_eq(out, want, "wrong interpolated literal expression");
}

#[test]
fn interpolates_non_literals_in_quote() {
    let parsed = syn::parse2::<DurationExpr>(quote!(config.get_timeout())).unwrap();

    let out: Expr = syn::parse_quote! {
        ::my_crate::sleep(#parsed)
    };

    let expected = runtime_expansion(syn::parse_quote!(config.get_timeout()));

    let want: Expr = syn::parse_quote! {
        ::my_crate::sleep(#expected)
    };

    assert_tokens_eq(out, want, "wrong interpolated runtime expression");
}
