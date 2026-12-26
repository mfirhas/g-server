//! Unit tests for `OTelTransport` parsing and token generation.
//!
//! These are flat/inlined (no `mod tests { ... }`) so they can be dropped
//! straight into the crate root or a dedicated `tests.rs` module.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse_str;

use super::otel_transport::OTelTransport;

/// Helper: parse an `OTelTransport` argument from a string.
fn parse(input: &str) -> syn::Result<OTelTransport> {
    parse_str::<OTelTransport>(input)
}

/// Helper: parse and render tokens, panicking with a readable message on parse failure.
fn tokens(input: &str) -> String {
    parse(input)
        .unwrap_or_else(|e| panic!("failed to parse `{input}`: {e}"))
        .to_token_stream()
        .to_string()
}

/// Helper: assert that parsing `input` fails and the error message contains `needle`.
#[track_caller]
fn assert_parse_err(input: &str, needle: &str) {
    let err = parse(input).expect_err(&format!("expected `{input}` to fail to parse"));
    let msg = err.to_string();
    assert!(
        msg.contains(needle),
        "error for `{input}` was `{msg}`, expected it to contain `{needle}`"
    );
}

// ---------------------------------------------------------------------------
// Quoted string literals: validated eagerly in `parse`.
// ---------------------------------------------------------------------------

