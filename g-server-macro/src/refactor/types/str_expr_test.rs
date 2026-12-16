use super::str_expr::ERR_PARSE_STR_EXPR;
use crate::refactor::types::str_expr::StrExpr;
use quote::{ToTokens, quote};
use syn::{Expr, ExprCall};

#[test]
fn accepts_and_wraps() {
    let inputs = [
        // string literals
        quote!("hello"),
        quote!(""),
        quote!(r#"raw "quoted""#),
        // paths: variables, consts, statics
        quote!(name),
        quote!(NAME),
        quote!(config::NAME),
        quote!(crate::config::NAME),
        quote!(::my_crate::NAME),
        quote!(Self::NAME),
        quote!(<T as Trait>::NAME),
        // field access
        quote!(obj.field_str),
        quote!(self.name),
        quote!(CONFIG.inner.label),
        quote!(tuple.0),
        // method calls
        quote!(obj.return_str()),
        quote!(a.b().c()),
        quote!(obj.get(1)),
        quote!(x.unwrap_or("default")),
        quote!(iter.collect::<String>()),
        // mixed chains
        quote!(obj.get().name),
        quote!(CONFIG.inner.label.as_str()),
        // references
        quote!(&name),
        quote!(&&name),
        quote!(&mut name),
        quote!(&obj.field),
        quote!(&"hello"),
        // parentheses
        quote!((name)),
        quote!((name)),
        quote!((obj.field)),
        quote!(&(obj.method())),
        quote!((&name)),
    ];

    for input in inputs {
        let expected: Expr = syn::parse_quote!(::std::string::ToString::to_string(&(#input)));
        let got = syn::parse2::<StrExpr>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(
            got.as_expr(),
            &expected,
            "wrong expansion for `{input}`: got `{}`, expected `{}`",
            got.as_expr().to_token_stream().to_string(),
            expected.to_token_stream().to_string()
        );
    }
}

#[test]
fn rejects_with_validate_error() {
    let inputs = [
        // non-string literals
        quote!(42),
        quote!(3.5),
        quote!(true),
        quote!('c'),
        quote!(b"bytes"),
        // free function calls
        quote!(get_name()),
        quote!(String::from("x")),
        // other expressions
        quote!(a + b),
        quote!(arr[0]),
        quote!(format!("{}", x)),
        quote!(if a { b } else { c }),
        quote!({ name }),
        quote!(|| name),
        quote!(x as String),
        quote!(unsafe { NAME }),
        quote!(*name),
        quote!(name?),
        // tuples
        quote!((name,)),
        quote!((a, b)),
        quote!(()),
        // invalid expressions behind references and parens
        quote!(&(a + b)),
        quote!((42)),
        quote!(&&get_name()),
    ];

    for input in inputs {
        match syn::parse2::<StrExpr>(input.clone()) {
            Ok(s) => panic!(
                "`{input}` should be rejected, but parsed as `{}`",
                s.to_token_stream()
            ),
            Err(e) => assert_eq!(
                e.to_string(),
                ERR_PARSE_STR_EXPR,
                "wrong error for `{input}`"
            ),
        }
    }
}

#[test]
fn rejects_with_syntax_error() {
    for input in [quote!(), quote!(name extra), quote!(a, b)] {
        let err = syn::parse2::<StrExpr>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should be rejected"));
        assert_ne!(
            err.to_string(),
            ERR_PARSE_STR_EXPR,
            "`{input}` should fail in syn, not validate"
        );
    }
}

#[test]
fn rejection_converts_to_compile_error() {
    let err = syn::parse2::<StrExpr>(quote!(&(a + b))).err().unwrap();
    let tokens = err.to_compile_error().to_string();
    assert!(tokens.contains("compile_error"));
    assert!(tokens.contains(ERR_PARSE_STR_EXPR));
}

#[test]
fn as_expr_is_the_to_string_call() {
    let parsed = syn::parse2::<StrExpr>(quote!(obj.name)).unwrap();
    let Expr::Call(ExprCall { func, args, .. }) = parsed.as_expr() else {
        panic!("expected Expr::Call, got {:?}", parsed.as_expr());
    };
    let want: Expr = syn::parse_quote!(::std::string::ToString::to_string);
    assert_eq!(**func, want);
    assert_eq!(args.len(), 1);
    assert!(matches!(args[0], Expr::Reference(_)));
}

#[test]
fn to_expr_matches_as_expr() {
    let parsed = syn::parse2::<StrExpr>(quote!(obj.name)).unwrap();
    let borrowed = parsed.as_expr().clone();
    assert_eq!(borrowed, parsed.to_expr());
}

#[test]
fn to_tokens_emits_wrapped_expr() {
    let parsed = syn::parse2::<StrExpr>(quote!(name)).unwrap();
    let reparsed: Expr = syn::parse2(parsed.to_token_stream()).unwrap();
    assert_eq!(&reparsed, parsed.as_expr());
}

#[test]
fn interpolates_in_quote() {
    let parsed = syn::parse2::<StrExpr>(quote!(obj.name)).unwrap();
    let out: Expr = syn::parse_quote! { ::my_crate::new(#parsed) };
    let want: Expr = syn::parse_quote! {
        ::my_crate::new(::std::string::ToString::to_string(&(obj.name)))
    };
    assert_eq!(out, want);
}

#[test]
fn parse_str_entry_point() {
    assert!(syn::parse_str::<StrExpr>("CONFIG.inner.label").is_ok());
    assert!(syn::parse_str::<StrExpr>("a + b").is_err());
}

#[test]
fn parses_string_literal() {
    let se: StrExpr = syn::parse2(quote!("hello")).unwrap();
    assert_eq!(se.as_lit(), Some("hello"));
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& (\"hello\"))"
    );
}

#[test]
fn parses_empty_string_literal() {
    let se: StrExpr = syn::parse2(quote!("")).unwrap();
    assert_eq!(se.as_lit(), Some(""));
}

#[test]
fn parses_raw_string_literal() {
    let se: StrExpr = syn::parse2(quote!(r#"hello "world""#)).unwrap();
    assert_eq!(se.as_lit(), Some("hello \"world\""));
}

#[test]
fn parses_path() {
    let se: StrExpr = syn::parse2(quote!(NAME)).unwrap();
    assert_eq!(se.as_lit(), None);
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& (NAME))"
    );
}

#[test]
fn parses_qualified_path() {
    let se: StrExpr = syn::parse2(quote!(config::NAME)).unwrap();
    assert_eq!(se.as_lit(), None);
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& (config :: NAME))"
    );
}

#[test]
fn parses_field_access() {
    let se: StrExpr = syn::parse2(quote!(obj.field_str)).unwrap();
    assert_eq!(se.as_lit(), None);
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& (obj . field_str))"
    );
}

#[test]
fn parses_method_call() {
    let se: StrExpr = syn::parse2(quote!(obj.return_str())).unwrap();
    assert_eq!(se.as_lit(), None);
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& (obj . return_str ()))"
    );
}

#[test]
fn parses_reference_to_literal_is_not_lit() {
    let se: StrExpr = syn::parse2(quote!(&"hello")).unwrap();
    assert_eq!(se.as_lit(), None);
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& (& \"hello\"))"
    );
}

#[test]
fn parses_paren_literal_is_not_lit() {
    let se: StrExpr = syn::parse2(quote!(("hello"))).unwrap();
    assert_eq!(se.as_lit(), Some("hello"));
    assert_eq!(
        quote!(#se).to_string(),
        ":: std :: string :: ToString :: to_string (& ((\"hello\")))"
    );
}

#[test]
fn rejects_integer_literal() {
    assert!(syn::parse2::<StrExpr>(quote!(42)).is_err());
}

#[test]
fn rejects_bool_literal() {
    assert!(syn::parse2::<StrExpr>(quote!(true)).is_err());
}

#[test]
fn rejects_binary_op() {
    assert!(syn::parse2::<StrExpr>(quote!(a + b)).is_err());
}

#[test]
fn rejects_call() {
    assert!(syn::parse2::<StrExpr>(quote!(foo())).is_err());
}
