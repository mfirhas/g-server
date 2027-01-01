use super::list_string_expr::ListStringExpr;
use quote::{ToTokens, quote};

#[test]
fn list_string_parses_array_as_items_from_str() {
    for (src, len) in [
        ("[]", 0),
        ("&[]", 0),
        ("[\"a\", \"b\", \"c\"]", 3),
        ("&[\"a\"]", 1),
        ("([r\"a\", (\"b\")])", 2),
    ] {
        let list = syn::parse_str::<ListStringExpr>(src).unwrap();
        assert!(
            matches!(list, ListStringExpr::Items(ref items) if items.len() == len),
            "input: {src}"
        );
    }
}

#[test]
fn list_string_parses_value_as_expr_from_str() {
    for src in ["NAMES", "crate::NAMES", "c.v", "g()", "c.all()", "&c.v"] {
        let list = syn::parse_str::<ListStringExpr>(src).unwrap();
        assert!(matches!(list, ListStringExpr::Expr(_)), "input: {src}");
    }
}

#[test]
fn list_string_emits_items_from_str() {
    let src = "&[\"a\", \"b\"]";
    let got = syn::parse_str::<ListStringExpr>(src)
        .unwrap()
        .to_token_stream();
    let want = quote!(::std::vec::Vec::<::std::string::String>::from([
        ::std::string::String::from("a"),
        ::std::string::String::from("b")
    ]));
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn list_string_emits_collect_for_expr_from_str() {
    // `rustfmt` collapses literal double parentheses inside `quote!`.
    let parenthesized = quote!((NAMES));
    for (src, source) in [
        ("c.v", quote!(::core::clone::Clone::clone(&(c.v)))),
        (
            "(NAMES)",
            quote!(::core::clone::Clone::clone(&(#parenthesized))),
        ),
        ("&c.v", quote!(&c.v)),
        ("g()", quote!(g())),
    ] {
        let got = syn::parse_str::<ListStringExpr>(src)
            .unwrap()
            .to_token_stream();
        let want = quote! {
            ::core::iter::IntoIterator::into_iter(#source)
                .map(|__v| ::std::string::String::from(
                    ::core::convert::AsRef::<str>::as_ref(&__v),
                ))
                .collect::<::std::vec::Vec<::std::string::String>>()
        };
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_string_rejects_unsupported_list_from_str() {
    for src in ["\"a\"", "1", "a + b", "vec![\"a\"]", "(a, b)", "[\"a\"; 3]"] {
        let err = syn::parse_str::<ListStringExpr>(src).err().unwrap();
        assert!(
            err.to_string().starts_with("expected an array,"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_string_rejects_unsupported_item_from_str() {
    for src in [
        "[A]",
        "[c.x]",
        "[f()]",
        "[c.m()]",
        "[1]",
        "[true]",
        "['a']",
        "[b\"a\"]",
        "[[\"a\"]]",
        "[\"a\", B]",
    ] {
        let err = syn::parse_str::<ListStringExpr>(src).err().unwrap();
        assert_eq!(err.to_string(), "expected a string literal", "input: {src}");
    }
}

#[test]
fn list_string_parses_array_as_items_from_tokens() {
    for (src, len) in [
        (quote!([]), 0),
        (quote!(&[]), 0),
        (quote!(["a", "b", "c"]), 3),
        (quote!(&["a"]), 1),
        (quote!(([r"a", ("b")])), 2),
    ] {
        let list = syn::parse2::<ListStringExpr>(src.clone()).unwrap();
        assert!(
            matches!(list, ListStringExpr::Items(ref items) if items.len() == len),
            "input: {src}"
        );
    }
}

#[test]
fn list_string_parses_value_as_expr_from_tokens() {
    for src in [
        quote!(NAMES),
        quote!(crate::NAMES),
        quote!(c.v),
        quote!(g()),
        quote!(c.all()),
        quote!(&c.v),
    ] {
        let list = syn::parse2::<ListStringExpr>(src.clone()).unwrap();
        assert!(matches!(list, ListStringExpr::Expr(_)), "input: {src}");
    }
}

#[test]
fn list_string_emits_items_from_tokens() {
    let src = quote!(&["a", "b"]);
    let got = syn::parse2::<ListStringExpr>(src.clone())
        .unwrap()
        .to_token_stream();
    let want = quote!(::std::vec::Vec::<::std::string::String>::from([
        ::std::string::String::from("a"),
        ::std::string::String::from("b")
    ]));
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn list_string_emits_collect_for_expr_from_tokens() {
    // `rustfmt` collapses literal double parentheses inside `quote!`.
    let parenthesized = quote!((NAMES));
    for (src, source) in [
        (quote!(c.v), quote!(::core::clone::Clone::clone(&(c.v)))),
        (
            quote!((NAMES)),
            quote!(::core::clone::Clone::clone(&(#parenthesized))),
        ),
        (quote!(&c.v), quote!(&c.v)),
        (quote!(g()), quote!(g())),
    ] {
        let got = syn::parse2::<ListStringExpr>(src.clone())
            .unwrap()
            .to_token_stream();
        let want = quote! {
            ::core::iter::IntoIterator::into_iter(#source)
                .map(|__v| ::std::string::String::from(
                    ::core::convert::AsRef::<str>::as_ref(&__v),
                ))
                .collect::<::std::vec::Vec<::std::string::String>>()
        };
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_string_rejects_unsupported_list_from_tokens() {
    for src in [
        quote!("a"),
        quote!(1),
        quote!(a + b),
        quote!(vec!["a"]),
        quote!((a, b)),
        quote!(["a"; 3]),
    ] {
        let err = syn::parse2::<ListStringExpr>(src.clone()).err().unwrap();
        assert!(
            err.to_string().starts_with("expected an array,"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_string_rejects_unsupported_item_from_tokens() {
    for src in [
        quote!([A]),
        quote!([c.x]),
        quote!([f()]),
        quote!([c.m()]),
        quote!([1]),
        quote!([true]),
        quote!(['a']),
        quote!([b"a"]),
        quote!([["a"]]),
        quote!(["a", B]),
    ] {
        let err = syn::parse2::<ListStringExpr>(src.clone()).err().unwrap();
        assert_eq!(err.to_string(), "expected a string literal", "input: {src}");
    }
}

#[test]
fn list_string_rejects_invalid_expr_from_str() {
    for src in ["", "+", "a +", ",", "=> a", "struct"] {
        // The error must be the one from `syn`, returned by `input.parse()?`.
        let want = syn::parse_str::<syn::Expr>(src).err().unwrap();
        let err = syn::parse_str::<ListStringExpr>(src).err().unwrap();
        assert_eq!(err.to_string(), want.to_string(), "input: {src}");
    }
}
