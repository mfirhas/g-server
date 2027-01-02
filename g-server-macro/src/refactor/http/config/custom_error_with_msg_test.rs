use super::custom_error_with_msg::CustomErrorWithMsg;
use proc_macro2::Ident;
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, parenthesized,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

#[test]
fn keywords_map_to_methods() {
    for (keyword, method) in [
        ("json", "into_axum_json"),
        ("text", "into_axum_string"),
        ("string", "into_axum_string"),
        ("html", "into_axum_html"),
        ("JSON", "into_axum_json"),
        ("Text", "into_axum_string"),
        ("StRiNg", "into_axum_string"),
        ("HTML", "into_axum_html"),
    ] {
        let parsed: CustomErrorWithMsg = syn::parse_str(&format!("{keyword}(body)")).unwrap();
        let method = quote::format_ident!("{method}");
        let expected = quote!(
            |err: &str| (::core::convert::Into::<::g_server::http::Response<_>>::into(body))
                .err_msg(err)
                .#method()
        );

        assert_eq!(
            ToTokens::to_token_stream(&parsed).to_string(),
            expected.to_string(),
            "{keyword}"
        );
    }
}

#[test]
fn accepts_complex_expressions() {
    for source in [
        r#""hello""#,
        "User { id: 1 }",
        "build(a, b)",
        "self.page.render()",
        r#"format!("{}, {}", a, b)"#,
        "if ok { a } else { b }",
        "{ let x = 1; x }",
        "Body::new(err)",
    ] {
        let parsed: CustomErrorWithMsg = syn::parse_str(&format!("json({source})")).unwrap();
        let expr: Expr = syn::parse_str(source).unwrap();
        let expected = quote!(
            |err: &str| (::core::convert::Into::<::g_server::http::Response<_>>::into(#expr))
                .err_msg(err)
                .into_axum_json()
        );

        assert_eq!(
            ToTokens::to_token_stream(&parsed).to_string(),
            expected.to_string(),
            "{source}"
        );
    }
}

#[test]
fn rejects_unknown_keyword() {
    // `.err().unwrap()` because `unwrap_err()` needs `CustomError: Debug`
    let error = syn::parse_str::<CustomErrorWithMsg>("yaml(body)")
        .err()
        .unwrap();

    assert_eq!(
        error.to_string(),
        "expected `json`, `text`, `string`, or `html` (any case)"
    );
}

#[test]
fn rejects_malformed_input() {
    for input in [
        "",
        "json",
        "json()",
        "json body",
        "json[body]",
        "json{body}",
        "json(a, b)",
        "json(a b)",
        "json(body) extra",
        "(body)",
    ] {
        assert!(
            syn::parse_str::<CustomErrorWithMsg>(input).is_err(),
            "{input}"
        );
    }
}
