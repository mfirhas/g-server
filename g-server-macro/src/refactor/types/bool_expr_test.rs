use super::bool_expr::{BoolExpr, ERR_PARSE_BOOL_EXPR};
use quote::{ToTokens, quote};
use syn::{Expr, ExprCall};

#[test]
fn accepts_and_wraps() {
    let inputs = [
        // literals
        quote!(true),
        quote!(false),
        // paths: variables, consts, statics
        quote!(flag),
        quote!(FLAG),
        quote!(config::FLAG),
        quote!(crate::config::FLAG),
        quote!(::my_crate::FLAG),
        quote!(Self::FLAG),
        quote!(<T as Trait>::FLAG),
        // field access
        quote!(obj.enabled),
        quote!(self.enabled),
        quote!(CONFIG.inner.enabled),
        quote!(tuple.0),
        // method calls
        quote!(obj.is_enabled()),
        quote!(a.b().c()),
        quote!(obj.get(1)),
        quote!(x.unwrap_or(false)),
        quote!(iter.any(|x| x > 1)),
        // mixed chains
        quote!(obj.get().enabled),
        quote!(CONFIG.inner.is_enabled()),
        // parentheses
        quote!((flag)),
        quote!((flag)),
        quote!((obj.enabled)),
        quote!((true)),
        quote!((obj.is_enabled())),
    ];

    for input in inputs {
        let parsed = syn::parse2::<BoolExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(::core::convert::identity::<bool>(#input));
        assert_eq!(parsed.as_expr(), &want, "wrong expansion for `{input}`");
    }
}

#[test]
fn rejects_with_validate_error() {
    let inputs = [
        // non-bool literals
        quote!(1),
        quote!(0),
        quote!(1.5),
        quote!("true"),
        quote!('t'),
        quote!(b"true"),
        // references
        quote!(&flag),
        quote!(&obj.enabled),
        quote!(&true),
        quote!((&flag)),
        // free function calls
        quote!(is_enabled()),
        quote!(Option::is_some(&x)),
        // operators
        quote!(!flag),
        quote!(a && b),
        quote!(a || b),
        quote!(a == b),
        quote!(a < b),
        quote!(a & b),
        quote!(-flag),
        // other expressions
        quote!(arr[0]),
        quote!(if a { true } else { false }),
        quote!({ flag }),
        quote!(|| flag),
        quote!(x as bool),
        quote!(*flag),
        quote!(flag?),
        quote!(matches!(x, Some(_))),
        // tuples
        quote!((flag,)),
        quote!((a, b)),
        quote!(()),
        // invalid expressions behind parens
        quote!((!flag)),
        quote!((1)),
        quote!((a && b)),
    ];

    for input in inputs {
        match syn::parse2::<BoolExpr>(input.clone()) {
            Ok(s) => panic!(
                "`{input}` should be rejected, but parsed as `{}`",
                s.to_token_stream()
            ),
            Err(e) => assert_eq!(
                e.to_string(),
                ERR_PARSE_BOOL_EXPR,
                "wrong error for `{input}`"
            ),
        }
    }
}

#[test]
fn rejects_with_syntax_error() {
    for input in [
        quote!(),
        quote!(flag extra),
        quote!(a, b),
        quote!(true false),
        quote!(a &&),
    ] {
        let err = syn::parse2::<BoolExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_ne!(
            err.to_string(),
            ERR_PARSE_BOOL_EXPR,
            "`{input}` should fail in syn, not validate"
        );
    }
}

#[test]
fn rejection_converts_to_compile_error() {
    let err = syn::parse2::<BoolExpr>(quote!(1)).err().unwrap();
    let tokens = err.to_compile_error().to_string();
    assert!(tokens.contains("compile_error"));
    assert!(tokens.contains(ERR_PARSE_BOOL_EXPR));
}

#[test]
fn as_expr_is_the_identity_call() {
    let parsed = syn::parse2::<BoolExpr>(quote!(obj.enabled)).unwrap();
    let Expr::Call(ExprCall { func, args, .. }) = parsed.as_expr() else {
        panic!("expected Expr::Call, got {:?}", parsed.as_expr());
    };
    let want: Expr = syn::parse_quote!(::core::convert::identity::<bool>);
    assert_eq!(**func, want);
    assert_eq!(args.len(), 1);
}

#[test]
fn to_expr_matches_as_expr() {
    let parsed = syn::parse2::<BoolExpr>(quote!(obj.enabled)).unwrap();
    let borrowed = parsed.as_expr().clone();
    assert_eq!(borrowed, parsed.to_expr());
}

#[test]
fn to_tokens_emits_wrapped_expr() {
    for input in [quote!(flag), quote!(true)] {
        let parsed = syn::parse2::<BoolExpr>(input).unwrap();
        let reparsed: Expr = syn::parse2(parsed.to_token_stream()).unwrap();
        assert_eq!(&reparsed, parsed.as_expr());
    }
}

#[test]
fn interpolates_in_quote() {
    let parsed = syn::parse2::<BoolExpr>(quote!(obj.enabled)).unwrap();
    let out: Expr = syn::parse_quote! { ::my_crate::set(#parsed) };
    let want: Expr = syn::parse_quote! {
        ::my_crate::set(::core::convert::identity::<bool>(obj.enabled))
    };
    assert_eq!(out, want);
}
