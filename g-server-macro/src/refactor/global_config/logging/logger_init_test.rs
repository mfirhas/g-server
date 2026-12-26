use quote::{ToTokens, quote};
use syn::parse::{ParseStream, Parser};

use super::logger_init::LogInitFn;

// ---- accepted paths ----

#[test]
fn bare_ident() {
    let init: LogInitFn = syn::parse_str("my_init").unwrap();
    let expected = quote!(|params| ::std::boxed::Box::pin(my_init(params)));
    assert_eq!(init.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn module_path() {
    let init: LogInitFn = syn::parse_str("logging::init::my_init").unwrap();
    let expected = quote!(|params| ::std::boxed::Box::pin(logging::init::my_init(params)));
    assert_eq!(init.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn crate_self_and_super_paths() {
    let cases = [
        (
            "crate::logging::my_init",
            quote!(|params| ::std::boxed::Box::pin(crate::logging::my_init(params))),
        ),
        (
            "self::my_init",
            quote!(|params| ::std::boxed::Box::pin(self::my_init(params))),
        ),
        (
            "super::my_init",
            quote!(|params| ::std::boxed::Box::pin(super::my_init(params))),
        ),
    ];
    for (src, expected) in cases {
        let init: LogInitFn = syn::parse_str(src).unwrap();
        assert_eq!(
            init.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn leading_double_colon_path() {
    let init: LogInitFn = syn::parse_str("::my_crate::my_init").unwrap();
    let expected = quote!(|params| ::std::boxed::Box::pin(::my_crate::my_init(params)));
    assert_eq!(init.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn turbofish_path() {
    let init: LogInitFn = syn::parse_str("my_init::<u8>").unwrap();
    let expected = quote!(|params| ::std::boxed::Box::pin(my_init::<u8>(params)));
    assert_eq!(init.to_token_stream().to_string(), expected.to_string());
}

// ---- generated tokens ----

#[test]
fn output_is_a_closure_that_calls_the_path_once() {
    let init: LogInitFn = syn::parse_str("my_init").unwrap();
    let out = init.to_token_stream().to_string();
    assert!(out.starts_with("| params |"));
    assert!(out.contains(":: std :: boxed :: Box :: pin"));
    assert_eq!(out.matches("my_init").count(), 1);
}

// ---- rejected input ----

#[test]
fn function_call_is_rejected() {
    // The user passes the function itself, not a call to it.
    assert!(syn::parse_str::<LogInitFn>("my_init()").is_err());
    assert!(syn::parse_str::<LogInitFn>("my_init(params)").is_err());
}

#[test]
fn string_literal_is_rejected() {
    assert!(syn::parse_str::<LogInitFn>("\"my_init\"").is_err());
}

#[test]
fn field_and_method_call_are_rejected() {
    assert!(syn::parse_str::<LogInitFn>("cfg.init").is_err());
    assert!(syn::parse_str::<LogInitFn>("cfg.init()").is_err());
}

#[test]
fn reference_is_rejected() {
    assert!(syn::parse_str::<LogInitFn>("&my_init").is_err());
}

#[test]
fn closure_is_rejected() {
    assert!(syn::parse_str::<LogInitFn>("|p| my_init(p)").is_err());
}

#[test]
fn empty_input_is_rejected() {
    assert!(syn::parse_str::<LogInitFn>("").is_err());
}

#[test]
fn trailing_tokens_are_rejected() {
    assert!(syn::parse_str::<LogInitFn>("my_init other").is_err());
}

// ---- parser behaviour ----

#[test]
fn parsing_stops_before_a_comma() {
    let parser = |input: ParseStream| -> syn::Result<(LogInitFn, LogInitFn)> {
        let a: LogInitFn = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let b: LogInitFn = input.parse()?;
        Ok((a, b))
    };
    let (a, b) = parser.parse_str("first_init, crate::second_init").unwrap();
    assert_eq!(
        a.to_token_stream().to_string(),
        quote!(|params| ::std::boxed::Box::pin(first_init(params))).to_string()
    );
    assert_eq!(
        b.to_token_stream().to_string(),
        quote!(|params| ::std::boxed::Box::pin(crate::second_init(params))).to_string()
    );
}
