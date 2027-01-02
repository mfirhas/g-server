use quote::{ToTokens, quote};
use syn::parse::{ParseStream, Parser};

use super::log_output::LogOutput;

// ---- literal: "stdout", "logs/app.log" ----

#[test]
fn literal_std_streams_resolve_to_variant() {
    let cases = [
        (
            "\"stdout\"",
            quote!(::g_server::__gen::config::logging::LogOutput::StdOut),
        ),
        (
            "\"StdOut\"",
            quote!(::g_server::__gen::config::logging::LogOutput::StdOut),
        ),
        (
            "\"STDERR\"",
            quote!(::g_server::__gen::config::logging::LogOutput::StdErr),
        ),
        (
            "\"  stderr \"",
            quote!(::g_server::__gen::config::logging::LogOutput::StdErr),
        ),
    ];
    for (src, expected) in cases {
        let output: LogOutput = syn::parse_str(src).unwrap();
        assert_eq!(
            output.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn literal_other_string_is_a_file_path() {
    let cases = [
        (
            "\"logs/app.log\"",
            quote!(::g_server::__gen::config::logging::LogOutput::File(
                ::std::path::PathBuf::from("logs/app.log")
            )),
        ),
        (
            "\"/var/log/app.log\"",
            quote!(::g_server::__gen::config::logging::LogOutput::File(
                ::std::path::PathBuf::from("/var/log/app.log")
            )),
        ),
        (
            "\"./stdout\"",
            quote!(::g_server::__gen::config::logging::LogOutput::File(
                ::std::path::PathBuf::from("./stdout")
            )),
        ),
        (
            "\"stdout.log\"",
            quote!(::g_server::__gen::config::logging::LogOutput::File(
                ::std::path::PathBuf::from("stdout.log")
            )),
        ),
    ];
    for (src, expected) in cases {
        let output: LogOutput = syn::parse_str(src).unwrap();
        assert_eq!(
            output.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn literal_file_path_is_kept_as_written() {
    // Only the stdout/stderr comparison trims; a path is passed through untouched.
    let output: LogOutput = syn::parse_str("\" logs/app.log \"").unwrap();
    let expected = quote!(::g_server::__gen::config::logging::LogOutput::File(
        ::std::path::PathBuf::from(" logs/app.log ")
    ));
    assert_eq!(output.to_token_stream().to_string(), expected.to_string());
}

#[test]
fn literal_with_underscores_is_a_file_path() {
    for src in ["std_out", "std_err"] {
        let output: LogOutput = syn::parse_str(&format!("\"{src}\"")).unwrap();
        let expected = quote!(::g_server::__gen::config::logging::LogOutput::File(
            ::std::path::PathBuf::from(#src)
        ));
        assert_eq!(
            output.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn empty_literal_is_rejected() {
    for src in ["\"\"", "\"   \""] {
        let err = syn::parse_str::<LogOutput>(src).err().unwrap();
        assert!(
            err.to_string().contains("log file path cannot be empty"),
            "{src}"
        );
    }
}

// ---- literal without double-quotes: stdout ----

#[test]
fn bare_ident_resolves_to_variant() {
    let cases = [
        (
            "stdout",
            quote!(::g_server::__gen::config::logging::LogOutput::StdOut),
        ),
        (
            "StdOut",
            quote!(::g_server::__gen::config::logging::LogOutput::StdOut),
        ),
        (
            "STDOUT",
            quote!(::g_server::__gen::config::logging::LogOutput::StdOut),
        ),
        (
            "stderr",
            quote!(::g_server::__gen::config::logging::LogOutput::StdErr),
        ),
        (
            "StdErr",
            quote!(::g_server::__gen::config::logging::LogOutput::StdErr),
        ),
    ];
    for (src, expected) in cases {
        let output: LogOutput = syn::parse_str(src).unwrap();
        assert_eq!(
            output.to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}

#[test]
fn bare_ident_that_is_not_a_stream_is_resolved_at_runtime() {
    // A const, static or variable declared by the user, e.g. `static LOG_FILE: &str = ..`.
    let cases = [
        ("static_data", quote!(static_data)),
        ("LOG_FILE", quote!(LOG_FILE)),
        ("logs", quote!(logs)),
        ("file", quote!(file)),
        ("log_path", quote!(log_path)),
        // underscores are not ignored: this is not `stdout`
        ("std_out", quote!(std_out)),
        ("std_err", quote!(std_err)),
    ];
    for (src, expr) in cases {
        let output: LogOutput = syn::parse_str(src).unwrap();
        let out = output.to_token_stream().to_string();
        assert!(out.starts_with("match"), "{src}");
        assert_eq!(out.matches(&expr.to_string()).count(), 1, "{src}");
    }
}

#[test]
fn bare_and_quoted_produce_identical_tokens() {
    let bare: LogOutput = syn::parse_str("stderr").unwrap();
    let quoted: LogOutput = syn::parse_str("\"stderr\"").unwrap();
    assert_eq!(
        bare.to_token_stream().to_string(),
        quoted.to_token_stream().to_string()
    );
}

// ---- path ----

#[test]
fn path_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("config::OUTPUT").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(config::OUTPUT).to_string()).count(), 1);
}

#[test]
fn path_starting_with_a_stream_name_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("stdout::OUTPUT").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(stdout::OUTPUT).to_string()).count(), 1);
}

// ---- field ----

#[test]
fn field_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("cfg.output").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(cfg.output).to_string()).count(), 1);
}

#[test]
fn nested_field_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("self.cfg.output").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(self.cfg.output).to_string()).count(), 1);
}