#[test]
fn quoted_http_emits_http_variant() {
    let ts = tokens(r#""http""#);
    assert!(ts.contains("Http"), "tokens were: {ts}");
    assert!(!ts.contains("Grpc"), "tokens were: {ts}");
    assert!(
        !ts.contains("match"),
        "should be a direct variant, got: {ts}"
    );
}

#[test]
fn quoted_grpc_emits_grpc_variant() {
    let ts = tokens(r#""grpc""#);
    assert!(ts.contains("Grpc"), "tokens were: {ts}");
    assert!(!ts.contains("Http"), "tokens were: {ts}");
    assert!(
        !ts.contains("match"),
        "should be a direct variant, got: {ts}"
    );
}

#[test]
fn quoted_is_case_insensitive() {
    for s in [r#""HTTP""#, r#""Http""#, r#""hTtP""#] {
        let ts = tokens(s);
        assert!(ts.contains("Http"), "input {s} produced: {ts}");
    }
    for s in [r#""GRPC""#, r#""Grpc""#, r#""gRPC""#] {
        let ts = tokens(s);
        assert!(ts.contains("Grpc"), "input {s} produced: {ts}");
    }
}

#[test]
fn quoted_trims_whitespace() {
    let ts = tokens(r#""  grpc  ""#);
    assert!(ts.contains("Grpc"), "tokens were: {ts}");
}

#[test]
fn quoted_invalid_is_compile_error() {
    assert_parse_err(r#""bogus""#, "invalid OTel transport");
    assert_parse_err(r#""https""#, "invalid OTel transport");
    assert_parse_err(r#""""#, "invalid OTel transport");
}

// ---------------------------------------------------------------------------
// Bare identifiers matching a known variant: rewritten to a string literal
// in `parse` and emitted as a direct variant.
// ---------------------------------------------------------------------------

#[test]
fn bare_http_emits_http_variant() {
    let ts = tokens("http");
    assert!(ts.contains("Http"), "tokens were: {ts}");
    assert!(!ts.contains("Grpc"), "tokens were: {ts}");
    assert!(
        !ts.contains("match"),
        "should be a direct variant, got: {ts}"
    );
}

#[test]
fn bare_grpc_emits_grpc_variant() {
    let ts = tokens("grpc");
    assert!(ts.contains("Grpc"), "tokens were: {ts}");
    assert!(!ts.contains("Http"), "tokens were: {ts}");
    assert!(
        !ts.contains("match"),
        "should be a direct variant, got: {ts}"
    );
}

#[test]
fn bare_ident_is_case_insensitive() {
    for s in ["HTTP", "Http", "hTtP"] {
        let ts = tokens(s);
        assert!(ts.contains("Http"), "input {s} produced: {ts}");
    }
    for s in ["GRPC", "Grpc", "gRPC"] {
        let ts = tokens(s);
        assert!(ts.contains("Grpc"), "input {s} produced: {ts}");
    }
}

// ---------------------------------------------------------------------------
// Arbitrary single-segment identifiers: NOT rewritten, routed to the runtime
// `AsRef::<str>` match. This is the guardrail.
// ---------------------------------------------------------------------------

#[test]
fn unknown_bare_ident_falls_through_to_runtime_match() {
    let ts = tokens("my_transport");
    assert!(ts.contains("match"), "expected runtime match, got: {ts}");
    assert!(ts.contains("AsRef"), "expected AsRef bound, got: {ts}");
    assert!(ts.contains("my_transport"), "ident was lost: {ts}");
    // The runtime match trims and case-folds; the fast path does neither.
    assert!(ts.contains("trim"), "expected trim, got: {ts}");
    assert!(
        ts.contains("eq_ignore_ascii_case"),
        "expected case-insensitive compare, got: {ts}"
    );
}

#[test]
fn unknown_bare_ident_is_not_validated_at_parse_time() {
    // A typo'd ident parses fine; the guardrail is the `AsRef::<str>` bound
    // in the generated code, not a parse error.
    assert!(parse("definitely_not_a_transport").is_ok());
}

// ---------------------------------------------------------------------------
// Non-ident expressions: fields, paths, calls, method calls, references.
// All fall through to the runtime match.
// ---------------------------------------------------------------------------

#[test]
fn field_expr_falls_through_to_runtime_match() {
    let ts = tokens("self.transport");
    assert!(ts.contains("match"), "tokens were: {ts}");
    assert!(ts.contains("AsRef"), "tokens were: {ts}");
    assert!(ts.contains("transport"), "tokens were: {ts}");
}

#[test]
fn multi_segment_path_falls_through_to_runtime_match() {
    let ts = tokens("config::TRANSPORT");
    assert!(ts.contains("match"), "tokens were: {ts}");
    assert!(ts.contains("AsRef"), "tokens were: {ts}");
}

#[test]
fn function_call_falls_through_to_runtime_match() {
    let ts = tokens("get_transport()");
    assert!(ts.contains("match"), "tokens were: {ts}");
    assert!(ts.contains("AsRef"), "tokens were: {ts}");
    assert!(ts.contains("get_transport"), "tokens were: {ts}");
}

#[test]
fn method_call_falls_through_to_runtime_match() {
    let ts = tokens("cfg.transport()");
    assert!(ts.contains("match"), "tokens were: {ts}");
    assert!(ts.contains("AsRef"), "tokens were: {ts}");
}

#[test]
fn reference_falls_through_to_runtime_match() {
    let ts = tokens("&cfg.transport");
    assert!(ts.contains("match"), "tokens were: {ts}");
    assert!(ts.contains("AsRef"), "tokens were: {ts}");
}

// ---------------------------------------------------------------------------
// The generated runtime match must cover both variants and panic otherwise.
// ---------------------------------------------------------------------------

#[test]
fn runtime_match_covers_http_and_grpc() {
    let ts = tokens("some_expr");
    assert!(ts.contains("\"http\""), "missing http arm: {ts}");
    assert!(ts.contains("\"grpc\""), "missing grpc arm: {ts}");
    assert!(ts.contains("Http"), "missing Http variant: {ts}");
    assert!(ts.contains("Grpc"), "missing Grpc variant: {ts}");
}

#[test]
fn runtime_match_has_panic_fallback() {
    let ts = tokens("some_expr");
    assert!(ts.contains("panic"), "missing panic fallback: {ts}");
    assert!(
        ts.contains("invalid OTel transport"),
        "panic message missing: {ts}"
    );
}

#[test]
fn runtime_match_is_case_insensitive() {
    let ts = tokens("some_expr");
    assert!(
        ts.contains("eq_ignore_ascii_case"),
        "expected case-insensitive comparison, got: {ts}"
    );
}

#[test]
fn runtime_match_trims_input() {
    let ts = tokens("some_expr");
    assert!(ts.contains("trim"), "expected trim, got: {ts}");
}

// ---------------------------------------------------------------------------
// `ToTokens` and `as_expr` contracts.
// ---------------------------------------------------------------------------

#[test]
fn to_tokens_matches_to_token_stream() {
    let parsed = parse("grpc").unwrap();
    let via_method = parsed.to_tokens(&mut TokenStream::new());
    let _ = via_method; // `ToTokens::to_tokens` returns `()`, see below.
    let via_trait = parsed.to_token_stream().to_string();
    let mut buf = TokenStream::new();
    parsed.to_tokens(&mut buf);
    assert_eq!(via_trait, buf.to_string());
}

#[test]
fn to_token_stream_matches_quote_expansion() {
    let parsed = parse("grpc").unwrap();
    let ts = parsed.to_token_stream();
    let _ = quote!(#ts); // ensure the stream is valid to splice
    assert!(ts.to_string().contains("Grpc"));
}

#[test]
fn as_expr_returns_rewritten_literal_for_known_bare_ident() {
    // For a bare ident that matched a variant, `as_expr` exposes the rewritten
    // `Lit::Str`, not the original path.
    let parsed = parse("grpc").unwrap();
    let expr = parsed.as_expr();
    assert!(
        matches!(
            expr,
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(_),
                ..
            })
        ),
        "expected rewritten string literal, got: {expr:?}"
    );
}

#[test]
fn as_expr_preserves_unknown_bare_ident() {
    let parsed = parse("my_transport").unwrap();
    let expr = parsed.as_expr();
    assert!(
        matches!(expr, syn::Expr::Path(_)),
        "expected original path, got: {expr:?}"
    );
}

// ---------------------------------------------------------------------------
// Sanity: quoted literals bypass the runtime match entirely.
// ---------------------------------------------------------------------------

#[test]
fn quoted_and_bare_produce_equivalent_variant_tokens() {
    let quoted = parse(r#""grpc""#).unwrap().to_token_stream().to_string();
    let bare = parse("grpc").unwrap().to_token_stream().to_string();
    assert_eq!(quoted, bare);
}

#[test]
fn direct_variant_tokens_are_fully_qualified() {
    let ts = tokens(r#""http""#);
    assert!(
        ts.contains("g_server") && ts.contains("__gen"),
        "expected fully-qualified path, got: {ts}"
    );
}

// ---------------------------------------------------------------------------
// Empty / malformed input is rejected by `syn` before our code runs.
// ---------------------------------------------------------------------------

#[test]
fn empty_input_is_parse_error() {
    assert!(parse("").is_err());
}

#[test]
fn trailing_tokens_are_parse_error() {
    assert!(parse("grpc extra").is_err());
}
