use super::request_id::{EXPECTED_ERR, RequestId};
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote_spanned}; // ToTokens provides `into_token_stream`
use syn::{
    Expr, ExprLit, ExprPath, Lit,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

#[test]
fn request_id_parses_uuid_v4() {
    for src in [
        "uuid_v4",
        "UUID_V4",
        "Uuid_V4",
        r#""uuid_v4""#,
        r#""UUID_v4""#,
        r#"" uuid_v4 ""#,
    ] {
        let parsed = syn::parse_str::<RequestId>(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(matches!(parsed, RequestId::UUIDv4(_)), "{src}");
    }
}

#[test]
fn request_id_parses_uuid_v7() {
    for src in [
        "uuid_v7",
        "UUID_V7",
        "Uuid_V7",
        r#""uuid_v7""#,
        r#""UUID_v7""#,
        r#"" uuid_v7 ""#,
    ] {
        let parsed = syn::parse_str::<RequestId>(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(matches!(parsed, RequestId::UUIDv7(_)), "{src}");
    }
}

#[test]
fn request_id_parses_custom() {
    for (src, inner) in [
        ("custom(generate)", "generate"),
        ("Custom(generate)", "generate"),
        ("CUSTOM(generate)", "generate"),
        ("custom(uuid_v4)", "uuid_v4"),
        ("custom(ids::v1::generate)", "ids::v1::generate"),
        ("custom(self::generate)", "self::generate"),
        ("custom(crate::ids::generate)", "crate::ids::generate"),
        ("custom(::ids::generate)", "::ids::generate"),
        ("custom(S::make)", "S::make"),
        ("custom(<S as T>::make)", "<S as T>::make"),
        ("custom(generic::<u8>)", "generic::<u8>"),
        ("custom(|| make())", "|| make()"),
        ("custom(config.generate)", "config.generate"),
        ("custom(factory())", "factory()"),
        ("custom(config.factory())", "config.factory()"),
    ] {
        let parsed = syn::parse_str::<RequestId>(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let RequestId::Custom(expr) = parsed else {
            panic!("{src}: expected custom");
        };
        let expected = syn::parse_str::<syn::Expr>(inner).unwrap();
        assert_eq!(
            expr.into_token_stream().to_string(),
            expected.into_token_stream().to_string(),
            "{src}"
        );
    }
}

#[test]
fn request_id_rejects_invalid_input() {
    for src in [
        // unknown or old names
        "uuidv4",
        "uuidv7",
        "uuid_v5",
        r#""uuidv4""#,
        r#""""#,
        // functions outside custom(..)
        "generate",
        "ids::generate",
        "self::uuid_v4",
        "generate()",
        "other(generate)",
        "ids::custom(generate)",
        "|| make()",
        // malformed custom
        "custom",
        "custom()",
        "custom(a, b)",
        r#""custom(generate)""#,
        // other expression kinds
        "4",
        "true",
        "&uuid_v4",
        "config.uuid_v4",
        "[uuid_v4]",
    ] {
        let err = syn::parse_str::<RequestId>(src).err();
        let err = err.unwrap_or_else(|| panic!("{src}: expected an error"));
        assert_eq!(err.to_string(), EXPECTED_ERR, "{src}");
    }
}

#[test]
fn request_id_rejects_empty_and_trailing_input() {
    for src in ["", "uuid_v4 uuid_v7", "custom(generate) extra"] {
        assert!(syn::parse_str::<RequestId>(src).is_err(), "{src}");
    }
}

#[test]
fn request_id_generates_tokens() {
    for (src, variant) in [
        ("uuid_v4", quote::quote!(UUIDv4)),
        (r#""uuid_v7""#, quote::quote!(UUIDv7)),
        (
            "custom(ids::generate)",
            quote::quote!(Custom(ids::generate)),
        ),
        ("custom(|| make())", quote::quote!(Custom(|| make()))),
    ] {
        let parsed = syn::parse_str::<RequestId>(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let expected = quote::quote! {
            ::g_server::__gen::http::config::request_id::RequestIdType::#variant
        };
        // Round-trip through syn so both sides print punctuation such as `||` the same way.
        let expected = syn::parse2::<syn::Expr>(expected)
            .unwrap()
            .into_token_stream();
        assert_eq!(
            parsed.into_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}
