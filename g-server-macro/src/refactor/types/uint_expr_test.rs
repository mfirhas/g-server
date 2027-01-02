use super::uint_expr::{ERR_PARSE_UINT_EXPR, UIntExpr};
use quote::{ToTokens, quote};
use syn::{Expr, ExprCall};

#[test]
fn literals_become_typed_u64() {
    let cases = [
        (quote!(42), quote!(42u64)),
        (quote!(0), quote!(0u64)),
        (quote!(42u8), quote!(42u64)),
        (quote!(5i32), quote!(5u64)),
        (quote!(1_000), quote!(1000u64)),
        (quote!(0xFF), quote!(255u64)),
        (
            quote!(18446744073709551615),
            quote!(18446744073709551615u64),
        ),
        // parentheses are looked through
        (quote!((42)), quote!(42u64)),
        (quote!((42)), quote!(42u64)),
    ];

    for (input, want) in cases {
        let parsed = syn::parse2::<UIntExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse2(want).unwrap();
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn non_literals_are_wrapped_in_into() {
    let inputs = [
        // paths: variables, consts, statics
        quote!(count),
        quote!(COUNT),
        quote!(config::COUNT),
        quote!(crate::config::COUNT),
        quote!(::my_crate::COUNT),
        quote!(Self::COUNT),
        quote!(<T as Trait>::COUNT),
        // field access
        quote!(obj.count),
        quote!(self.count),
        quote!(CONFIG.inner.count),
        quote!(tuple.0),
        // method calls
        quote!(obj.count()),
        quote!(a.b().c()),
        quote!(obj.get(1)),
        quote!(x.unwrap_or(0)),
        // mixed chains
        quote!(obj.get().count),
        // function calls
        quote!(get_count()),
        quote!(config::count()),
        quote!(u64::from(x)),
        quote!(f(a, b)),
        quote!(<T as Trait>::count()),
    ];

    for input in inputs {
        let parsed = syn::parse2::<UIntExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(::core::convert::Into::<u64>::into(#input));
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn parens_are_stripped_before_into() {
    let cases = [
        (quote!((count)), quote!(count)),
        (quote!((count)), quote!(count)),
        (quote!((obj.count)), quote!(obj.count)),
        (quote!((get_count())), quote!(get_count())),
    ];

    for (input, inner) in cases {
        let parsed = syn::parse2::<UIntExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(::core::convert::Into::<u64>::into(#inner));
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn references_are_cloned_then_converted() {
    let cases = [
        (quote!(&count), quote!(&count)),
        (quote!(&mut count), quote!(&mut count)),
        (quote!(&obj.count), quote!(&obj.count)),
        (quote!(&config::COUNT), quote!(&config::COUNT)),
        (quote!(&obj.count()), quote!(&obj.count())),
        (quote!(&get_count()), quote!(&get_count())),
        // outer parentheses are dropped
        (quote!((&count)), quote!(&count)),
    ];

    for (input, inner) in cases {
        let parsed = syn::parse2::<UIntExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(
            ::core::convert::Into::<u64>::into(::core::clone::Clone::clone(#inner))
        );
        assert_eq!(parsed.get_lit(), None, "`{input}`");
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn rejects_with_validate_error() {
    let inputs = [
        // negative numbers
        quote!(-5),
        quote!(-0),
        quote!((-5)),
        // non-integer literals
        quote!(3.5),
        quote!("42"),
        quote!(true),
        quote!('c'),
        quote!(b"bytes"),
        // other expressions
        quote!(a + b),
        quote!(arr[0]),
        quote!(if a { 1 } else { 2 }),
        quote!({ count }),
        quote!(|| count),
        quote!(x as u64),
        quote!(*count),
        quote!(count?),
        quote!(*&count),
        quote!(&count as u64),
        quote!(get_count()?),
        quote!(get_count() + 1),
        // tuples
        quote!((count,)),
        quote!((a, b)),
        quote!(()),
        // invalid expressions behind parens
        quote!((a + b)),
        quote!((3.5)),
    ];

    for input in inputs {
        match syn::parse2::<UIntExpr>(input.clone()) {
            Ok(s) => panic!(
                "`{input}` should be rejected, but parsed as `{}`",
                s.to_token_stream()
            ),
            Err(e) => assert_eq!(
                e.to_string(),
                ERR_PARSE_UINT_EXPR,
                "wrong error for `{input}`"
            ),
        }
    }
}

#[test]
fn rejects_literals_over_u64_max() {
    for input in [
        quote!(18446744073709551616),
        quote!((18446744073709551616)),
        quote!(0xFFFF_FFFF_FFFF_FFFF_F),
    ] {
        let err = syn::parse2::<UIntExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_eq!(
            err.to_string(),
            "number too large to fit in target type",
            "`{input}`"
        );
    }
}

#[test]
fn rejects_with_syntax_error() {
    for input in [
        quote!(),
        quote!(count extra),
        quote!(a, b),
        quote!(get_count() extra),
        quote!(&count extra),
    ] {
        let err = syn::parse2::<UIntExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_ne!(
            err.to_string(),
            ERR_PARSE_UINT_EXPR,
            "`{input}` should fail in syn, not validate"
        );
    }
}

#[test]
fn rejection_converts_to_compile_error() {
    let err = syn::parse2::<UIntExpr>(quote!(-5)).err().unwrap();
    let tokens = err.to_compile_error().to_string();
    assert!(tokens.contains("compile_error"));
    assert!(tokens.contains(ERR_PARSE_UINT_EXPR));
}

#[test]
fn as_expr_is_the_into_call() {
    let parsed = syn::parse2::<UIntExpr>(quote!(obj.count)).unwrap();
    let Expr::Call(ExprCall { func, args, .. }) = parsed.as_expr() else {
        panic!("expected Expr::Call, got {:?}", parsed.as_expr());
    };
    let want: Expr = syn::parse_quote!(::core::convert::Into::<u64>::into);
    assert_eq!(**func, want);
    assert_eq!(args.len(), 1);
}

#[test]
fn to_expr_matches_as_expr() {
    let parsed = syn::parse2::<UIntExpr>(quote!(obj.count)).unwrap();
    let borrowed = parsed.as_expr().clone();
    assert_eq!(borrowed, parsed.to_expr());
}

#[test]
fn to_tokens_emits_wrapped_expr() {
    for input in [quote!(count), quote!(42)] {
        let parsed = syn::parse2::<UIntExpr>(input).unwrap();
        let reparsed: Expr = syn::parse2(parsed.to_token_stream()).unwrap();
        assert_eq!(&reparsed, parsed.as_expr());
    }
}

#[test]
fn interpolates_in_quote() {
    let parsed = syn::parse2::<UIntExpr>(quote!(obj.count)).unwrap();
    let out: Expr = syn::parse_quote! { ::my_crate::new(#parsed) };
    let want: Expr = syn::parse_quote! {
        ::my_crate::new(::core::convert::Into::<u64>::into(obj.count))
    };
    assert_eq!(out, want);
}

#[test]
fn parses_uint_literal() {
    let ue: UIntExpr = syn::parse2(quote!(42)).unwrap();
    assert_eq!(ue.get_lit(), Some(42));
    assert_eq!(quote!(#ue).to_string(), "42u64");
}

#[test]
fn parses_zero_literal() {
    let ue: UIntExpr = syn::parse2(quote!(0)).unwrap();
    assert_eq!(ue.get_lit(), Some(0));
    assert_eq!(quote!(#ue).to_string(), "0u64");
}

#[test]
fn parses_hex_literal() {
    let ue: UIntExpr = syn::parse2(quote!(0xFF)).unwrap();
    assert_eq!(ue.get_lit(), Some(255));
    assert_eq!(quote!(#ue).to_string(), "255u64");
}

#[test]
fn parses_suffixed_literal() {
    let ue: UIntExpr = syn::parse2(quote!(42u64)).unwrap();
    assert_eq!(ue.get_lit(), Some(42));
    assert_eq!(quote!(#ue).to_string(), "42u64");
}

#[test]
fn parses_paren_literal() {
    let ue: UIntExpr = syn::parse2(quote!((42))).unwrap();
    assert_eq!(ue.get_lit(), Some(42));
    assert_eq!(quote!(#ue).to_string(), "42u64");
}

#[test]
fn parses_path() {
    let ue: UIntExpr = syn::parse2(quote!(NUMBER)).unwrap();
    assert_eq!(ue.get_lit(), None);
    assert_eq!(
        quote!(#ue).to_string(),
        ":: core :: convert :: Into :: < u64 > :: into (NUMBER)"
    );
}

#[test]
fn parses_qualified_path() {
    let ue: UIntExpr = syn::parse2(quote!(config::NUMBER)).unwrap();
    assert_eq!(ue.get_lit(), None);
    assert_eq!(
        quote!(#ue).to_string(),
        ":: core :: convert :: Into :: < u64 > :: into (config :: NUMBER)"
    );
}

#[test]
fn parses_field_access() {
    let ue: UIntExpr = syn::parse2(quote!(obj.field_uint64)).unwrap();
    assert_eq!(ue.get_lit(), None);
    assert_eq!(
        quote!(#ue).to_string(),
        ":: core :: convert :: Into :: < u64 > :: into (obj . field_uint64)"
    );
}

#[test]
fn parses_method_call() {
    let ue: UIntExpr = syn::parse2(quote!(obj.return_uint64())).unwrap();
    assert_eq!(ue.get_lit(), None);
    assert_eq!(
        quote!(#ue).to_string(),
        ":: core :: convert :: Into :: < u64 > :: into (obj . return_uint64 ())"
    );
}

#[test]
fn parses_function_call() {
    let ue: UIntExpr = syn::parse2(quote!(get_uint64())).unwrap();
    assert_eq!(ue.get_lit(), None);
    assert_eq!(
        quote!(#ue).to_string(),
        ":: core :: convert :: Into :: < u64 > :: into (get_uint64 ())"
    );
}

#[test]
fn parses_reference() {
    let ue: UIntExpr = syn::parse2(quote!(&NUMBER)).unwrap();
    assert_eq!(ue.get_lit(), None);
    assert_eq!(
        quote!(#ue).to_string(),
        ":: core :: convert :: Into :: < u64 > :: into (:: core :: clone :: Clone :: clone (& NUMBER))"
    );
}

#[test]
fn rejects_negative_literal() {
    assert!(syn::parse2::<UIntExpr>(quote!(-1)).is_err());
}

#[test]
fn rejects_string_literal() {
    assert!(syn::parse2::<UIntExpr>(quote!("42")).is_err());
}

#[test]
fn rejects_bool_literal() {
    assert!(syn::parse2::<UIntExpr>(quote!(true)).is_err());
}

#[test]
fn rejects_float_literal() {
    assert!(syn::parse2::<UIntExpr>(quote!(4.2)).is_err());
}

#[test]
fn rejects_overflowing_literal() {
    assert!(syn::parse2::<UIntExpr>(quote!(99999999999999999999999999)).is_err());
}

#[test]
fn rejects_binary_op() {
    assert!(syn::parse2::<UIntExpr>(quote!(a + b)).is_err());
}
