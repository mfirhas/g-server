use super::byte_size_expr::{ByteSizeExpr, ERR_PARSE_BYTE_SIZE_EXPR};
use quote::{ToTokens, quote};
use syn::Expr;

const KIB: u64 = 1024;
const MIB: u64 = 1024 * 1024;

#[test]
fn accepts_strings() {
    let cases = [
        (quote!("10B"), 10),
        (quote!("10KiB"), 10 * KIB),
        (quote!("10MiB"), 10 * MIB),
        (quote!("1B"), 1),
        (quote!("1KiB"), 1024),
        (quote!("1MiB"), 1_048_576),
        // no unit: bytes
        (quote!("10"), 10),
        (quote!("0"), 0),
        (quote!("0KiB"), 0),
        // surrounding whitespace is trimmed
        (quote!(" 10KiB "), 10 * KIB),
        (quote!("  10KiB"), 10 * KIB),
        (quote!("10KiB  "), 10 * KIB),
        (quote!("\t10KiB\n"), 10 * KIB),
        (quote!(" 10 "), 10),
        // larger values
        (quote!("4096"), 4096),
        (quote!("512KiB"), 512 * KIB),
        (quote!("1024MiB"), 1024 * MIB),
        // boundaries that still fit
        (quote!("18446744073709551615"), u64::MAX),
        (quote!("18446744073709551615B"), u64::MAX),
        (quote!("18014398509481983KiB"), 18014398509481983 * KIB),
        (quote!("17592186044415MiB"), 17592186044415 * MIB),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(parsed.get_lit().unwrap(), want, "wrong size for `{input}`");
    }
}

#[test]
fn accepts_literals() {
    let cases = [
        (quote!(10B), 10),
        (quote!(10KiB), 10 * KIB),
        (quote!(10MiB), 10 * MIB),
        (quote!(1B), 1),
        (quote!(1KiB), 1024),
        (quote!(1MiB), 1_048_576),
        // no unit: bytes
        (quote!(10), 10),
        (quote!(0), 0),
        (quote!(0KiB), 0),
        // separators and other bases
        (quote!(1_000B), 1000),
        (quote!(1_024), 1024),
        (quote!(0x10KiB), 16 * KIB),
        (quote!(0b100MiB), 4 * MIB),
        (quote!(0o10B), 8),
        // boundaries that still fit
        (quote!(18446744073709551615), u64::MAX),
        (quote!(18446744073709551615B), u64::MAX),
        (quote!(18014398509481983KiB), 18014398509481983 * KIB),
        (quote!(17592186044415MiB), 17592186044415 * MIB),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(parsed.get_lit().unwrap(), want, "wrong size for `{input}`");
    }
}

#[test]
fn units_are_case_insensitive() {
    let cases = [
        (quote!("10b"), 10),
        (quote!("10kib"), 10 * KIB),
        (quote!("10KIB"), 10 * KIB),
        (quote!("10kIb"), 10 * KIB),
        (quote!("10mib"), 10 * MIB),
        (quote!("10MIB"), 10 * MIB),
        (quote!("10mIb"), 10 * MIB),
        (quote!(10b), 10),
        (quote!(10kib), 10 * KIB),
        (quote!(10KIB), 10 * KIB),
        (quote!(10kIb), 10 * KIB),
        (quote!(10mib), 10 * MIB),
        (quote!(10MIB), 10 * MIB),
        (quote!(10mIb), 10 * MIB),
        // `b` and `B` are hex digits, not a unit, after `0x`
        (quote!(0x10b), 267),
        (quote!(0x10B), 267),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(parsed.get_lit(), Some(want), "wrong size for `{input}`");
    }
}

#[test]
fn accepts_parenthesized() {
    let cases = [
        (quote!(("10KiB")), 10 * KIB),
        (quote!((10KiB)), 10 * KIB),
        (quote!((10MiB)), 10 * MIB),
        (quote!((10)), 10),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(parsed.get_lit().unwrap(), want, "wrong size for `{input}`");
    }
}

