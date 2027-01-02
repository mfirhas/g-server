use super::cors::Cors;
use quote::{ToTokens, quote};

#[test]
fn empty_block_only_builds_default() {
    let cors = syn::parse2::<Cors>(quote!({})).unwrap();

    assert!(cors.allowed_origins.is_none());
    assert!(cors.allowed_methods.is_none());
    assert!(cors.allowed_headers.is_none());
    assert!(cors.exposed_headers.is_none());
    assert!(cors.allow_credentials.is_none());
    assert!(cors.max_age.is_none());
    assert_eq!(
        cors.into_token_stream().to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __cors = <::g_server::http::Cors as ::core::default::Default>::default();
            __cors
        })
        .to_string()
    );
}

// rustfmt would add trailing commas inside `quote!`, changing the expected tokens.
#[rustfmt::skip]
#[test]
fn all_fields_in_any_order_are_emitted_in_struct_order() {
    let cors = syn::parse2::<Cors>(quote!({
        max_age: 1h,
        allow_credentials: true,
        exposed_headers: ["x-request-id"],
        allowed_headers: ["content-type", "authorization"],
        allowed_methods: [GET, "post"],
        allowed_origins: ["https://example.com"],
    }))
    .unwrap();

    assert_eq!(
        cors.into_token_stream().to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __cors = <::g_server::http::Cors as ::core::default::Default>::default();
            __cors.allowed_origins = ::std::vec::Vec::<::std::string::String>::from([
                ::std::string::String::from("https://example.com")
            ]);
            __cors.allowed_methods = ::std::vec::Vec::<::g_server::http::Method>::from([
                ::g_server::http::Method::GET,
                ::g_server::http::Method::POST
            ]);
            __cors.allowed_headers = ::std::vec::Vec::<::std::string::String>::from([
                ::std::string::String::from("content-type"),
                ::std::string::String::from("authorization")
            ]);
            __cors.exposed_headers = ::std::vec::Vec::<::std::string::String>::from([
                ::std::string::String::from("x-request-id")
            ]);
            __cors.allow_credentials = ::core::convert::identity::<bool>(true);
            __cors.max_age = ::core::time::Duration::new(3600u64, 0u32);
            __cors
        })
        .to_string()
    );
}

#[test]
fn only_given_fields_are_assigned() {
    let cors = syn::parse2::<Cors>(quote!({ allow_credentials: false })).unwrap();
    let out = cors.into_token_stream().to_string();

    assert!(out.contains(
        &quote!(__cors.allow_credentials = ::core::convert::identity::<bool>(false);).to_string()
    ));
    for field in [
        "allowed_origins",
        "allowed_methods",
        "allowed_headers",
        "exposed_headers",
        "max_age",
    ] {
        assert!(
            !out.contains(field),
            "`{field}` should not be assigned: {out}"
        );
    }
}

#[test]
fn accepts_non_literal_values() {
    let cors = syn::parse2::<Cors>(quote!({
        allowed_origins: config.origins,
        allowed_methods: methods(),
        allowed_headers: &HEADERS,
        exposed_headers: config.exposed(),
        allow_credentials: ALLOW,
        max_age: config::MAX_AGE,
    }))
    .unwrap();

    let out = cors.into_token_stream().to_string();

    for want in [
        // Collection expressions
        quote!(into_iter(::core::clone::Clone::clone(&(config.origins)))),
        quote!(into_iter(methods())),
        quote!(into_iter(&HEADERS)),
        quote!(into_iter(config.exposed())), // Boolean expression
        quote!(identity::<bool>(ALLOW)),
        // Duration expression
        quote!(let __g_server_duration_value = config::MAX_AGE),
        quote!(::core::convert::AsRef::<str>::as_ref(
            &__g_server_duration_value
        )),
        quote!(__g_server_duration_digits.parse::<u64>()),
        quote!(::core::time::Duration::from_millis(__g_server_duration_n)),
        quote!(::core::time::Duration::from_micros(__g_server_duration_n)),
        quote!(::core::time::Duration::from_secs(__g_server_duration_n)),
    ] {
        assert!(
            out.contains(&want.to_string()),
            "missing `{want}` in: {out}"
        );
    }
}

#[test]
fn commas_are_optional() {
    let want = syn::parse2::<Cors>(quote!({
        allowed_origins: ORIGINS,
        allow_credentials: true,
        max_age: 1s,
    }))
    .unwrap()
    .into_token_stream()
    .to_string();

    for input in [
        // no commas
        quote!({ allowed_origins: ORIGINS allow_credentials: true max_age: 1s }),
        // no trailing comma
        quote!({ allowed_origins: ORIGINS, allow_credentials: true, max_age: 1s }),
        // mixed
        quote!({ allowed_origins: ORIGINS allow_credentials: true, max_age: 1s }),
    ] {
        let cors = syn::parse2::<Cors>(input.clone())
            .unwrap_or_else(|e| panic!("`{input}` should parse, got: {e}"));
        assert_eq!(
            cors.into_token_stream().to_string(),
            want,
            "input: `{input}`"
        );
    }
}

#[test]
fn repeated_keys_keep_the_last_value() {
    let cors = syn::parse2::<Cors>(quote!({
        max_age: 1s,
        allowed_origins: ["a"],
        max_age: 2s,
        allowed_origins: ["b"],
    }))
    .unwrap();

    assert_eq!(
        cors.into_token_stream().to_string(),
        quote!({
            #[allow(unused_mut)]
            let mut __cors = <::g_server::http::Cors as ::core::default::Default>::default();
            __cors.allowed_origins =
                ::std::vec::Vec::<::std::string::String>::from([::std::string::String::from("b")]);
            __cors.max_age = ::core::time::Duration::new(2u64, 0u32);
            __cors
        })
        .to_string()
    );
}

#[test]
fn unknown_field_is_rejected() {
    for input in [
        quote!({ allow_origins: ["a"] }),
        quote!({ Max_Age: 1s }),
        quote!({ max_age: 1s, nope: true }),
    ] {
        let err = syn::parse2::<Cors>(input.clone())
            .err()
            .unwrap_or_else(|| panic!("`{input}` should fail"));
        assert!(
            err.to_string().starts_with("unknown `cors` field"),
            "input: `{input}`, got: {err}"
        );
    }
}

#[test]
fn malformed_input_is_rejected() {
    for input in [
        // not a braced block
        quote!(),
        quote!(true),
        quote!([max_age: 1s]),
        // bad key or separator
        quote!({ "max_age": 1s }),
        quote!({ max_age 1s }),
        quote!({ max_age = 1s }),
        // missing value
        quote!({ max_age: }),
        quote!({ max_age: , }),
        // bad delimiters
        quote!({ , max_age: 1s }),
        quote!({ max_age: 1s,, }),
        quote!({ max_age: 1s; }),
        quote!({ max_age: 1s "extra" }),
        // tokens after the block
        quote!({} max_age),
    ] {
        assert!(
            syn::parse2::<Cors>(input.clone()).is_err(),
            "`{input}` should fail"
        );
    }
}

#[test]
fn value_errors_are_propagated() {
    for input in [
        quote!({ allowed_origins: "a" }),
        quote!({ allowed_methods: [FETCH] }),
        quote!({ allowed_headers: [1] }),
        quote!({ exposed_headers: true }),
        quote!({ allow_credentials: "true" }),
        quote!({ max_age: 1.5s }),
        // an earlier valid value doesn't hide a later invalid one
        quote!({ max_age: 1s, max_age: -1 }),
    ] {
        assert!(
            syn::parse2::<Cors>(input.clone()).is_err(),
            "`{input}` should fail"
        );
    }
}