#[test]
fn field_named_like_a_stream_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("stdout.path").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(stdout.path).to_string()).count(), 1);
}

// ---- function call ----

#[test]
fn function_call_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("get_output()").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(get_output()).to_string()).count(), 1);
}

#[test]
fn function_call_with_arguments_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("output_from(\"x\", 1)").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(
        out.matches(&quote!(output_from("x", 1)).to_string())
            .count(),
        1
    );
}

#[test]
fn function_named_like_a_stream_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("stdout()").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(stdout()).to_string()).count(), 1);
}

// ---- method call ----

#[test]
fn method_call_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("cfg.output()").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(cfg.output()).to_string()).count(), 1);
}

#[test]
fn chained_method_call_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("env.get(\"LOG_OUTPUT\").unwrap()").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(
        out.matches(&quote!(env.get("LOG_OUTPUT").unwrap()).to_string())
            .count(),
        1
    );
}

// ---- reference ----

#[test]
fn reference_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("&output").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(&output).to_string()).count(), 1);
}

#[test]
fn reference_to_field_is_resolved_at_runtime() {
    let output: LogOutput = syn::parse_str("&cfg.output").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.starts_with("match"));
    assert_eq!(out.matches(&quote!(&cfg.output).to_string()).count(), 1);
}

// ---- generated runtime match ----

#[test]
fn runtime_match_handles_streams_and_falls_back_to_a_file() {
    let output: LogOutput = syn::parse_str("cfg.output").unwrap();
    let out = output.to_token_stream().to_string();
    assert!(out.contains("eq_ignore_ascii_case (\"stdout\")"));
    assert!(out.contains("eq_ignore_ascii_case (\"stderr\")"));
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogOutput :: StdOut"));
    assert!(out.contains(":: g_server :: __gen :: config :: logging :: LogOutput :: StdErr"));
    assert!(out.contains(
        ":: g_server :: __gen :: config :: logging :: LogOutput :: File (:: std :: path :: PathBuf :: from (__s))"
    ));
    // Any string is a valid path, so there is nothing to panic about.
    assert!(!out.contains("panic"));
}

#[test]
fn literals_do_not_generate_a_runtime_match() {
    for src in ["stdout", "\"stderr\"", "\"logs/app.log\""] {
        let output: LogOutput = syn::parse_str(src).unwrap();
        let out = output.to_token_stream().to_string();
        assert!(!out.contains("match"), "{src}");
    }
}

// ---- parser behaviour ----

#[test]
fn trailing_tokens_are_rejected() {
    assert!(syn::parse_str::<LogOutput>("stdout extra").is_err());
    assert!(syn::parse_str::<LogOutput>("").is_err());
}

#[test]
fn parsing_stops_before_a_comma() {
    let parser = |input: ParseStream| -> syn::Result<(LogOutput, LogOutput)> {
        let a: LogOutput = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let b: LogOutput = input.parse()?;
        Ok((a, b))
    };
    let (a, b) = parser.parse_str("stdout, cfg.output").unwrap();
    assert_eq!(
        a.to_token_stream().to_string(),
        quote!(::g_server::__gen::config::logging::LogOutput::StdOut).to_string()
    );
    assert!(b.to_token_stream().to_string().starts_with("match"));
}

// ---- as_expr ----

#[test]
fn as_expr_returns_parsed_expression() {
    let cases = [
        ("stdout", quote!("stdout")),
        ("stderr", quote!("stderr")),
        ("\"logs/app.log\"", quote!("logs/app.log")),
        ("LOG_FILE", quote!(LOG_FILE)),
        ("config::OUTPUT", quote!(config::OUTPUT)),
        ("cfg.output", quote!(cfg.output)),
        ("get_output()", quote!(get_output())),
        ("cfg.output()", quote!(cfg.output())),
        ("&output", quote!(&output)),
    ];

    for (src, expected) in cases {
        let output: LogOutput = syn::parse_str(src).unwrap();

        assert_eq!(
            output.as_expr().to_token_stream().to_string(),
            expected.to_string(),
            "{src}"
        );
    }
}
