// graceful_shutdown/tests.rs — declared in graceful_shutdown.rs with:
//     #[cfg(test)]
//     mod tests;
// It must be a child module of that file to reach the private `AsyncFnList` tuple field.

use super::graceful_shutdown::{AsyncFnList, GracefulShutdown};
use quote::ToTokens;
use syn::Expr;

// Adjust to whatever `DurationExpr` accepts.
const TIMEOUT_SRC: &str = "30s";

fn parse(src: &str) -> syn::Result<GracefulShutdown> {
    syn::parse_str(src)
}

fn parse_ok(src: &str) -> GracefulShutdown {
    parse(src).unwrap_or_else(|e| panic!("expected `{src}` to parse, got: {e}"))
}

fn parse_err(src: &str) -> String {
    match parse(src) {
        Ok(v) => panic!("expected `{src}` to fail, got: {v:?}"),
        Err(e) => e.to_string(),
    }
}

/// Token stream as a string with all whitespace removed, so assertions
/// don't depend on how `proc_macro2` spaces tokens.
fn squash(ts: impl ToTokens) -> String {
    ts.to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

fn async_list(src: &str) -> syn::Result<AsyncFnList> {
    syn::parse_str(src)
}

// ---------------------------------------------------------------- parse

#[test]
fn empty_block_yields_defaults() {
    let gs = parse_ok("{}");
    assert!(gs.enable.is_none());
    assert!(gs.timeout.is_none());
    assert!(gs.cleanup_fns.is_none());
}

#[test]
fn parses_enable_only() {
    let gs = parse_ok("{ enable: true }");
    assert!(gs.enable.is_some());
    assert!(gs.timeout.is_none());
    assert!(gs.cleanup_fns.is_none());
}

#[test]
fn parses_timeout_only() {
    let gs = parse_ok(&format!("{{ timeout: {TIMEOUT_SRC} }}"));
    assert!(gs.enable.is_none());
    assert!(gs.timeout.is_some());
}

#[test]
fn parses_cleanup_fns_only() {
    let gs = parse_ok("{ cleanup_fns: [a, b::c] }");
    assert!(gs.enable.is_none());
    assert!(gs.timeout.is_none());
    assert_eq!(gs.cleanup_fns.expect("cleanup_fns").as_expr_list().len(), 2);
}

#[test]
fn parses_all_fields() {
    let gs = parse_ok(&format!(
        "{{ enable: true, timeout: {TIMEOUT_SRC}, cleanup_fns: [a] }}"
    ));
    assert!(gs.enable.is_some());
    assert!(gs.timeout.is_some());
    assert!(gs.cleanup_fns.is_some());
}

#[test]
fn field_order_does_not_matter() {
    let gs = parse_ok(&format!(
        "{{ cleanup_fns: [a], timeout: {TIMEOUT_SRC}, enable: false }}"
    ));
    assert!(gs.enable.is_some());
    assert!(gs.timeout.is_some());
    assert!(gs.cleanup_fns.is_some());
}

#[test]
fn field_order_does_not_matter_invalid_timeout() {
    let gs = parse_err(&format!(
        "{{ cleanup_fns: [a], enable: false, timeout: 234ps }}"
    ));
    assert!(gs.contains("unknown duration unit `ps`, expected one of: us, ms, s, m, h"));
}

#[test]
fn field_order_does_not_matter_invalid_cleanup_fns() {
    parse_err(&format!(
        "{{ cleanup_fns: [a b::c], enable: false, timeout: 234ps }}"
    ));
}

#[test]
fn field_order_does_not_matter_invalid_delimiter() {
    parse_err(&format!(
        "{{ cleanup_fns: [a, b::c], enable: false. timeout: 234ps }}"
    ));
}

#[test]
fn trailing_comma_is_accepted() {
    let gs = parse_ok("{ enable: true, cleanup_fns: [a], }");
    assert!(gs.enable.is_some());
    assert!(gs.cleanup_fns.is_some());
}

#[test]
fn no_trailing_comma_is_accepted() {
    parse_ok("{ enable: true }");
}

#[test]
fn unknown_field_is_rejected_and_lists_valid_fields() {
    let msg = parse_err("{ bogus: true }");
    assert!(msg.contains("unknown field `bogus`"), "{msg}");
    assert!(msg.contains("`enable`"), "{msg}");
    assert!(msg.contains("`timeout`"), "{msg}");
    assert!(msg.contains("`cleanup_fns`"), "{msg}");
}

#[test]
fn unknown_field_after_valid_field_is_rejected() {
    let msg = parse_err("{ enable: true, nope: 1 }");
    assert!(msg.contains("unknown field `nope`"), "{msg}");
}

#[test]
fn missing_colon_is_rejected() {
    parse_err("{ enable true }");
}

#[test]
fn missing_value_is_rejected() {
    parse_err("{ enable: }");
}

#[test]
fn missing_braces_is_rejected() {
    parse_err("enable: true");
}

#[test]
fn trailing_tokens_after_block_are_rejected() {
    parse_err("{ enable: true } extra");
}

#[test]
fn non_ident_field_name_is_rejected() {
    parse_err("{ \"enable\": true }");
}

#[test]
#[ignore = "enable once a duplicate-field check is added to GracefulShutdown::parse"]
fn duplicate_field_is_rejected() {
    let msg = parse_err("{ enable: true, enable: false }");
    assert!(msg.contains("duplicate"), "{msg}");
}

// ---------------------------------------------------------- AsyncFnList

#[test]
fn async_list_empty() {
    let list = async_list("[]").unwrap();
    assert!(list.as_expr_list().is_empty());
    assert_eq!(squash(&list), "&[]");
}

#[test]
fn async_list_single_ident() {
    let list = async_list("[cleanup]").unwrap();
    assert_eq!(list.as_expr_list().len(), 1);
    assert_eq!(
        squash(&list),
        "&[|app_contexts|::std::boxed::Box::pin(cleanup(app_contexts))]"
    );
}

#[test]
fn async_list_qualified_path() {
    let list = async_list("[a::b::c]").unwrap();
    assert_eq!(
        squash(&list),
        "&[|app_contexts|::std::boxed::Box::pin(a::b::c(app_contexts))]"
    );
}

#[test]
fn async_list_preserves_order() {
    let list = async_list("[first, second, third]").unwrap();
    let out = squash(&list);
    let f = out.find("first(").expect("first");
    let s = out.find("second(").expect("second");
    let t = out.find("third(").expect("third");
    assert!(f < s && s < t, "{out}");
    assert_eq!(list.as_expr_list().len(), 3);
}

#[test]
fn async_list_trailing_comma() {
    assert_eq!(async_list("[a, b,]").unwrap().as_expr_list().len(), 2);
}

#[test]
fn async_list_leading_path_separator() {
    assert_eq!(
        async_list("[::crate_x::f]").unwrap().as_expr_list().len(),
        1
    );
}

#[test]
fn async_list_rejects_non_path_items() {
    assert!(async_list("[1]").is_err());
    assert!(async_list("[|x| x]").is_err());
    assert!(async_list("[a(), b]").is_err());
}

#[test]
fn async_list_rejects_missing_comma() {
    assert!(async_list("[a b]").is_err());
}

#[test]
fn async_list_requires_brackets() {
    assert!(async_list("a, b").is_err());
    assert!(async_list("{ a }").is_err());
    assert!(async_list("(a)").is_err());
}

#[test]
fn async_list_output_is_a_valid_expression() {
    let list = async_list("[a, b::c]").unwrap();
    syn::parse2::<Expr>(list.to_token_stream()).expect("valid expr");
}

// ------------------------------------------------------------ to_tokens

#[test]
fn default_emits_no_assignments() {
    let out = squash(GracefulShutdown::default());
    assert!(
        out.contains("::g_server::__gen::config::GracefulShutdown::default()"),
        "{out}"
    );
    assert!(!out.contains("gs.enable="), "{out}");
    assert!(!out.contains("gs.timeout="), "{out}");
    assert!(!out.contains("gs.cleanup_fns="), "{out}");
    assert!(out.ends_with("gs}"), "{out}");
}

#[test]
fn only_set_fields_are_emitted() {
    let out = squash(parse_ok("{ enable: true }"));
    assert!(
        out.contains("gs.enable=::core::convert::identity::<bool>(true);"),
        "{out}"
    );
    assert!(!out.contains("gs.timeout="), "{out}");
    assert!(!out.contains("gs.cleanup_fns="), "{out}");
}

#[test]
fn all_fields_are_emitted() {
    let out = squash(parse_ok(&format!(
        "{{ enable: true, timeout: {TIMEOUT_SRC}, cleanup_fns: [a] }}"
    )));
    assert!(out.contains("gs.enable="), "{out}");
    assert!(out.contains("gs.timeout="), "{out}");
    assert!(
        out.contains("gs.cleanup_fns=&[|app_contexts|::std::boxed::Box::pin(a(app_contexts))];"),
        "{out}"
    );
}

#[test]
fn emission_order_is_enable_timeout_cleanup_regardless_of_input_order() {
    let out = squash(parse_ok(&format!(
        "{{ cleanup_fns: [a], timeout: {TIMEOUT_SRC}, enable: true }}"
    )));
    let e = out.find("gs.enable=").unwrap();
    let t = out.find("gs.timeout=").unwrap();
    let c = out.find("gs.cleanup_fns=").unwrap();
    assert!(e < t && t < c, "{out}");
}

#[test]
fn output_is_a_block_expression() {
    let ts = parse_ok(&format!(
        "{{ enable: true, timeout: {TIMEOUT_SRC}, cleanup_fns: [a, b::c] }}"
    ))
    .to_token_stream();
    match syn::parse2::<Expr>(ts).expect("valid expr") {
        Expr::Block(_) => {}
        other => panic!("expected block expr, got {}", other.to_token_stream()),
    }
}

#[test]
fn empty_cleanup_fns_still_emits_assignment() {
    let out = squash(parse_ok("{ cleanup_fns: [] }"));
    assert!(out.contains("gs.cleanup_fns=&[];"), "{out}");
}
