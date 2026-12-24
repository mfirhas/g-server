use super::compression::Compression;
use proc_macro2::Span;
use quote::{ToTokens, quote};
use syn::{Expr, Ident};

#[test]
fn compression_bare_and_quoted_literals_emit_variant() {
    for (input, expected) in [
        ("deflate", "Deflate"),
        ("gzip", "Gzip"),
        ("brotli", "Brotli"),
        ("zstd", "Zstd"),
        ("all", "All"),
        ("GZIP", "Gzip"),
        ("Zstd", "Zstd"),
        (r#""deflate""#, "Deflate"),
        (r#""BrOtLi""#, "Brotli"),
        (r#""  all  ""#, "All"),
    ] {
        let parsed = syn::parse_str::<Compression>(input).unwrap();
        let variant = Ident::new(expected, Span::call_site());
        assert_eq!(
            parsed.to_token_stream().to_string(),
            quote!(::g_server::__gen::http::config::compression::Compression::#variant).to_string(),
            "input: {input}",
        );
    }
}

#[test]
fn compression_non_literals_resolve_at_runtime() {
    for input in [
        "name",
        "r#all",
        "config::GZIP",
        "::config::GZIP",
        "<Config as Defaults>::COMPRESSION",
        "self.compression",
        "pick()",
        "config.compression()",
        "&name",
        "&self.compression",
        "&&name",
    ] {
        let parsed = syn::parse_str::<Compression>(input).unwrap();
        let expr = syn::parse_str::<Expr>(input).unwrap();
        let output = parsed.to_token_stream().to_string();
        let prefix =
            quote!(match ::core::convert::AsRef::<str>::as_ref(&(#expr)).trim()).to_string();
        assert!(
            output.starts_with(&prefix),
            "input: {input}, output: {output}"
        );
        for arm in ["Deflate", "Gzip", "Brotli", "Zstd", "All"] {
            let arm = Ident::new(arm, Span::call_site());
            let arm = quote!(=> ::g_server::__gen::http::config::compression::Compression::#arm)
                .to_string();
            assert!(output.contains(&arm), "input: {input}, missing: {arm}");
        }
        assert!(output.contains(":: core :: panic !"), "input: {input}");
    }
}

#[test]
fn compression_unknown_string_is_rejected() {
    for input in [r#""br""#, r#""lz4""#, r#""""#, r#""g zip""#, r#"&"lz4""#] {
        let error = syn::parse_str::<Compression>(input).err().expect(input);
        assert_eq!(
            error.to_string(),
            "invalid compression, expected: deflate, gzip, brotli, zstd, or all",
            "input: {input}",
        );
    }
}

#[test]
fn compression_unsupported_expression_is_rejected() {
    for input in [
        "1",
        "true",
        "'a'",
        r#"b"gzip""#,
        "a + b",
        "[gzip]",
        "(gzip)",
        "{ gzip }",
        "gzip!()",
        "-1",
    ] {
        let error = syn::parse_str::<Compression>(input).err().expect(input);
        assert_eq!(
            error.to_string(),
            "invalid compression, expected: deflate, gzip, brotli, zstd, all, \
             a string literal, path, field, function call, method call, or reference",
            "input: {input}",
        );
    }
}
