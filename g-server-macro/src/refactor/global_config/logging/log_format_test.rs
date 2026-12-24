use quote::{ToTokens, quote};
use syn::{
    Expr,
    parse::{ParseStream, Parser},
};

use super::log_format::LogFormat;

// ---- literal: "json" ----

#[test]
fn literal_resolves_to_variant() {
    let cases = [
        (
            "\"default\"",
            quote!(::g_server::__gen::config::logging::LogFormat::Default),
        ),
        (
            "\"Pretty\"",
            quote!(::g_server::__gen::config::logging::LogFormat::Pretty),
        ),
        (
            "\"JSON\"",
            quote!(::g_server::__gen::config::logging::LogFormat::Json),
        ),
        (
            "\"  json \"",
            quote!(::g_server::__gen::config::logging::LogFormat::Json),
        ),
    ];
    for (src, expected) in cases {
        let format: LogFormat = syn::parse_str(src).unwrap();
        assert_eq!(
            format.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn invalid_literal_is_rejected() {
    for src in ["\"compact\"", "\"\"", "\"js on\"", "\"full\""] {
        let err = syn::parse_str::<LogFormat>(src).err().unwrap();
        assert!(err.to_string().contains("invalid log format"), "{src}");
    }
}

// ---- literal without double-quotes: json ----

#[test]
fn bare_ident_resolves_to_variant() {
    let cases = [
        (
            "default",
            quote!(::g_server::__gen::config::logging::LogFormat::Default),
        ),
        (
            "Default",
            quote!(::g_server::__gen::config::logging::LogFormat::Default),
        ),
        (
            "pretty",
            quote!(::g_server::__gen::config::logging::LogFormat::Pretty),
        ),
        (
            "Pretty",
            quote!(::g_server::__gen::config::logging::LogFormat::Pretty),
        ),
        (
            "json",
            quote!(::g_server::__gen::config::logging::LogFormat::Json),
        ),
        (
            "JSON",
            quote!(::g_server::__gen::config::logging::LogFormat::Json),
        ),
    ];
    for (src, expected) in cases {
        let format: LogFormat = syn::parse_str(src).unwrap();
        assert_eq!(
            format.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn non_format_bare_ident_is_kept_as_expression() {
    // A lone identifier that is not a format name is treated as a variable/const:
    // parsing succeeds and it is validated at runtime, not rewritten to a string literal.
    for src in ["compact", "full", "format", "text"] {
        let parsed = syn::parse_str::<LogFormat>(src)
            .unwrap_or_else(|e| panic!("{src} should parse as an expression: {e}"));

        match parsed.as_expr() {
            Expr::Path(p) => assert!(p.path.is_ident(src), "{src}"),
            other => panic!("{src}: expected path expression, got {other:?}"),
        }

        // Emitted code defers the check to runtime instead of naming a variant directly.
        let tokens = parsed.to_token_stream().to_string();
        assert!(tokens.contains("match"), "{src}: {tokens}");
        assert!(tokens.contains("invalid log format"), "{src}: {tokens}");
    }
}

#[test]
fn invalid_quoted_literal_is_rejected() {
    // Quoted strings are still validated at parse time.
    for src in ["\"compact\"", "\"full\"", "\"\""] {
        let err = syn::parse_str::<LogFormat>(src).err().unwrap();
        assert!(err.to_string().contains("invalid log format"), "{src}");
    }
}

#[test]
fn bare_and_quoted_produce_identical_tokens() {
    let bare: LogFormat = syn::parse_str("pretty").unwrap();
    let quoted: LogFormat = syn::parse_str("\"pretty\"").unwrap();
    assert_eq!(
        bare.to_token_stream().to_string(),
        quoted.to_token_stream().to_string()
    );
}

// ---- path ----

#[test]
fn path_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("config::FORMAT").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(config::FORMAT).to_string()).count(), 1);
}

#[test]
fn path_is_resolved_at_runtime_single_segment_path() {
    let format: LogFormat = syn::parse_str("babi").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(babi).to_string()).count(), 1);
}

#[test]
fn path_starting_with_a_format_name_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("json::FORMAT").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(json::FORMAT).to_string()).count(), 1);
}

// ---- field ----

#[test]
fn field_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("cfg.format").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(cfg.format).to_string()).count(), 1);
}

#[test]
fn nested_field_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("self.cfg.format").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(self.cfg.format).to_string()).count(), 1);
}

#[test]
fn field_named_like_a_format_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("json.format").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(json.format).to_string()).count(), 1);
}

// ---- function call ----

#[test]
fn function_call_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("get_format()").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(get_format()).to_string()).count(), 1);
}

#[test]
fn function_call_with_arguments_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("format_from(\"x\", 1)").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(
        out.matches(&quote!(format_from("x", 1)).to_string())
            .count(),
        1
    );
}

#[test]
fn function_named_like_a_format_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("json()").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(json()).to_string()).count(), 1);
}

// ---- method call ----

#[test]
fn method_call_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("cfg.format()").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(cfg.format()).to_string()).count(), 1);
}

#[test]
fn chained_method_call_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("env.get(\"LOG_FORMAT\").unwrap()").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(
        out.matches(&quote!(env.get("LOG_FORMAT").unwrap()).to_string())
            .count(),
        1
    );
}

// ---- reference ----

#[test]
fn reference_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("&format").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(&format).to_string()).count(), 1);
}

#[test]
fn reference_to_field_is_resolved_at_runtime() {
    let format: LogFormat = syn::parse_str("&cfg.format").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(&cfg.format).to_string()).count(), 1);
}

// ---- generated runtime match ----

#[test]
fn runtime_match_covers_every_format_and_panics_otherwise() {
    let format: LogFormat = syn::parse_str("cfg.format").unwrap();
    let out = format.to_token_stream().to_string();
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogFormat :: Default"));
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogFormat :: Pretty"));
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogFormat :: Json"));
    assert!(out.contains("eq_ignore_ascii_case (\"default\")"));
    assert!(out.contains("eq_ignore_ascii_case (\"pretty\")"));
    assert!(out.contains("eq_ignore_ascii_case (\"json\")"));
    assert!(out.contains("panic"));
}

#[test]
fn literals_do_not_generate_a_runtime_match() {
    for src in ["json", "\"json\""] {
        let format: LogFormat = syn::parse_str(src).unwrap();
        let out = format.to_token_stream().to_string();
        assert!(!out.contains("match"), "{src}");
        assert!(!out.contains("panic"), "{src}");
    }
}

// ---- parser behaviour ----

#[test]
fn trailing_tokens_are_rejected() {
    assert!(syn::parse_str::<LogFormat>("json extra").is_err());
    assert!(syn::parse_str::<LogFormat>("").is_err());
}

#[test]
fn parsing_stops_before_a_comma() {
    let parser = |input: ParseStream| -> syn::Result<(LogFormat, LogFormat)> {
        let a: LogFormat = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let b: LogFormat = input.parse()?;
        Ok((a, b))
    };
    let (a, b) = parser.parse_str("json, cfg.format").unwrap();
    assert_eq!(
        a.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::logging::LogFormat::Json).to_string()
    );
    assert!(b.to_token_stream().to_string().starts_with("match"));
}
