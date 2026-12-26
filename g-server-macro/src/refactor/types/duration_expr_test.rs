use super::duration_expr::{DurationExpr, ERR_PARSE_DURATION_EXPR};
use quote::{ToTokens, quote};
use std::time::Duration;
use syn::Expr;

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
    }
}

#[test]
fn runtime_values_are_checked_as_duration() {
    let inputs = [
        // paths: variables, consts, statics
        quote!(timeout),
        quote!(TIMEOUT),
        quote!(config::TIMEOUT),
        quote!(crate::config::TIMEOUT),
        quote!(::my_crate::TIMEOUT),
        quote!(Self::TIMEOUT),
        quote!(<T as Trait>::TIMEOUT),
        // field access
        quote!(obj.timeout),
        quote!(self.timeout),
        quote!(CONFIG.inner.timeout),
        quote!(tuple.0),
        // method calls
        quote!(obj.timeout()),
        quote!(a.b().c()),
        quote!(obj.get(1)),
        quote!(x.unwrap_or_default()),
        quote!(obj.get().timeout),
        // function calls
        quote!(get_timeout()),
        quote!(config::timeout()),
        quote!(Duration::from_secs(1)),
        quote!(f(a, b)),
        quote!(<T as Trait>::timeout()),
    ];

    for input in inputs {
        let parsed = syn::parse2::<DurationExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(
            ::core::convert::identity::<::core::time::Duration>(#input)
        );
        assert_eq!(
            parsed.duration(),
            None,
            "`{input}` is not known at compile time"
        );
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn references_are_cloned() {
    let inputs = [
        quote!(&timeout),
        quote!(&mut timeout),
        quote!(&&timeout),
        quote!(&obj.timeout),
        quote!(&config::TIMEOUT),
        quote!(&obj.timeout()),
        quote!(&get_timeout()),
        // the macro accepts any reference, rustc rejects the type
        quote!(&"1s"),
    ];

    for input in inputs {
        let parsed = syn::parse2::<DurationExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(
            <::core::time::Duration as ::core::clone::Clone>::clone(#input)
        );
        assert_eq!(
            parsed.duration(),
            None,
            "`{input}` is not known at compile time"
        );
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn parentheses_are_dropped() {
    let cases = [
        (quote!((timeout)), quote!(timeout)),
        (quote!((timeout)), quote!(timeout)),
        (quote!((obj.timeout)), quote!(obj.timeout)),
        (quote!((obj.timeout())), quote!(obj.timeout())),
        (quote!((get_timeout())), quote!(get_timeout())),
    ];

    for (input, inner) in cases {
        let parsed = syn::parse2::<DurationExpr>(input.clone()).unwrap();
        let want: Expr = syn::parse_quote!(
            ::core::convert::identity::<::core::time::Duration>(#inner)
        );
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn parenthesized_references_are_cloned() {
    let parsed = syn::parse2::<DurationExpr>(quote!((&timeout))).unwrap();
    let want: Expr = syn::parse_quote!(<::core::time::Duration as ::core::clone::Clone>::clone(
        &timeout
    ));
    assert_eq!(parsed.as_expr(), &want);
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
        let want: Expr = syn::parse_quote!(::core::time::Duration::new(#secs, #nanos));
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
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
fn to_expr_and_to_tokens_match_as_expr() {
    let parsed = syn::parse2::<DurationExpr>(quote!(1500ms)).unwrap();
    let borrowed = parsed.as_expr().clone();
    let reparsed: Expr = syn::parse2(parsed.to_token_stream()).unwrap();
    assert_eq!(reparsed, borrowed);
    assert_eq!(parsed.to_expr(), borrowed);
}

#[test]
fn interpolates_in_quote() {
    let parsed = syn::parse2::<DurationExpr>(quote!(2s)).unwrap();
    let out: Expr = syn::parse_quote! { ::my_crate::sleep(#parsed) };
    let want: Expr = syn::parse_quote! {
        ::my_crate::sleep(::core::time::Duration::new(2u64, 0u32))
    };
    assert_eq!(out, want);
}
