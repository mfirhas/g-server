use super::list_f64_expr::ListF64Expr;
use proc_macro2::{Delimiter, Group, TokenTree};
use quote::{ToTokens, quote};
use syn::Expr;

// String input.

#[test]
fn list_f64_parses_array_as_items_from_str() {
    for (src, len) in [
        ("[]", 0),
        ("&[]", 0),
        ("[1.0, 2.5]", 2),
        ("&[1, -2, 3.5]", 3),
        ("&&[1.0]", 1),
        ("([1.0])", 1),
        ("[(1.0), -(2)]", 2),
    ] {
        let list = syn::parse_str::<ListF64Expr>(src).unwrap();
        assert!(
            matches!(list, ListF64Expr::Items(ref items) if items.len() == len),
            "input: {src}"
        );
    }
}

#[test]
fn list_f64_parses_value_as_expr_from_str() {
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
fn list_f64_emits_literals_with_suffix_from_str() {
    for (src, want) in [
        ("[]", quote!([])),
        ("[1.0, -2.5]", quote!([1.0_f64, -2.5_f64])),
        ("[1, -2]", quote!([1.0_f64, -2.0_f64])),
        ("[&1, &2.5]", quote!([1.0_f64, 2.5_f64])),
        (
            "[1.5f32, 2f32, 3u8, 0xFF]",
            quote!([1.5_f64, 2.0_f64, 3.0_f64, 255.0_f64]),
        ),
        ("[(1.0), -(5)]", quote!([1.0_f64, -5.0_f64])),
        ("[-(-1)]", quote!([1.0_f64])),
        ("[1.5f64, -2.5_f64]", quote!([1.5_f64, -2.5_f64])),
    ] {
        let got = syn::parse_str::<ListF64Expr>(src)
            .unwrap()
            .to_token_stream();
        let want = quote!(::std::vec::Vec::<f64>::from(#want));
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_f64_emits_collect_for_expr_from_str() {
    for (src, source) in [
        ("BOUNDS", quote!(::core::clone::Clone::clone(&(BOUNDS)))),
        ("c.v", quote!(::core::clone::Clone::clone(&(c.v)))),
        ("&c.v", quote!(&c.v)),
        ("g()", quote!(g())),
        ("c.all()", quote!(c.all())),
    ] {
        let got = syn::parse_str::<ListF64Expr>(src)
            .unwrap()
            .to_token_stream();
        let want = quote! {
            ::core::iter::IntoIterator::into_iter(#source)
                .map(|__v| ::core::convert::Into::<f64>::into(__v.clone()))
                .collect::<::std::vec::Vec<f64>>()
        };
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_f64_rejects_unsupported_list_from_str() {
    for src in [
        "1.0",
        "\"a\"",
        "a + b",
        "vec![1.0]",
        "(a, b)",
        "[1.0; 3]",
        "{ BOUNDS }",
        "&1",
        "-BOUNDS",
    ] {
        let err = syn::parse_str::<ListF64Expr>(src).err().unwrap();
        assert!(
            err.to_string().starts_with("expected an array,"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_f64_rejects_unsupported_item_from_str() {
    for src in [
        "[A]",
        "[c.x]",
        "[f()]",
        "[c.m()]",
        "[&A]",
        "[-A]",
        "[1.0, A]",
        "[a + b]",
        "[[1.0]]",
        "[{ 1.0 }]",
        "[f!()]",
        "[-(a + b)]",
    ] {
        let err = syn::parse_str::<ListF64Expr>(src).err().unwrap();
        assert!(
            err.to_string().starts_with("expected a number literal"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_f64_rejects_non_number_literal_item_from_str() {
    for src in ["[\"1.0\"]", "[true]", "['a']", "[-\"a\"]"] {
        assert!(syn::parse_str::<ListF64Expr>(src).is_err(), "input: {src}");
    }
}

#[test]
fn list_f64_rejects_out_of_range_item_from_str() {
    for src in ["[1e999]", "[-1e999]", "[1e39f32]"] {
        let err = syn::parse_str::<ListF64Expr>(src).err().unwrap();
        assert_eq!(err.to_string(), "number out of range", "input: {src}");
    }
}

#[test]
fn list_f64_parses_literal_array_elements_from_str() {
    for src in ["[1, -2.5, 3f32, -(4u8)]", "&[1, -2.5, 3f32, -(4u8)]"] {
        let list = syn::parse_str::<ListF64Expr>(src).unwrap();
        let ListF64Expr::Items(items) = list else {
            panic!("input: {src}");
        };
        let got: Vec<String> = items.iter().map(ToString::to_string).collect();
        assert_eq!(
            got,
            ["1.0_f64", "-2.5_f64", "3.0_f64", "-4.0_f64"],
            "input: {src}"
        );
    }
}

// Token input.

#[test]
fn list_f64_parses_array_as_items_from_tokens() {
    for (src, len) in [
        (quote!([]), 0),
        (quote!(&[]), 0),
        (quote!([1.0, 2.5]), 2),
        (quote!(&[1, -2, 3.5]), 3),
        (quote!(&&[1.0]), 1),
        (quote!(([1.0])), 1),
        (quote!([(1.0), -(2)]), 2),
    ] {
        let list = syn::parse2::<ListF64Expr>(src.clone()).unwrap();
        assert!(
            matches!(list, ListF64Expr::Items(ref items) if items.len() == len),
            "input: {src}"
        );
    }
}

#[test]
fn list_f64_parses_value_as_expr_from_tokens() {
    for src in [
        quote!(BOUNDS),
        quote!(crate::BOUNDS),
        quote!(c.v),
        quote!(g()),
        quote!(c.all()),
        quote!(&c.v),
    ] {
        let list = syn::parse2::<ListF64Expr>(src.clone()).unwrap();
        let want = src.to_string();
        assert!(
            matches!(list, ListF64Expr::Expr(ref e) if quote!(#e).to_string() == want),
            "input: {src}"
        );
    }
}

#[test]
fn list_f64_emits_literals_with_suffix_from_tokens() {
    for (src, want) in [
        (quote!([]), quote!([])),
        (quote!([1.0, -2.5]), quote!([1.0_f64, -2.5_f64])),
        (quote!([1, -2]), quote!([1.0_f64, -2.0_f64])),
        (quote!([&1, &2.5]), quote!([1.0_f64, 2.5_f64])),
        (
            quote!([1.5f32, 2f32, 3u8, 0xFF]),
            quote!([1.5_f64, 2.0_f64, 3.0_f64, 255.0_f64]),
        ),
        (quote!([(1.0), -(5)]), quote!([1.0_f64, -5.0_f64])),
        (quote!([-(-1)]), quote!([1.0_f64])),
        (quote!([1.5f64, -2.5_f64]), quote!([1.5_f64, -2.5_f64])),
    ] {
        let got = syn::parse2::<ListF64Expr>(src.clone())
            .unwrap()
            .to_token_stream();
        let want = quote!(::std::vec::Vec::<f64>::from(#want));
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_f64_emits_collect_for_expr_from_tokens() {
    for (src, source) in [
        (
            quote!(BOUNDS),
            quote!(::core::clone::Clone::clone(&(BOUNDS))),
        ),
        (quote!(c.v), quote!(::core::clone::Clone::clone(&(c.v)))),
        (quote!(&c.v), quote!(&c.v)),
        (quote!(g()), quote!(g())),
        (quote!(c.all()), quote!(c.all())),
    ] {
        let got = syn::parse2::<ListF64Expr>(src.clone())
            .unwrap()
            .to_token_stream();
        let want = quote! {
            ::core::iter::IntoIterator::into_iter(#source)
                .map(|__v| ::core::convert::Into::<f64>::into(__v.clone()))
                .collect::<::std::vec::Vec<f64>>()
        };
        assert_eq!(got.to_string(), want.to_string(), "input: {src}");
    }
}

#[test]
fn list_f64_rejects_unsupported_list_from_tokens() {
    for src in [
        quote!(1.0),
        quote!("a"),
        quote!(a + b),
        quote!(vec![1.0]),
        quote!((a, b)),
        quote!([1.0; 3]),
        quote!({ BOUNDS }),
        quote!(&1),
        quote!(-BOUNDS),
    ] {
        let err = syn::parse2::<ListF64Expr>(src.clone()).err().unwrap();
        assert!(
            err.to_string().starts_with("expected an array,"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_f64_rejects_unsupported_item_from_tokens() {
    for src in [
        quote!([A]),
        quote!([c.x]),
        quote!([f()]),
        quote!([c.m()]),
        quote!([&A]),
        quote!([-A]),
        quote!([1.0, A]),
        quote!([a + b]),
        quote!([[1.0]]),
        quote!([{ 1.0 }]),
        quote!([f!()]),
        quote!([-(a + b)]),
    ] {
        let err = syn::parse2::<ListF64Expr>(src.clone()).err().unwrap();
        assert!(
            err.to_string().starts_with("expected a number literal"),
            "input: {src}, got: {err}"
        );
    }
}

#[test]
fn list_f64_rejects_non_number_literal_item_from_tokens() {
    for src in [
        quote!(["1.0"]),
        quote!([true]),
        quote!(['a']),
        quote!([-"a"]),
    ] {
        assert!(
            syn::parse2::<ListF64Expr>(src.clone()).is_err(),
            "input: {src}"
        );
    }
}

#[test]
fn list_f64_rejects_out_of_range_item_from_tokens() {
    for src in [quote!([1e999]), quote!([-1e999]), quote!([1e39f32])] {
        let err = syn::parse2::<ListF64Expr>(src.clone()).err().unwrap();
        assert_eq!(err.to_string(), "number out of range", "input: {src}");
    }
}

#[test]
fn list_f64_parses_literal_array_elements_from_tokens() {
    for src in [
        quote!([1, -2.5, 3f32, -(4u8)]),
        quote!(&[1, -2.5, 3f32, -(4u8)]),
    ] {
        let list = syn::parse2::<ListF64Expr>(src.clone()).unwrap();
        let ListF64Expr::Items(items) = list else {
            panic!("input: {src}");
        };
        let got: Vec<String> = items.iter().map(ToString::to_string).collect();
        assert_eq!(
            got,
            ["1.0_f64", "-2.5_f64", "3.0_f64", "-4.0_f64"],
            "input: {src}"
        );
    }
}

/// `Expr::Group` is not unwrapped. It has no string form, so tokens only.
#[test]
fn list_f64_rejects_group() {
    for inner in [quote!(BOUNDS), quote!([1.0])] {
        let src = TokenTree::Group(Group::new(Delimiter::None, inner));
        let err = syn::parse2::<ListF64Expr>(src.into()).err().unwrap();
        assert!(
            err.to_string().starts_with("expected an array,"),
            "got: {err}"
        );
    }
}
