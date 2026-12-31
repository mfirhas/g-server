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
        // function calls
        quote!(foo()),
        quote!(anu::foo()),
        quote!(crate::config::is_enabled()),
        quote!(<T as Trait>::is_enabled()),
        quote!(Option::is_some(&x)),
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
fn accepts_and_strips_references() {
    // (input, expression expected inside `identity::<bool>`)
    for (input, inner) in [
        (quote!(&flag), quote!(flag)),
        (quote!(&&flag), quote!(flag)),
        (quote!(&mut flag), quote!(flag)),
        (quote!(&config::FLAG), quote!(config::FLAG)),
        (quote!(&obj.enabled), quote!(obj.enabled)),
        (quote!(&foo()), quote!(foo())),
        (quote!(&obj.is_enabled()), quote!(obj.is_enabled())),
        (quote!(&true), quote!(true)),
        (quote!((&flag)), quote!((flag))),
        (quote!(&(flag)), quote!((flag))),
        (quote!(&(&flag)), quote!((flag))),
        // only outer references are stripped, not those in arguments
        (quote!(&Option::is_some(&x)), quote!(Option::is_some(&x))),
    ] {
        let parsed = syn::parse2::<BoolExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        let want: Expr = syn::parse_quote!(::core::convert::identity::<bool>(#inner));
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
        // invalid expressions behind references
        quote!(&1),
        quote!(&"true"),
        quote!(&!flag),
        quote!(&(a && b)),
        quote!(&arr[0]),
        quote!(&{ flag }),
        quote!((&1)),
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

// test literal values
//

#[test]
fn parses_literal_true() {
    let be: BoolExpr = syn::parse2(quote!(true)).unwrap();
    assert_eq!(be.get_lit(), Some(true));
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (true)"
    );
}

#[test]
fn parses_literal_false() {
    let be: BoolExpr = syn::parse2(quote!(false)).unwrap();
    assert_eq!(be.get_lit(), Some(false));
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (false)"
    );
}

#[test]
fn parses_path() {
    let be: BoolExpr = syn::parse2(quote!(FLAG)).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (FLAG)"
    );
}

#[test]
fn parses_qualified_path() {
    let be: BoolExpr = syn::parse2(quote!(config::FLAG)).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (config :: FLAG)"
    );
}

#[test]
fn parses_field_access() {
    let be: BoolExpr = syn::parse2(quote!(obj.enabled)).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (obj . enabled)"
    );
}

#[test]
fn parses_method_call() {
    let be: BoolExpr = syn::parse2(quote!(obj.is_enabled())).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (obj . is_enabled ())"
    );
}

#[test]
fn parses_chained_method_call() {
    let be: BoolExpr = syn::parse2(quote!(a.b().c())).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (a . b () . c ())"
    );
}

#[test]
fn parses_function_call() {
    let be: BoolExpr = syn::parse2(quote!(is_enabled())).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > (is_enabled ())"
    );
}

#[test]
fn parses_reference_literal_is_lit() {
    for (input, lit) in [(quote!(&true), true), (quote!(&&false), false)] {
        let be: BoolExpr = syn::parse2(input.clone()).unwrap();
        assert_eq!(be.get_lit(), Some(lit), "input: {input}");
    }
}

#[test]
fn parses_paren_reference_literal_is_not_lit() {
    let be: BoolExpr = syn::parse2(quote!((&true))).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > ((true))"
    );
}

#[test]
fn parses_paren_literal_true_is_not_lit() {
    let be: BoolExpr = syn::parse2(quote!((true))).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > ((true))"
    );
}

#[test]
fn parses_paren_path() {
    let be: BoolExpr = syn::parse2(quote!((FLAG))).unwrap();
    assert_eq!(be.get_lit(), None);
    assert_eq!(
        quote!(#be).to_string(),
        ":: core :: convert :: identity :: < bool > ((FLAG))"
    );
}

#[test]
fn rejects_integer_literal() {
    assert!(syn::parse2::<BoolExpr>(quote!(1)).is_err());
}

#[test]
fn rejects_string_literal() {
    assert!(syn::parse2::<BoolExpr>(quote!("true")).is_err());
}

#[test]
fn rejects_binary_op() {
    assert!(syn::parse2::<BoolExpr>(quote!(a && b)).is_err());
}

#[test]
fn rejects_unary_not() {
    assert!(syn::parse2::<BoolExpr>(quote!(!FLAG)).is_err());
}
