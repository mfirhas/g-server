use super::list_f64_expr::ListF64Expr;
use quote::{ToTokens, quote};
use syn::Expr;

#[test]
fn list_f64_parses_array_as_items() {
    for (src, len) in [
        ("[]", 0),
        ("&[]", 0),
        ("[1.0, 2.5]", 2),
        ("&[1, -2, 3.5]", 3),
        ("&&[1.0]", 1),
        ("[A, c.x, f(), c.m(), &A, -A]", 6),
    ] {
        let list = syn::parse_str::<ListF64Expr>(src).unwrap();
        assert!(
            matches!(list, ListF64Expr::Items(ref items) if items.len() == len),
            "input: {src}"
        );
    }
}

#[test]
fn list_f64_parses_value_as_expr() {
    for src in ["BOUNDS", "crate::BOUNDS", "c.v", "g()", "c.all()", "&c.v"] {
        let list = syn::parse_str::<ListF64Expr>(src).unwrap();
        let want: Expr = syn::parse_str(src).unwrap();
        let want = quote!(#want).to_string();
        assert!(
            matches!(list, ListF64Expr::Expr(ref e) if quote!(#e).to_string() == want),
            "input: {src}"
        );
    }
}

#[test]
fn list_f64_emits_literals() {
    for (src, want) in [
        ("[]", quote!([])),
        ("[1.0, -2.5]", quote!([1.0, -2.5])),
        ("[1, -2]", quote!([1.0_f64, -2.0_f64])),
        ("[&1, &2.5]", quote!([1.0_f64, 2.5])),
    ] {
        let got = syn::parse_str::<ListF64Expr>(src)
            .unwrap()
            .to_token_stream();
        let want = quote!(::std::vec::Vec::<f64>::from(#want));
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_f64_emits_borrow_for_non_literal_items() {
    let got = syn::parse_str::<ListF64Expr>("[1.0, &A, -B]")
        .unwrap()
        .to_token_stream();
    let want = quote!(::std::vec::Vec::<f64>::from([
        1.0,
        *::core::borrow::Borrow::<f64>::borrow(&(A)),
        *::core::borrow::Borrow::<f64>::borrow(&(-B))
    ]));
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn list_f64_emits_collect_for_expr() {
    let got = syn::parse_str::<ListF64Expr>("&c.v")
        .unwrap()
        .to_token_stream();
    let want = quote! {
        ::core::iter::IntoIterator::into_iter(&c.v)
            .map(|__v| *::core::borrow::Borrow::<f64>::borrow(&__v))
            .collect::<::std::vec::Vec<f64>>()
    };
    assert_eq!(got.to_string(), want.to_string());
}

#[test]
fn list_f64_rejects_unsupported_list() {
    for src in [
        "1.0",
        "\"a\"",
        "a + b",
        "vec![1.0]",
        "(a, b)",
        "[1.0; 3]",
        "{ BOUNDS }",
        "&1",
    ] {
        let err = syn::parse_str::<ListF64Expr>(src).err().unwrap();
        assert!(
            err.to_string().starts_with("expected an array,"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_f64_rejects_unsupported_item() {
    for src in [
        "[a + b]",
        "[[1.0]]",
        "[(1.0)]",
        "[{ 1.0 }]",
        "[f!()]",
        "[-(a + b)]",
    ] {
        let err = syn::parse_str::<ListF64Expr>(src).err().unwrap();
        assert!(
            err.to_string().starts_with("expected a number,"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_f64_rejects_non_number_literal_item() {
    for src in ["[\"1.0\"]", "[true]", "['a']", "[-\"a\"]"] {
        assert!(syn::parse_str::<ListF64Expr>(src).is_err(), "input: {src}");
    }
}