#[test]
fn expands_to_typed_u64_literal() {
    let cases = [
        (quote!("10KiB"), quote!(10240u64)),
        (quote!(10KiB), quote!(10240u64)),
        (quote!(10B), quote!(10u64)),
        (quote!(10), quote!(10u64)),
        (quote!(1MiB), quote!(1048576u64)),
        (quote!((1MiB)), quote!(1048576u64)),
        (quote!(0), quote!(0u64)),
        (
            quote!(18446744073709551615),
            quote!(18446744073709551615u64),
        ),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone()).unwrap();
        let want: Expr = syn::parse2(want).unwrap();
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn runtime_values_are_resolved_at_runtime() {
    let inputs = [
        // paths: variables, consts, statics
        quote!(size),
        quote!(SIZE),
        quote!(config::SIZE),
        quote!(crate::config::SIZE),
        quote!(::my_crate::SIZE),
        quote!(Self::SIZE),
        quote!(<T as Trait>::SIZE),
        quote!(u64::MAX),
        // field access
        quote!(obj.size),
        quote!(self.size),
        quote!(CONFIG.inner.size),
        quote!(tuple.0),
        quote!(config::CONFIG.size),
        // method calls
        quote!(obj.size()),
        quote!(a.b().c()),
        quote!(obj.get(1)),
        quote!(x.unwrap_or_default()),
        quote!(obj.get().size),
        quote!(obj.inner.size()),
        quote!(s.as_str()),
        quote!(obj.name().trim()),
        // function calls
        quote!(get_size()),
        quote!(config::size()),
        quote!(u64::from(x)),
        quote!(String::from("10KiB")),
        quote!(f(a, b)),
        quote!(Some(1).unwrap()),
        quote!(<T as Trait>::size()),
        // references
        quote!(&size),
        quote!(&obj.size),
        quote!(&obj.inner.name),
        quote!(&r.to.path.value),
        quote!(&config::SIZE),
        quote!(&obj.size()),
        quote!(&get_size()),
        quote!(&"10KiB"),
        quote!(&mut size),
    ];

    for input in inputs {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));

        // not known at compile time
        assert_eq!(
            parsed.get_lit(),
            None,
            "`{input}` is not known at compile time"
        );

        // a block that converts the user's expression with `ToString`
        assert!(
            matches!(parsed.as_expr(), Expr::Block(_)),
            "`{input}` should expand to a block"
        );
        let out = parsed.to_token_stream().to_string();
        let want = quote!(::std::string::ToString::to_string(&(#input))).to_string();
        assert!(
            out.contains(&want),
            "`{input}`: `{out}` does not contain `{want}`"
        );
    }
}

#[test]
fn runtime_expansion_parses_and_scales_the_string() {
    let parsed = syn::parse2::<ByteSizeExpr>(quote!(size)).unwrap();
    let out = parsed.to_token_stream().to_string();

    // units, trimming, and the checks that produce the panics
    for part in [
        "trim ()",
        "is_whitespace",
        "is_ascii_digit",
        "parse :: < u64 >",
        "to_ascii_lowercase",
        "\"\" | \"b\" => 1",
        "\"kib\" => 1 << 10",
        "\"mib\" => 1 << 20",
        "checked_mul",
        "no spaces allowed inside a size",
        "expected a number like",
        "number too large",
        "unknown size unit",
        "size is too large",
    ] {
        assert!(out.contains(part), "expansion is missing `{part}`:\n{out}");
    }
}

#[test]
fn runtime_expansion_is_the_same_shape_for_every_form() {
    // path, field, method call, function call and reference all expand to the
    // same block, only the wrapped expression differs
    let inputs = [
        quote!(size),
        quote!(obj.size),
        quote!(obj.size()),
        quote!(get_size()),
        quote!(&size),
    ];

    for input in inputs {
        let out = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap()
            .to_token_stream()
            .to_string();
        let wrapped = quote!(::std::string::ToString::to_string(&(#input))).to_string();
        let rest = out.replace(&wrapped, "");
        let baseline = syn::parse2::<ByteSizeExpr>(quote!(x))
            .unwrap()
            .to_token_stream()
            .to_string()
            .replace(
                &quote!(::std::string::ToString::to_string(&(x))).to_string(),
                "",
            );
        assert_eq!(rest, baseline, "`{input}` expands to a different shape");
    }
}

#[test]
fn runtime_parentheses_are_dropped() {
    let cases = [
        (quote!((size)), quote!(size)),
        (quote!((size)), quote!(size)),
        (quote!((obj.size)), quote!(obj.size)),
        (quote!((obj.size())), quote!(obj.size())),
        (quote!((get_size())), quote!(get_size())),
        (quote!((&size)), quote!(&size)),
        (quote!((&obj.size)), quote!(&obj.size)),
    ];

    for (input, inner) in cases {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let direct = syn::parse2::<ByteSizeExpr>(inner.clone()).unwrap();
        assert_eq!(parsed.get_lit(), None, "`{input}`");
        assert_eq!(
            parsed.as_expr(),
            direct.as_expr(),
            "`{input}` should expand like `{inner}`"
        );
    }
}

#[test]
fn literals_never_become_runtime_blocks() {
    for input in [quote!("10KiB"), quote!(10KiB), quote!(10), quote!((10KiB))] {
        let parsed = syn::parse2::<ByteSizeExpr>(input.clone()).unwrap();
        assert!(parsed.get_lit().is_some(), "`{input}`");
        assert!(
            matches!(parsed.as_expr(), Expr::Lit(_)),
            "`{input}` should expand to a literal"
        );
        assert!(
            !parsed.to_token_stream().to_string().contains("ToString"),
            "`{input}`"
        );
    }
}

#[test]
fn runtime_values_keep_the_user_expression() {
    // the user's expression is passed through untouched, so rustc reports a
    // type error (e.g. not `Display`) on the user's own tokens
    let parsed = syn::parse2::<ByteSizeExpr>(quote!(obj.size)).unwrap();
    let out = parsed.to_token_stream().to_string();
    assert!(out.contains("obj . size"), "{out}");
}

#[test]
fn rejects_with_specific_message() {
    let cases = [
        // unknown units
        (quote!("10x"), "unknown/unsupported size unit `x`"),
        (quote!("10KB"), "unknown/unsupported size unit `KB`"),
        (quote!("10kb"), "unknown/unsupported size unit `kb`"),
        (quote!("10Kb"), "unknown/unsupported size unit `Kb`"),
        (quote!("10MB"), "unknown/unsupported size unit `MB`"),
        (quote!("10mb"), "unknown/unsupported size unit `mb`"),
        (quote!("10GB"), "unknown/unsupported size unit `GB`"),
        (quote!("10GiB"), "unknown/unsupported size unit `GiB`"),
        (quote!("10Ki"), "unknown/unsupported size unit `Ki`"),
        (quote!("10Mi"), "unknown/unsupported size unit `Mi`"),
        (quote!("1.5KiB"), "unknown/unsupported size unit `.5KiB`"),
        (quote!("10KiB5"), "unknown/unsupported size unit `KiB5`"),
        (quote!("1_000"), "unknown/unsupported size unit `_000`"),
        (quote!(10x), "unknown/unsupported size unit `x`"),
        (quote!(10KB), "unknown/unsupported size unit `KB`"),
        (quote!(10kb), "unknown/unsupported size unit `kb`"),
        (quote!(10MB), "unknown/unsupported size unit `MB`"),
        (quote!(10mb), "unknown/unsupported size unit `mb`"),
        (quote!(10GB), "unknown/unsupported size unit `GB`"),
        (quote!(10GiB), "unknown/unsupported size unit `GiB`"),
        (quote!(10u8), "unknown/unsupported size unit `u8`"),
        (quote!(10usize), "unknown/unsupported size unit `usize`"),
        // spaces inside
        (quote!("10 KiB"), "no spaces allowed"),
        (quote!("10\tKiB"), "no spaces allowed"),
        (quote!(" 10 KiB "), "no spaces allowed"),
        (quote!("1 0KiB"), "no spaces allowed"),
        (quote!("10KiB 5"), "no spaces allowed"),
        // no number
        (quote!(""), "expected a number"),
        (quote!("KiB"), "expected a number"),
        (quote!("abc"), "expected a number"),
        (quote!("-10"), "expected a number"),
        (quote!("  "), "expected a number"),
        // negative
        (quote!(-10KiB), "cannot be negative"),
        (quote!(-10), "cannot be negative"),
        (quote!(-1.5KiB), "cannot be negative"),
        (quote!((-10KiB)), "cannot be negative"),
        // fractions
        (quote!(1.5KiB), "fractional sizes are not supported"),
        (quote!(1.5), "fractional sizes are not supported"),
        // too large
        (quote!("99999999999999999999"), "number too large"),
        (quote!(99999999999999999999), "number too large"),
        (quote!(18014398509481984KiB), "size is too large"),
        (quote!("18014398509481984KiB"), "size is too large"),
        (quote!(17592186044416MiB), "size is too large"),
        (quote!("17592186044416MiB"), "size is too large"),
    ];

    for (input, want) in cases {
        let err = syn::parse2::<ByteSizeExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert!(
            err.to_string().contains(want),
            "`{input}`: expected error containing `{want}`, got `{err}`"
        );
    }
}

#[test]
fn rejects_non_size_tokens_with_shape_error() {
    let inputs = [
        // other literals
        quote!(true),
        quote!('c'),
        quote!(b"10KiB"),
        // macro calls
        quote!(format!("{}KiB", 1)),
        quote!(vec![1]),
        // operators
        quote!(1KiB + 1MiB),
        quote!(a + b),
        quote!(-size),
        quote!(a == b),
        // other expressions
        quote!(arr[0]),
        quote!(if a { 1KiB } else { 2KiB }),
        quote!({ 10KiB }),
        quote!(|| 10),
        quote!(x as u64),
        quote!(*size),
        quote!(size?),
        quote!(obj.size + 1),
        quote!(get_size() * 2),
        quote!(obj.size as u64),
        quote!(&mut size as u64),
        quote!(*&size),
        quote!(obj.items[0]),
        quote!(obj.size().await),
        quote!(Some(size)?),
        // tuples
        quote!((10KiB,)),
        quote!((a, b)),
        quote!(()),
        // incomplete
        quote!(a+),
        quote!(),
    ];

    for input in inputs {
        let err = syn::parse2::<ByteSizeExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_eq!(
            err.to_string(),
            ERR_PARSE_BYTE_SIZE_EXPR,
            "wrong error for `{input}`"
        );
    }
}

#[test]
fn rejects_trailing_tokens() {
    for input in [
        quote!(10KiB extra),
        quote!(10KiB, 2MiB),
        quote!("10KiB" "2MiB"),
        quote!(10KiB 2MiB),
        quote!(size extra),
        quote!(size, 2MiB),
        quote!(obj.size() extra),
        quote!(get_size() 2MiB),
        quote!(&size extra),
        quote!((size) extra),
    ] {
        let err = syn::parse2::<ByteSizeExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_ne!(err.to_string(), ERR_PARSE_BYTE_SIZE_EXPR, "`{input}`");
    }
}

#[test]
fn rejection_converts_to_compile_error() {
    let err = syn::parse2::<ByteSizeExpr>(quote!(10x)).err().unwrap();
    let tokens = err.to_compile_error().to_string();
    assert!(tokens.contains("compile_error"));
    assert!(tokens.contains("unknown/unsupported size unit"));
}

#[test]
fn to_expr_and_to_tokens_match_as_expr() {
    let parsed = syn::parse2::<ByteSizeExpr>(quote!(10KiB)).unwrap();
    let borrowed = parsed.as_expr().clone();
    let reparsed: Expr = syn::parse2(parsed.to_token_stream()).unwrap();
    assert_eq!(reparsed, borrowed);
    assert_eq!(parsed.to_expr(), borrowed);
}

#[test]
fn interpolates_in_quote() {
    let parsed = syn::parse2::<ByteSizeExpr>(quote!(2KiB)).unwrap();
    let out: Expr = syn::parse_quote! { ::my_crate::alloc(#parsed) };
    let want: Expr = syn::parse_quote! { ::my_crate::alloc(2048u64) };
    assert_eq!(out, want);
}

#[test]
fn interpolates_runtime_value_in_quote() {
    let parsed = syn::parse2::<ByteSizeExpr>(quote!(cfg.size)).unwrap();
    let out: Expr = syn::parse_quote! { ::my_crate::alloc(#parsed) };
    let inner = parsed.as_expr();
    let want: Expr = syn::parse_quote! { ::my_crate::alloc(#inner) };
    assert_eq!(out, want);
    assert!(matches!(inner, Expr::Block(_)));
}
