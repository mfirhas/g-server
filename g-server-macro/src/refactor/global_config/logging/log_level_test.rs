use quote::{ToTokens, quote};
use syn::{
    Expr,
    parse::{ParseStream, Parser},
};

use super::log_level::LogLevel;

#[test]
fn bare_ident_resolves_to_variant() {
    let cases = [
        (
            "error",
            quote!(::g_server::__gen::config::logging::LogLevel::Error),
        ),
        (
            "Warn",
            quote!(::g_server::__gen::config::logging::LogLevel::Warn),
        ),
        (
            "INFO",
            quote!(::g_server::__gen::config::logging::LogLevel::Info),
        ),
        (
            "debug",
            quote!(::g_server::__gen::config::logging::LogLevel::Debug),
        ),
        (
            "Trace",
            quote!(::g_server::__gen::config::logging::LogLevel::Trace),
        ),
    ];
    for (src, expected) in cases {
        let level: LogLevel = syn::parse_str(src).unwrap();
        assert_eq!(
            level.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn quoted_literal_resolves_to_variant() {
    let cases = [
        (
            "\"error\"",
            quote!(::g_server::__gen::config::logging::LogLevel::Error),
        ),
        (
            "\"Warn\"",
            quote!(::g_server::__gen::config::logging::LogLevel::Warn),
        ),
        (
            "\"INFO\"",
            quote!(::g_server::__gen::config::logging::LogLevel::Info),
        ),
        (
            "\"  debug \"",
            quote!(::g_server::__gen::config::logging::LogLevel::Debug),
        ),
        (
            "\"Trace\"",
            quote!(::g_server::__gen::config::logging::LogLevel::Trace),
        ),
    ];
    for (src, expected) in cases {
        let level: LogLevel = syn::parse_str(src).unwrap();
        assert_eq!(
            level.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[cfg(test)]
fn expand(src: &str) -> String {
    syn::parse_str::<LogLevel>(src)
        .unwrap()
        .to_token_stream()
        .to_string()
}

#[test]
fn non_level_bare_ident_is_deferred_to_runtime() {
    for src in ["verbose", "warning", "off", "level"] {
        let lvl = syn::parse_str::<LogLevel>(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(matches!(lvl.as_expr(), Expr::Path(_)), "{src}");
        let out = expand(src);
        assert!(out.contains("as_ref"), "{src}");
        assert!(out.contains("invalid log level"), "{src}");
    }
}

#[test]
fn bare_level_ident_becomes_literal() {
    for (src, variant) in [("info", "Info"), ("Warn", "Warn"), ("ERROR", "Error")] {
        let lvl = syn::parse_str::<LogLevel>(src).unwrap();
        assert!(matches!(lvl.as_expr(), Expr::Lit(_)), "{src}");
        let out = expand(src);
        assert!(out.ends_with(variant), "{src}: {out}");
        assert!(!out.contains("as_ref"), "{src}");
    }
}

#[test]
fn invalid_quoted_literal_is_rejected() {
    for src in [r#""verbose""#, r#""warning""#, r#""""#] {
        let err = syn::parse_str::<LogLevel>(src).err().unwrap();
        assert!(err.to_string().contains("invalid log level"), "{src}");
    }
}

#[test]
fn multi_segment_path_is_deferred_to_runtime() {
    let lvl = syn::parse_str::<LogLevel>("cfg::LEVEL").unwrap();
    assert!(matches!(lvl.as_expr(), Expr::Path(_)));
}

#[test]
fn invalid_quoted_literal_is_rejected_2() {
    for src in ["\"verbose\"", "\"\"", "\"in fo\""] {
        let err = syn::parse_str::<LogLevel>(src).err().unwrap();
        assert!(err.to_string().contains("invalid log level"), "{src}");
    }
}

#[test]
fn non_literal_expressions_are_resolved_at_runtime() {
    let cases = [
        ("config::LEVEL", quote!(config::LEVEL)),
        ("cfg.level", quote!(cfg.level)),
        ("get_level()", quote!(get_level())),
        ("cfg.level()", quote!(cfg.level())),
        ("&level", quote!(&level)),
        // starts with a level name but is not a lone identifier
        ("info.x", quote!(info.x)),
        ("info()", quote!(info())),
        ("info::LEVEL", quote!(info::LEVEL)),
    ];
    for (src, expr) in cases {
        let level: LogLevel = syn::parse_str(src).unwrap();
        let out = level.to_token_stream().to_string();
        assert!(out.starts_with("match"), "{src}");
        assert!(out.contains("eq_ignore_ascii_case"), "{src}");
        assert_eq!(out.matches(&expr.to_string()).count(), 1, "{src}");
    }
}

#[test]
fn trailing_tokens_are_rejected() {
    assert!(syn::parse_str::<LogLevel>("info extra").is_err());
    assert!(syn::parse_str::<LogLevel>("").is_err());
}

#[test]
fn parsing_stops_before_a_comma() {
    let parser = |input: ParseStream| -> syn::Result<(LogLevel, LogLevel)> {
        let a: LogLevel = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let b: LogLevel = input.parse()?;
        Ok((a, b))
    };
    let (a, b) = parser.parse_str("info, cfg.level").unwrap();
    assert_eq!(
        a.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::logging::LogLevel::Info).to_string()
    );
    assert!(b.to_token_stream().to_string().starts_with("match"));
}
