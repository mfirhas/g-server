use quote::{ToTokens, quote};
use syn::{
    Expr,
    parse::{ParseStream, Parser},
};

use super::log_time_offset::LogTimeOffset;

// ---- literal: "utc" ----

#[test]
fn literal_resolves_to_variant() {
    let cases = [
        (
            "\"utc\"",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::UTC),
        ),
        (
            "\"UTC\"",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::UTC),
        ),
        (
            "\"local\"",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::Local),
        ),
        (
            "\"Local\"",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::Local),
        ),
        (
            "\"  local \"",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::Local),
        ),
    ];
    for (src, expected) in cases {
        let offset: LogTimeOffset = syn::parse_str(src).unwrap();
        assert_eq!(
            offset.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn invalid_literal_is_rejected() {
    for src in ["\"gmt\"", "\"\"", "\"ut c\"", "\"+07:00\""] {
        let err = syn::parse_str::<LogTimeOffset>(src).err().unwrap();
        assert!(err.to_string().contains("invalid log time offset"), "{src}");
    }
}

// ---- literal without double-quotes: utc ----

#[test]
fn bare_ident_resolves_to_variant() {
    let cases = [
        (
            "utc",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::UTC),
        ),
        (
            "UTC",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::UTC),
        ),
        (
            "Utc",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::UTC),
        ),
        (
            "local",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::Local),
        ),
        (
            "Local",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::Local),
        ),
        (
            "LOCAL",
            quote!(::g_server::__gen::config::logging::LogTimeOffset::Local),
        ),
    ];
    for (src, expected) in cases {
        let offset: LogTimeOffset = syn::parse_str(src).unwrap();
        assert_eq!(
            offset.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn non_offset_bare_ident_is_kept_as_expression() {
    // A lone identifier that is not a time offset (including other config values like
    // `json` or `info`) is treated as a variable/const: parsing succeeds and it is
    // validated at runtime, not rewritten to a string literal.
    for src in ["gmt", "info", "json", "stdout", "offset", "time"] {
        let parsed = syn::parse_str::<LogTimeOffset>(src)
            .unwrap_or_else(|e| panic!("{src} should parse as an expression: {e}"));

        match parsed.as_expr() {
            Expr::Path(p) => assert!(p.path.is_ident(src), "{src}"),
            _ => panic!("{src}: expected path expression"),
        }

        // Emitted code defers the check to runtime instead of naming a variant directly.
        let tokens = parsed.to_token_stream().to_string();
        assert!(tokens.contains("match"), "{src}: {tokens}");
        assert!(
            tokens.contains("invalid log time offset"),
            "{src}: {tokens}"
        );
    }
}

#[test]
fn invalid_quoted_literal_is_rejected() {
    // Quoted strings are still validated at parse time.
    for src in ["\"gmt\"", "\"utc+7\"", "\"\""] {
        let err = syn::parse_str::<LogTimeOffset>(src).err().unwrap();
        assert!(
            err.to_string()
                .contains("invalid log time offset, expected"),
            "{src}"
        );
    }
}

#[test]
fn bare_and_quoted_produce_identical_tokens() {
    let bare: LogTimeOffset = syn::parse_str("local").unwrap();
    let quoted: LogTimeOffset = syn::parse_str("\"local\"").unwrap();
    assert_eq!(
        bare.to_token_stream().to_string(),
        quoted.to_token_stream().to_string()
    );
}

// ---- path ----

#[test]
fn path_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("config::OFFSET").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(config::OFFSET).to_string()).count(), 1);
}

#[test]
fn path_starting_with_an_offset_name_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("utc::OFFSET").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(utc::OFFSET).to_string()).count(), 1);
}

// ---- field ----

#[test]
fn field_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("cfg.offset").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(cfg.offset).to_string()).count(), 1);
}

#[test]
fn nested_field_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("self.cfg.offset").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(self.cfg.offset).to_string()).count(), 1);
}

#[test]
fn field_named_like_an_offset_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("local.offset").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(local.offset).to_string()).count(), 1);
}

// ---- function call ----

#[test]
fn function_call_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("get_offset()").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(get_offset()).to_string()).count(), 1);
}

#[test]
fn function_call_with_arguments_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("offset_from(\"x\", 1)").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(
        out.matches(&quote!(offset_from("x", 1)).to_string())
            .count(),
        1
    );
}

#[test]
fn function_named_like_an_offset_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("utc()").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(utc()).to_string()).count(), 1);
}

// ---- method call ----

#[test]
fn method_call_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("cfg.offset()").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(cfg.offset()).to_string()).count(), 1);
}

#[test]
fn chained_method_call_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("env.get(\"LOG_TIME_OFFSET\").unwrap()").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(
        out.matches(&quote!(env.get("LOG_TIME_OFFSET").unwrap()).to_string())
            .count(),
        1
    );
}

// ---- reference ----

#[test]
fn reference_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("&offset").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(&offset).to_string()).count(), 1);
}

#[test]
fn reference_to_field_is_resolved_at_runtime() {
    let offset: LogTimeOffset = syn::parse_str("&cfg.offset").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(&cfg.offset).to_string()).count(), 1);
}

// ---- generated runtime match ----

#[test]
fn runtime_match_covers_every_offset_and_panics_otherwise() {
    let offset: LogTimeOffset = syn::parse_str("cfg.offset").unwrap();
    let out = offset.to_token_stream().to_string();
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogTimeOffset :: UTC"));
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogTimeOffset :: Local"));
    assert!(out.contains("eq_ignore_ascii_case (\"utc\")"));
    assert!(out.contains("eq_ignore_ascii_case (\"local\")"));
    assert!(out.contains("panic"));
}

#[test]
fn literals_do_not_generate_a_runtime_match() {
    for src in ["utc", "\"utc\""] {
        let offset: LogTimeOffset = syn::parse_str(src).unwrap();
        let out = offset.to_token_stream().to_string();
        assert!(!out.contains("match"), "{src}");
        assert!(!out.contains("panic"), "{src}");
    }
}

// ---- parser behaviour ----

#[test]
fn trailing_tokens_are_rejected() {
    assert!(syn::parse_str::<LogTimeOffset>("utc extra").is_err());
    assert!(syn::parse_str::<LogTimeOffset>("").is_err());
}

#[test]
fn parsing_stops_before_a_comma() {
    let parser = |input: ParseStream| -> syn::Result<(LogTimeOffset, LogTimeOffset)> {
        let a: LogTimeOffset = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let b: LogTimeOffset = input.parse()?;
        Ok((a, b))
    };
    let (a, b) = parser.parse_str("utc, cfg.offset").unwrap();
    assert_eq!(
        a.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::logging::LogTimeOffset::UTC).to_string()
    );
    assert!(b.to_token_stream().to_string().starts_with("match"));
}
