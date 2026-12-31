use proc_macro2::{Ident, Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use std::{fmt::Display, str::FromStr};
use syn::{Expr, ExprArray, Result, Token, parse::ParseStream, spanned::Spanned};

pub(crate) const CONFIG_FIELD_TIMEOUT: &str = "timeout";
pub(crate) const CONFIG_FIELD_CONCURRENCY_LIMIT: &str = "concurrency_limit";
pub(crate) const CONFIG_FIELD_BODY_LIMIT: &str = "body_limit";
pub(crate) const CONFIG_FIELD_COMPRESSION: &str = "compression";
pub(crate) const CONFIG_FIELD_NORMALIZE_ENDPOINT: &str = "normalize_endpoint";
pub(crate) const CONFIG_FIELD_PANIC_ERROR: &str = "panic_error";
pub(crate) const CONFIG_FIELD_TIMEOUT_ERROR: &str = "timeout_error";
pub(crate) const CONFIG_FIELD_CONCURRENCY_LIMIT_ERROR: &str = "concurrency_limit_error";
pub(crate) const CONFIG_FIELD_BAD_REQUEST_ERROR: &str = "bad_request_error";
pub(crate) const CONFIG_FIELD_FALLBACK_ERROR: &str = "fallback_error";
pub(crate) const CONFIG_FIELD_REQUEST_ID: &str = "request_id";
pub(crate) const CONFIG_FIELD_CORS: &str = "cors";
pub(crate) const CONFIG_FIELD_RATE_LIMIT: &str = "rate_limit";
pub(crate) const CONFIG_FIELD_GRACEFUL_SHUTDOWN: &str = "graceful_shutdown";
pub(crate) const CONFIG_FIELD_FILE_DIR: &str = "dir";
pub(crate) const CONFIG_FIELD_FILE_FALLBACK_FILE: &str = "fallback_file";
pub(crate) const CONFIG_FIELD_FILE_EMBED: &str = "embed";

pub(crate) const CONFIG_FIELD_TLS: &str = "tls";

pub(crate) const CONFIG_FIELD_LOGGING: &str = "logging";
pub(crate) const CONFIG_FIELD_TRACING: &str = "tracing";
pub(crate) const CONFIG_FIELD_METRICS: &str = "metrics";

pub(crate) const CONFIG_FIELD_OTEL: &str = "otel";

/// Configs that only allowed in one of servers and applied to all servers.
pub(crate) static GLOBAL_CONFIGS: &[&str] = &[
    CONFIG_FIELD_LOGGING,
    CONFIG_FIELD_TRACING,
    CONFIG_FIELD_METRICS,
    CONFIG_FIELD_OTEL,
    CONFIG_FIELD_GRACEFUL_SHUTDOWN,
];

/// Configs that only allowed in server's root.
pub(crate) static ROOT_CONFIGS: &[&str] = &[
    CONFIG_FIELD_NORMALIZE_ENDPOINT,
    CONFIG_FIELD_GRACEFUL_SHUTDOWN,
    CONFIG_FIELD_TLS,
    CONFIG_FIELD_LOGGING,
    CONFIG_FIELD_TRACING,
    CONFIG_FIELD_METRICS,
    CONFIG_FIELD_OTEL,
    CONFIG_FIELD_PANIC_ERROR,
];

/// Configs that only allowed in root and group.
pub(crate) static ROOT_GROUP_CONFIGS: &[&str] = &[CONFIG_FIELD_FALLBACK_ERROR];

/// Configs that only allowed in file server endpoint.
pub(crate) static FILE_CONFIGS: &[&str] = &[
    CONFIG_FIELD_FILE_DIR,
    CONFIG_FIELD_FILE_FALLBACK_FILE,
    CONFIG_FIELD_FILE_EMBED,
];

pub(crate) static CUSTOM_ERRORS: &[&str] = &[
    CONFIG_FIELD_PANIC_ERROR,
    CONFIG_FIELD_TIMEOUT_ERROR,
    CONFIG_FIELD_CONCURRENCY_LIMIT_ERROR,
    CONFIG_FIELD_BAD_REQUEST_ERROR,
    CONFIG_FIELD_FALLBACK_ERROR,
];

pub(crate) static CUSTOM_ERRORS_WITH_MESSAGE: &[&str] =
    &[CONFIG_FIELD_PANIC_ERROR, CONFIG_FIELD_BAD_REQUEST_ERROR];

/// Configs that will be inherited if specified in root or group, but not in routes configs.
pub(crate) static ALL_INHERIT_CONFIGS: &[&str] = &[
    CONFIG_FIELD_TIMEOUT_ERROR,
    CONFIG_FIELD_CONCURRENCY_LIMIT_ERROR,
    CONFIG_FIELD_BAD_REQUEST_ERROR,
];

/// Parses config.
///
/// ```ignore
/// gserver! {
///     ...
///     config: {
///         name: value, // parses this
///     }
///     ...
///     get: {
///         config: {
///             name: value, // and this
///         }
///     }
/// }
/// ```
///
/// Each config entry will be parsed into [`ConfigEntry`].
pub(crate) fn parse_config(input: ParseStream<'_>) -> Result<Vec<ConfigEntry>> {
    let mut entries = Vec::new();

    while !input.is_empty() {
        let name: Ident = input.parse()?;

        input.parse::<Token![:]>()?;

        let value: Expr = if name.to_string() == CONFIG_FIELD_GRACEFUL_SHUTDOWN {
            parse_graceful_shutdown(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_REQUEST_ID {
            parse_request_id(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_CORS {
            parse_cors(input)?
        } else if name.to_string() == CONFIG_FIELD_LOGGING {
            parse_logging(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_TRACING {
            parse_tracing(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_METRICS {
            parse_metrics(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_OTEL {
            if !cfg!(feature = "otel") {
                return Err(syn::Error::new(
                    name.span(),
                    "`otel` requires feature `otel`",
                ));
            }
            parse_otel(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_RATE_LIMIT {
            parse_rate_limit(&name, input)?
        } else if name.to_string() == CONFIG_FIELD_TLS {
            if !cfg!(feature = "tls") {
                return Err(syn::Error::new(name.span(), "`tls` requires feature `tls`"));
            }
            parse_tls(&name, input)?
        } else {
            input.parse()?
        };

        let config = ConfigEntry::try_new(name.clone(), value)
            .map_err(|err| syn::Error::new(name.span(), err.to_string()))?;

        entries.push(config);

        crate::consume_comma(input)?;
    }

    Ok(entries)
}

/*
    // when declared without body, default to enable: true, and empty cleanup_fns.
    config: {
        graceful_shutdown: {
            enable: bool,
            cleanup_fns: [list of async fn returning ()],
        }
    }
*/
fn parse_graceful_shutdown(_ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    // Declared without a body: enabled, no cleanup functions.
    if !input.peek(syn::token::Brace) {
        return Ok(syn::parse_quote!(g_server::config::GracefulShutdown {
            enable: true,
            cleanup_fns: &[],
        }));
    }

    let content;
    syn::braced!(content in input);

    let mut enable: Option<syn::LitBool> = None;
    let mut timeout: Option<Expr> = None;
    let mut cleanup_fns: Option<Vec<syn::Path>> = None;

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                enable = Some(content.parse().map_err(|e| {
                    syn::Error::new(
                        e.span(),
                        "`enable` expects a bool literal: `true` or `false`",
                    )
                })?);
            }
            "timeout" => timeout = Some(content.parse()?),
            "cleanup_fns" => {
                let list;
                syn::bracketed!(list in content);
                let paths = syn::punctuated::Punctuated::<syn::Path, Token![,]>::parse_terminated(
                    &list,
                )
                .map_err(|e| {
                    syn::Error::new(
                        e.span(),
                        "`cleanup_fns` expects a list of paths to `async fn(Vec<Arc<dyn Any + Send + Sync>>)`",
                    )
                })?;
                cleanup_fns = Some(paths.into_iter().collect());
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("unknown `graceful_shutdown` config `{field}`"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    let enable = enable.map(|b| b.value).unwrap_or(true);
    let timeout: Expr = timeout
        .map(|t| syn::parse_quote!(std::time::Duration::from_millis(#t)))
        .unwrap_or(syn::parse_quote!(
            g_server::config::GRACEFUL_SHUTDOWN_TIMEOUT
        ));
    // Each user fn is `async fn(Vec<Arc<dyn Any + Send + Sync>>)`, which returns an
    // `impl Future`. Wrap it in a non-capturing closure so it coerces to the
    // `fn(..) -> Pin<Box<dyn Future<Output = ()>>>` pointer the struct expects.
    let wrapped = cleanup_fns
        .unwrap_or_default()
        .into_iter()
        .map(|path| -> Expr {
            syn::parse_quote!(|app_contexts| ::std::boxed::Box::pin(#path(app_contexts)))
        })
        .collect::<Vec<_>>();

    Ok(syn::parse_quote!(g_server::config::GracefulShutdown {
        enable: #enable,
        timeout: #timeout,
        cleanup_fns: &[#(#wrapped),*],
    }))
}

fn parse_request_id(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut id: Option<Expr> = None;
    let mut header: Option<Expr> = None;

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "id" => {
                let key_ident: Ident = content.parse()?;
                if key_ident.to_string() == "uuid_v4" {
                    id = Some(syn::parse_quote!(g_server::config::RequestIdType::UUIDv4));
                } else if key_ident.to_string() == "uuid_v7" {
                    id = Some(syn::parse_quote!(g_server::config::RequestIdType::UUIDv7));
                } else if key_ident.to_string() == "custom" {
                    let key_content;
                    syn::parenthesized!(key_content in content);
                    let val: syn::Path = key_content.parse()?;
                    let func = val
                        .segments
                        .last()
                        .expect("expect `fn() -> Result<crate::http::HeaderValue, String>`");
                    id = Some(syn::parse_quote!( g_server::config::RequestIdType::Custom(#func) ));
                } else {
                    return Err(syn::Error::new(
                        key_ident.span(),
                        "invalid `id` type: supported `uuid_v4`, `uuid_v7`, `fn() -> Result<crate::http::HeaderValue, String>`",
                    ));
                }
            }
            "header" => {
                let hdr = content.parse::<Expr>()?;
                match &hdr {
                    syn::Expr::Lit(expr_lit) => {
                        if let syn::Lit::Str(value) = &expr_lit.lit {
                            let value = value.value();
                            if !value
                                .chars()
                                .filter(|c| c.is_alphabetic())
                                .all(|c| c.is_lowercase())
                            {
                                return Err(syn::Error::new(
                                    hdr.span(),
                                    "`header` name must be declared as all lower-case",
                                ));
                            }
                            header = Some(
                                syn::parse_quote!(g_server::http::HeaderName::from_static(#value)),
                            );
                        }
                    }

                    syn::Expr::Path(expr_path) => {
                        let path = &expr_path
                            .path
                            .segments
                            .last()
                            .expect("expect valid const or static string");
                        header = Some(syn::parse_quote!(
                            {
                                if !#path.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_lowercase()) {
                                    panic!("g-server: `request_id` header name declaration must be all lower-case")
                                }
                                g_server::http::HeaderName::from_static(#path)
                            }
                        ))
                    }

                    _ => {
                        return Err(syn::Error::new(
                            ident.span(),
                            "`header` expects valid http header value from literal string, const, or static",
                        ));
                    }
                }
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("unknown `request_id` config `{field}`"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    match (id, header) {
        (Some(id), Some(header)) => {
            Ok(syn::parse_quote!(g_server::config::RequestId { id: #id, header: #header }))
        }
        (Some(id), None) => Ok(
            syn::parse_quote!(g_server::config::RequestId { id: #id, header: g_server::config::DEFAULT_REQUEST_ID_HEADER }),
        ),
        (None, Some(header)) => Ok(
            syn::parse_quote!(g_server::config::RequestId { id: g_server::config::RequestIdType::default(), header: #header }),
        ),
        _ => Ok(syn::parse_quote!(g_server::config::RequestId::default())),
    }
}

fn parse_cors(input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut origins = None;
    let mut methods = None;
    let mut headers = None;
    let mut exposed_headers = None;
    let mut credentials = None;
    let mut max_age = None;

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "allowed_origins" => {
                origins = Some(content.parse::<ExprArray>()?);
            }
            "allowed_methods" => {
                methods = Some(content.parse::<ExprArray>()?);
            }
            "allowed_headers" => {
                headers = Some(content.parse::<ExprArray>()?);
            }
            "exposed_headers" => {
                exposed_headers = Some(content.parse::<ExprArray>()?);
            }
            "allow_credentials" => {
                credentials = Some(content.parse::<Expr>()?);
            }
            "max_age" => {
                max_age = Some(content.parse::<Expr>()?);
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("unknown CORS option `{field}`"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    let allowed_origins = if let Some(origins) = origins {
        expr_array_to_header_values(&origins)?.to_token_stream()
    } else {
        quote! { None }
    };

    let allowed_methods = if let Some(methods_expr_arr) = methods {
        parse_cors_methods(methods_expr_arr)?
    } else {
        quote! { None }
    };

    let allowed_headers = if let Some(headers) = headers {
        expr_array_to_header_names(&headers)?.to_token_stream()
    } else {
        quote! { None }
    };

    let exposed_headers = if let Some(exposed_headers) = exposed_headers {
        expr_array_to_header_names(&exposed_headers)?.to_token_stream()
    } else {
        quote! { None }
    };

    let allow_credentials = credentials
        .map(|value| quote! { Some(#value) })
        .unwrap_or_else(|| quote! { None });

    let max_age = max_age
        .map(|value| quote! { Some(#value) })
        .unwrap_or_else(|| quote! { None });

    Ok(syn::parse_quote! {
        ::g_server::config::Cors {
            allowed_origins: #allowed_origins,

            allowed_methods: #allowed_methods,

            allowed_headers: #allowed_headers,

            exposed_headers: #exposed_headers,

            allow_credentials: #allow_credentials,
            max_age: #max_age,
        }
    })
}

fn parse_cors_methods(array: ExprArray) -> syn::Result<TokenStream2> {
    let methods = array
        .elems
        .into_iter()
        .map(|expr| {
            let Expr::Path(path) = expr else {
                return Err(syn::Error::new_spanned(
                    expr,
                    "CORS method must be an HTTP method identifier",
                ));
            };

            let Some(segment) = path.path.segments.last() else {
                return Err(syn::Error::new_spanned(
                    path,
                    "CORS method must be an HTTP method identifier",
                ));
            };

            let method = match segment.ident.to_string().as_str() {
                "GET" | "Get" | "get" => quote! { ::g_server::http::Method::GET },
                "POST" | "Post" | "post" => quote! { ::g_server::http::Method::POST },
                "PUT" | "Put" | "put" => quote! { ::g_server::http::Method::PUT },
                "DELETE" | "Delete" | "delete" => quote! { ::g_server::http::Method::DELETE },
                "PATCH" | "Patch" | "patch" => quote! { ::g_server::http::Method::PATCH },
                "HEAD" | "Head" | "head" => quote! { ::g_server::http::Method::HEAD },
                "OPTIONS" | "Options" | "options" => quote! { ::g_server::http::Method::OPTIONS },
                "CONNECT" | "Connect" | "connect" => quote! { ::g_server::http::Method::CONNECT },
                "TRACE" | "Trace" | "trace" => quote! { ::g_server::http::Method::TRACE },
                "QUERY" | "Query" | "query" => quote! { ::g_server::http::Method::QUERY },
                "ANY" | "Any" | "any" => quote! { ::g_server::http::Method::ANY },
                _ => {
                    return Err(syn::Error::new_spanned(segment, "invalid CORS HTTP method"));
                }
            };

            Ok(method)
        })
        .collect::<syn::Result<Vec<_>>>()?;

    Ok(if methods.is_empty() {
        quote! {None}
    } else {
        quote! {
            Some(vec![
                #(#methods),*
            ])
        }
    })
}

fn expr_array_to_header_values(arr: &ExprArray) -> syn::Result<Expr> {
    let strings: Vec<String> = arr
        .elems
        .iter()
        .map(|expr| match expr {
            Expr::Lit(expr_lit) => match &expr_lit.lit {
                syn::Lit::Str(s) => Ok(s.value()),
                other => Err(syn::Error::new_spanned(other, "expected a string literal")),
            },
            other => Err(syn::Error::new_spanned(other, "expected a string literal")),
        })
        .collect::<syn::Result<_>>()?;

    let expr = if !strings.is_empty() {
        syn::parse_quote! { Some(vec![#(#strings.to_string()),*].iter()
        .map(|origin| {
            origin
                .parse::<g_server::http::HeaderValue>()
                .expect("invalid CORS allowed origin")
        })
        .collect::<Vec<_>>()) }
    } else {
        syn::parse_quote! { None }
    };

    Ok(expr)
}

fn expr_array_to_header_names(arr: &ExprArray) -> syn::Result<Expr> {
    let strings: Vec<String> = arr
        .elems
        .iter()
        .map(|expr| match expr {
            Expr::Lit(expr_lit) => match &expr_lit.lit {
                syn::Lit::Str(s) => Ok(s.value()),
                other => Err(syn::Error::new_spanned(other, "expected a string literal")),
            },
            other => Err(syn::Error::new_spanned(other, "expected a string literal")),
        })
        .collect::<syn::Result<_>>()?;

    let expr = if !strings.is_empty() {
        syn::parse_quote! { Some(vec![#(#strings.to_string()),*].iter()
        .map(|origin| {
            origin
                .parse::<g_server::http::HeaderName>()
                .expect("invalid CORS allowed origin")
        })
        .collect::<Vec<_>>()) }
    } else {
        syn::parse_quote! { None }
    };

    Ok(expr)
}

const RATE_LIMIT_KEY_GLOBAL: &str = "global";
const RATE_LIMIT_KEY_IP: &str = "ip";
const RATE_LIMIT_KEY_CUSTOM: &str = "custom";

fn parse_rate_limit(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut burst_size = None;
    let mut interval = None;
    let mut with_headers = None;
    let mut key: Option<(Ident, Expr)> = None;

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "burst_size" => burst_size = Some(content.parse::<Expr>()?),
            "interval" => interval = Some(content.parse::<Expr>()?),
            "with_headers" => with_headers = Some(content.parse::<Expr>()?),
            "key" => {
                let key_ident: Ident = content.parse()?;
                if key_ident.to_string() == RATE_LIMIT_KEY_GLOBAL
                    || key_ident.to_string() == RATE_LIMIT_KEY_IP
                {
                    key = Some((key_ident, syn::parse_quote!(())));
                } else if key_ident.to_string() == RATE_LIMIT_KEY_CUSTOM {
                    let key_content;
                    syn::parenthesized!(key_content in content);
                    let val: Expr = key_content.parse()?;
                    key = Some((key_ident, val));
                } else {
                    return Err(syn::Error::new(
                        key_ident.span(),
                        "invalid `key` type: supported `global`, `ip`, `custom(Type: CustomKey)`",
                    ));
                }
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("unknown rate limit option `{field}`"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    let burst_size = if let Some(burst) = burst_size {
        match &burst {
            Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(lit_int),
                ..
            }) => {
                let b: u32 = lit_int.base10_parse()?;
                if b == 0 {
                    return Err(syn::Error::new(
                        burst.span(),
                        "`burst_size` must not be zero",
                    ));
                }
            }
            _ => return Err(syn::Error::new(burst.span(), "expects an integer")),
        };
        burst
    } else {
        return Err(syn::Error::new(
            ident.span(),
            "rate limit burst_size must not be empty",
        ));
    };

    let interval = if let Some(interval) = interval {
        match &interval {
            Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(lit_int),
                ..
            }) => {
                let p: u64 = lit_int.base10_parse()?;
                if p == 0 {
                    return Err(syn::Error::new(
                        interval.span(),
                        "`interval` must not be zero",
                    ));
                }
            }
            _ => return Err(syn::Error::new(interval.span(), "expects an integer")),
        };
        interval
    } else {
        // default to refilling token at every 100 milliseconds.
        syn::parse_quote!(100)
    };

    let with_headers = if let Some(use_headers) = with_headers {
        ConfigEntry::validate_bool(&use_headers)?;
        use_headers
    } else {
        syn::parse_quote!(false)
    };

    let mut rate_limit_key: Expr = syn::parse_quote! { g_server::config::RateLimitKey::default() };
    if let Some((ident, custom_key)) = key {
        if ident.to_string() == RATE_LIMIT_KEY_GLOBAL {
            rate_limit_key = syn::parse_quote! { g_server::config::RateLimitKey::Global };
        } else if ident.to_string() == RATE_LIMIT_KEY_CUSTOM {
            rate_limit_key =
                syn::parse_quote! { g_server::config::RateLimitKey::Custom(#custom_key) }
        }
    }

    Ok(syn::parse_quote! {
        g_server::config::RateLimit {
            burst_size: #burst_size,
            interval: #interval,
            with_headers: #with_headers,
            key: #rate_limit_key,
        }
    })
}

fn parse_tls(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut cert = None;
    let mut key = None;
    let mut redirect_from_port = None;
    let mut client_cas = None;

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "cert" => {
                let cert_expr = content.parse::<Expr>()?;
                match &cert_expr {
                    Expr::Lit(syn::ExprLit { .. }) => {}
                    Expr::Path(syn::ExprPath { .. }) => {}
                    _ => {
                        return Err(syn::Error::new(
                            cert_expr.span(),
                            "`cert` accepts literal string, static or const",
                        ));
                    }
                }
                cert = Some(cert_expr)
            }
            "key" => {
                let key_expr = content.parse::<Expr>()?;
                match &key_expr {
                    Expr::Lit(syn::ExprLit { .. }) => {}
                    Expr::Path(syn::ExprPath { .. }) => {}
                    _ => {
                        return Err(syn::Error::new(
                            key_expr.span(),
                            "`cert` accepts literal string, static or const",
                        ));
                    }
                }
                key = Some(key_expr)
            }
            "redirect_from" => {
                redirect_from_port = Some(content.parse::<Expr>()?);
            }
            "client_cas" => {
                let cas = content.parse::<ExprArray>()?;
                for ca in cas.elems.iter() {
                    match ca {
                        Expr::Lit(syn::ExprLit { .. }) => {}
                        Expr::Path(syn::ExprPath { .. }) => {}
                        _ => {
                            return Err(syn::Error::new(
                                ca.span(),
                                "client ca certs accept literal string, static or const",
                            ));
                        }
                    }
                }
                client_cas = Some(cas);
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("unknown tls config `{field}`"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    let (cert, key) = match (cert, key) {
        (Some(cert), Some(key)) => (cert, key),
        _ => {
            return Err(syn::Error::new(
                ident.span(),
                "`cert` and `key` must be present",
            ));
        }
    };

    // 1 server cannot serve public TLS and mTLS at the same time
    if redirect_from_port.is_some() && client_cas.is_some() {
        return Err(syn::Error::new(
            ident.span(),
            "`redirect_from` is only for public TLS and `client_cas` is only for mTLS, both cannot co-exist together.",
        ));
    }

    let redirect_port = if let Some(port) = redirect_from_port {
        quote! { redirect_from_port: Some(#port), }
    } else {
        quote! { redirect_from_port: None, }
    };

    let client_cas = if let Some(client_cas) = client_cas {
        if client_cas.elems.is_empty() {
            return Err(syn::Error::new(
                ident.span(),
                "`client_cas` may not be empty for mTLS configuration",
            ));
        }
        let elements = client_cas.elems.iter().map(|expr| {
            quote! {
                #expr.to_string()
            }
        });

        quote! {
            client_cas: Some(vec![
                #(#elements),*
            ])
        }
    } else {
        quote! {
            client_cas: None,
        }
    };

    Ok(syn::parse_quote! {
        g_server::config::Tls {
            cert: #cert.to_string(),
            key: #key.to_string(),
            #redirect_port
            #client_cas
        }
    })
}

fn parse_logging(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: Expr = content.parse()?;

                updates.push(quote::quote! {
                    __logging.enable = #value;
                });
            }
            "level" => {
                let level_ident: Ident = content.parse()?;
                let variant = match level_ident.to_string().as_str() {
                    "error" => quote::quote!(Error),
                    "warn" => quote::quote!(Warn),
                    "info" => quote::quote!(Info),
                    "debug" => quote::quote!(Debug),
                    "trace" => quote::quote!(Trace),
                    _ => {
                        return Err(syn::Error::new(
                            level_ident.span(),
                            "invalid tracing max level, expected: error, warn, info, debug, or trace (in order from left to right)",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __logging.level = g_server::config::LogLevel::#variant;
                });
            }
            "format" => {
                let format_ident: Ident = content.parse()?;
                let variant = match format_ident.to_string().as_str() {
                    "default" => quote::quote!(Default),
                    "pretty" => quote::quote!(Pretty),
                    "json" => quote::quote!(Json),
                    _ => {
                        return Err(syn::Error::new(
                            format_ident.span(),
                            "invalid tracing format, expected: default, pretty, or json",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __logging.format = g_server::config::LogFormat::#variant;
                });
            }
            "time_offset" => {
                let time_offset_ident: Ident = content.parse()?;
                let variant = match time_offset_ident.to_string().as_str() {
                    "utc" => quote::quote!(UTC),
                    "local" => quote::quote!(Local),
                    _ => {
                        return Err(syn::Error::new(
                            time_offset_ident.span(),
                            "invalid time offset, expected: utc or local",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __logging.time_offset = g_server::config::LogTimeOffset::#variant;
                });
            }
            "target" => {
                let target_ident: Ident = content.parse()?;
                match target_ident.to_string().as_str() {
                    "stdout" => updates.push(quote::quote! {
                        __logging.target = g_server::config::LogOutput::StdOut;
                    }),
                    "stderr" => updates.push(quote::quote! {
                        __logging.target = g_server::config::LogOutput::StdErr;
                    }),
                    "file" => {
                        let path_content;
                        syn::parenthesized!(path_content in content);

                        // Any expression evaluating to a string: literal, const, concat!(..), env!(..)
                        let path: syn::Expr = path_content.parse()?;

                        if !path_content.is_empty() {
                            return Err(
                                path_content.error("`file(..)` takes exactly one path expression")
                            );
                        }

                        updates.push(quote::quote! {
                            __logging.target = g_server::config::LogOutput::File(
                                std::path::PathBuf::from(#path)
                            );
                        });
                    }
                    _ => {
                        return Err(syn::Error::new(
                            target_ident.span(),
                            "invalid target, expected: stdout, stderr, or file(..)",
                        ));
                    }
                }
            }
            "init" => {
                let init_path: syn::Path = content.parse()?;

                updates.push(quote::quote! {
                    __logging.init_fn = |params| std::boxed::Box::pin(#init_path(params));
                });
            }
            "otel" => {
                if !cfg!(feature = "otel") {
                    return Err(syn::Error::new(
                        field.span(),
                        "`otel` requires feature `otel`",
                    ));
                }

                let otel = parse_otel_logging(&content)?;

                updates.push(quote::quote! {
                    __logging.otel = Some(#otel);
                });
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!(
                        "invalid `{ident}` config, expected: enable, level, format, time_offset, target, or init"
                    ),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(syn::parse_quote! {
        {
            let mut __logging = g_server::config::Logging::default();

            #(#updates)*

            __logging
        }
    })
}

fn parse_tracing(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: Expr = content.parse()?;

                updates.push(quote::quote! {
                    __tracing.enable = #value;
                });
            }
            "level" => {
                let level_ident: Ident = content.parse()?;
                let variant = match level_ident.to_string().as_str() {
                    "error" => quote::quote!(Error),
                    "warn" => quote::quote!(Warn),
                    "info" => quote::quote!(Info),
                    "debug" => quote::quote!(Debug),
                    "trace" => quote::quote!(Trace),
                    _ => {
                        return Err(syn::Error::new(
                            level_ident.span(),
                            "invalid tracing max level, expected: error, warn, info, debug, or trace (in order from left to right)",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __tracing.level = g_server::config::LogLevel::#variant;
                });
            }
            "format" => {
                let format_ident: Ident = content.parse()?;
                let variant = match format_ident.to_string().as_str() {
                    "default" => quote::quote!(Default),
                    "pretty" => quote::quote!(Pretty),
                    "json" => quote::quote!(Json),
                    _ => {
                        return Err(syn::Error::new(
                            format_ident.span(),
                            "invalid tracing format, expected: default, pretty, or json",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __tracing.format = g_server::config::LogFormat::#variant;
                });
            }
            "time_offset" => {
                let time_offset_ident: Ident = content.parse()?;
                let variant = match time_offset_ident.to_string().as_str() {
                    "utc" => quote::quote!(UTC),
                    "local" => quote::quote!(Local),
                    _ => {
                        return Err(syn::Error::new(
                            time_offset_ident.span(),
                            "invalid time offset, expected: utc or local",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __tracing.time_offset = g_server::config::LogTimeOffset::#variant;
                });
            }
            "target" => {
                let target_ident: Ident = content.parse()?;
                match target_ident.to_string().as_str() {
                    "stdout" => updates.push(quote::quote! {
                        __tracing.target = g_server::config::LogOutput::StdOut;
                    }),
                    "stderr" => updates.push(quote::quote! {
                        __tracing.target = g_server::config::LogOutput::StdErr;
                    }),
                    "file" => {
                        let path_content;
                        syn::parenthesized!(path_content in content);

                        // Any expression evaluating to a string: literal, const, concat!(..), env!(..)
                        let path: syn::Expr = path_content.parse()?;

                        if !path_content.is_empty() {
                            return Err(
                                path_content.error("`file(..)` takes exactly one path expression")
                            );
                        }

                        updates.push(quote::quote! {
                            __tracing.target = g_server::config::LogOutput::File(
                                std::path::PathBuf::from(#path)
                            );
                        });
                    }
                    _ => {
                        return Err(syn::Error::new(
                            target_ident.span(),
                            "invalid target, expected: stdout, stderr, or file(..)",
                        ));
                    }
                }
            }
            "capture_log" => {
                let capture_log: Expr = content.parse()?;
                updates.push(quote::quote! {
                    __tracing.capture_log = #capture_log;
                });
            }
            "correlation_id" => {
                let corr_id_ident: Ident = content.parse()?;
                let value = match corr_id_ident.to_string().as_str() {
                    "uuid_v4" => quote::quote!(g_server::config::CorrelationId::default()),
                    "uuid_v7" => quote::quote!(g_server::config::CorrelationId::new_uuid_v7()),
                    "custom" => {
                        let key_content;
                        syn::parenthesized!(key_content in content);
                        let func: syn::Path = key_content.parse()?;
                        quote::quote!(g_server::config::CorrelationId::new_custom(#func))
                    }
                    _ => {
                        return Err(syn::Error::new(
                            corr_id_ident.span(),
                            "invalid `id` type: supported `uuid_v4`, `uuid_v7`, `custom(fn() -> Result<crate::http::HeaderValue, String>)`",
                        ));
                    }
                };

                updates.push(quote::quote! {
                    __tracing.correlation_id = #value;
                });
            }
            "otel" => {
                if !cfg!(feature = "otel") {
                    return Err(syn::Error::new(
                        field.span(),
                        "`otel` requires feature `otel`",
                    ));
                }

                let otel = parse_otel_tracing(&content)?;

                updates.push(quote::quote! {
                    __tracing.otel = Some(#otel);
                });
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!(
                        "invalid `{ident}` config, expected: enable, level, format, time_offset, target, capture_log or correlation_id"
                    ),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(syn::parse_quote! {
        {
            let mut __tracing = g_server::config::Tracing::default();

            #(#updates)*

            __tracing
        }
    })
}

/*
metrics: {
    system: {
        enable: bool,
        refresh_duration: 1000,
        cpu_usage: {
            enable: bool,
            name: static str,
            labels: [(static str, static str)]
        },
        memory_usage: {..},
        memory_avail: {..},
        disk_usage: {..},
        disk_avail: {..},
        network_received: {..},
        network_sent: {..},
    }
}

{..} means same as above
*/
fn parse_metrics(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;

        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: Expr = content.parse()?;

                updates.push(quote::quote! {
                    __metrics.enable = #value;
                });
            }
            "system" => {
                let system = parse_system_metrics(ident, &content)?;

                updates.push(quote::quote! {
                    __metrics.system_metrics = #system;
                });
            }
            "app" => {
                let app = parse_app_metrics(ident, &content)?;

                updates.push(quote::quote! {
                    __metrics.app_metrics = #app;
                });
            }
            "prometheus" => {
                if !cfg!(feature = "prometheus") {
                    return Err(syn::Error::new(
                        field.span(),
                        "`prometheus` config requires feature `prometheus`",
                    ));
                }

                let prometheus = parse_prometheus(ident, &content)?;

                updates.push(quote::quote! {
                    __metrics.prometheus = #prometheus;
                });
            }
            "init" => {
                let init_path: syn::Path = content.parse()?;

                updates.push(quote::quote! {
                    __metrics.init_fn = Some(|| std::boxed::Box::pin(#init_path()));
                });
            }
            "otel" => {
                if !cfg!(feature = "otel") {
                    return Err(syn::Error::new(
                        field.span(),
                        "`otel` requires feature `otel`",
                    ));
                }

                let otel = parse_otel_metrics(&content)?;

                updates.push(quote::quote! {
                    __metrics.otel = Some(#otel);
                });
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("invalid `{ident}` config, expected: system, app or prometheus"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(syn::parse_quote! {
        {
            let mut __metrics = g_server::config::Metrics::default();

            #(#updates)*

            __metrics
        }
    })
}

fn parse_system_metrics(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: syn::LitBool = content.parse()?;

                updates.push(quote::quote! {
                    __system.enable = #value;
                });
            }
            "refresh_duration" => {
                let value: syn::LitInt = content.parse()?;
                let millis = value.base10_parse::<u64>()?;

                updates.push(quote::quote! {
                    __system.refresh_duration =
                        ::std::time::Duration::from_millis(#millis);
                });
            }
            "cpu_usage" | "memory_usage" | "memory_avail" | "disk_usage" | "disk_avail"
            | "network_received" | "network_sent" => {
                updates.extend(parse_metrics_config(&field, &content)?);
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("invalid `{ident}` metrics config"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(syn::parse_quote! {
        {
            let mut __system = g_server::config::SystemMetrics::default();

            #(#updates)*

            __system
        }
    })
}

/*
    metrics: {
        system: ...
        app: {
            enable: bool
            request_latency: {
                enable: bool
                name: string
                label_name: {
                    method: string
                    route: string
                    status: string
                }
            }
            requests_count: {
                enable: bool
                name: string
                label_name: {
                    method: string
                    route: string
                    status: string
                }
            }
            active_requests: {
                enable: bool
                name: string
            }
            request_body_size: {
                enable: bool
                name: string
                label_name: {
                    method: string
                    route: string
                }
            }
            response_body_size: {
                enable: bool
                name: string
                label_name: {
                    method: string
                    route: string
                    status: string
                }
            }
        }
    }
*/
/// Label fields each app metric accepts in `label_name`.
/// An empty slice means the metric has no `label_name` option.
fn allowed_label_names(metric: &str) -> &'static [&'static str] {
    match metric {
        "request_latency" | "requests_count" | "response_body_size" => {
            &["method", "route", "status"]
        }
        "request_body_size" => &["method", "route"],
        _ => &[],
    }
}

fn parse_app_metrics(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: syn::LitBool = content.parse()?;

                updates.push(quote::quote! {
                    __app.enable = #value;
                });
            }
            "request_latency" | "requests_count" | "active_requests" | "request_body_size"
            | "response_body_size" => {
                updates.extend(parse_app_metric_config(&field, &content)?);
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("invalid `{ident}` app metrics config"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(syn::parse_quote! {
        {
            let mut __app = g_server::config::AppMetrics::default();

            #(#updates)*

            __app
        }
    })
}

/// Parses one app metric block: `{ enable: bool, name: "..", label_name: { .. } }`
fn parse_app_metric_config(
    metric: &Ident,
    input: ParseStream<'_>,
) -> Result<Vec<proc_macro2::TokenStream>> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: syn::LitBool = content.parse()?;

                updates.push(quote::quote! {
                    __app.#metric.enable = #value;
                });
            }
            "name" => {
                let value: syn::LitStr = content.parse()?;

                updates.push(quote::quote! {
                    __app.#metric.name = #value;
                });
            }
            "label_name" => {
                updates.extend(parse_app_label_name(metric, &field, &content)?);
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("invalid `{metric}` metrics config"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(updates)
}

/// Parses `label_name: { method: "..", route: "..", status: ".." }`,
/// rejecting labels the metric doesn't support.
fn parse_app_label_name(
    metric: &Ident,
    label_name_key: &Ident,
    input: ParseStream<'_>,
) -> Result<Vec<proc_macro2::TokenStream>> {
    let allowed = allowed_label_names(&metric.to_string());

    if allowed.is_empty() {
        return Err(syn::Error::new(
            label_name_key.span(),
            format!("`{metric}` does not support `label_name`"),
        ));
    }

    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let label: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        if !allowed.contains(&label.to_string().as_str()) {
            return Err(syn::Error::new(
                label.span(),
                format!(
                    "invalid `{metric}` label name `{label}`, expected one of: {}",
                    allowed.join(", ")
                ),
            ));
        }

        let value: syn::LitStr = content.parse()?;

        // `label` matches the `LabelName` field name (method / route / status).
        updates.push(quote::quote! {
            __app.#metric.label_name.#label = #value;
        });

        crate::consume_comma(&content)?;
    }

    Ok(updates)
}

fn parse_metrics_config(
    ident: &Ident,
    input: ParseStream<'_>,
) -> Result<Vec<proc_macro2::TokenStream>> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();
    let metric = ident;

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: syn::LitBool = content.parse()?;

                updates.push(quote::quote! {
                    __system.#metric.enable = #value;
                });
            }
            "name" => {
                let value: syn::LitStr = content.parse()?;

                updates.push(quote::quote! {
                    __system.#metric.name = #value;
                });
            }
            "labels" => {
                let labels_content;
                syn::bracketed!(labels_content in content);

                let mut labels = Vec::new();

                while !labels_content.is_empty() {
                    let pair;
                    syn::parenthesized!(pair in labels_content);

                    let key: syn::LitStr = pair.parse()?;
                    pair.parse::<Token![,]>()?;
                    let value: syn::LitStr = pair.parse()?;

                    if !pair.is_empty() {
                        return Err(pair.error("expected a label key and value"));
                    }

                    labels.push((key, value));
                    crate::consume_comma(&labels_content)?;
                }

                let labels = labels.iter().map(|(key, value)| {
                    quote::quote! { (#key, (#value).into()) }
                });

                updates.push(quote::quote! {
                    __system.#metric.labels = vec![#(#labels),*];
                });
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("invalid `{metric}` metrics config"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    if updates.is_empty()
        && (ident.to_string() == "network_received" || ident.to_string() == "network_sent")
    {
        updates.push(quote! {
            __system.#metric.enable = true;
        });
        updates.push(quote! {
            __system.#metric.name = "system.network.io";
        });
        if ident.to_string() == "network_received" {
            updates.push(quote! {
                __system.#metric.labels = [("network.io.direction", "receive".into())].into();
            });
        } else if ident.to_string() == "network_sent" {
            updates.push(quote! {
                __system.#metric.labels = [("network.io.direction", "transmit".into())].into();
            });
        } else {
            return Err(syn::Error::new(ident.span(), "invalid metrics configs"));
        }
    }

    Ok(updates)
}

fn parse_prometheus(ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut updates = Vec::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        match field.to_string().as_str() {
            "enable" => {
                let value: syn::LitBool = content.parse()?;
                updates.push(quote::quote! {
                    __prometheus.enable = #value;
                });
            }
            "endpoint" => {
                let value: Expr = content.parse()?;
                updates.push(quote::quote! {
                    __prometheus.endpoint = #value;
                });
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    format!("invalid `{ident}` config"),
                ));
            }
        }

        crate::consume_comma(&content)?;
    }

    Ok(syn::parse_quote! {
        Some({
            let mut __prometheus = g_server::config::Prometheus::default();
            #(#updates)*
            __prometheus
        })
    })
}

/*
otel: {
    enable: true,

    service_name: "my-app",
    service_version: "1.2.0",
    environment: "production",

    // Shared OTLP exporter settings.
    headers: {
        "Authorization": "Bearer my-token",
        "X-Tenant-ID": "tenant-123",
    },
    timeout: 5000,

    resource_attributes: {
        "deployment.region": "ap-southeast-1",
        "team": "platform",
    },

    // Batch span processor settings.
    buffered: true,
    scheduled_delay: 5000,
    export_timeout: 5000,
    max_queue_size: 2048,
    max_export_batch_size: 512,
    flush_timeout: 15000,

    transport: grpc,

    logging: {
        enable: true,
        endpoint: "http://localhost:4317",
    },

    tracing: {
        enable: true,
        endpoint: "http://localhost:4317",
        sampling_strategy: parent_based_trace_id_ratio(0.5),
    },

    metrics: {
        enable: true,
        endpoint: "http://localhost:4317",
        export_interval: 60000,
        temporality: cumulative,

        aggregation: {
            boundaries: [
                0.005,
                0.01,
                0.025,
                0.05,
                0.1,
                0.25,
                0.5,
                1.0,
                2.5,
            ],
            record_min_max: true,
        },
    },
}
*/
pub(crate) fn parse_otel(_ident: &Ident, input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut assignments = Vec::<(Ident, Expr)>::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        let value = match field.to_string().as_str() {
            "service_name" => content.parse::<Expr>()?,
            "service_version" | "environment" => {
                let value: Expr = content.parse()?;
                syn::parse_quote!(Some(#value))
            }
            _ => {
                return Err(syn::Error::new(field.span(), "invalid OTel config field"));
            }
        };

        assignments.push((field, value));
        crate::consume_comma(&content)?;
    }

    let assignments = assignments.iter().map(|(field, value)| {
        quote::quote! {
            config.#field = #value;
        }
    });

    Ok(syn::parse_quote! {
        {
            let mut config = g_server::config::OTel::default();
            #(#assignments)*
            config
        }
    })
}

fn parse_otel_logging(input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut assignments = Vec::<(Ident, Expr)>::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        let value = match field.to_string().as_str() {
            "enable" => content.parse::<Expr>()?,
            "endpoint" => {
                let endpoint: Expr = content.parse()?;
                syn::parse_quote!(Some(#endpoint))
            }
            "transport" => {
                let transport: Ident = content.parse()?;

                match transport.to_string().as_str() {
                    "http" => syn::parse_quote!(g_server::config::OTelTransport::Http),
                    "grpc" => syn::parse_quote!(g_server::config::OTelTransport::Grpc),
                    _ => {
                        return Err(syn::Error::new(
                            transport.span(),
                            "invalid OTel transport, expected: http or grpc",
                        ));
                    }
                }
            }
            "headers" => parse_otel_string_pairs(&content, true)?,
            "resource_attributes" => parse_otel_string_pairs(&content, false)?,
            "scheduled_delay" | "export_timeout" | "flush_timeout" => {
                let millis: Expr = content.parse()?;
                syn::parse_quote!(std::time::Duration::from_millis(#millis))
            }
            // "buffered" => content.parse::<Expr>()?, // false -> SimpleLogProcessor can't process logs in tokio context
            "max_queue_size" | "max_export_batch_size" => content.parse::<Expr>()?,
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    "invalid OTel logging config field",
                ));
            }
        };

        assignments.push((field, value));
        crate::consume_comma(&content)?;
    }

    let assignments = assignments.iter().map(|(field, value)| {
        quote::quote! {
            config.#field = #value;
        }
    });

    Ok(syn::parse_quote! {
        {
            let mut config = g_server::config::OTelLogging::default();
            #(#assignments)*
            config
        }
    })
}

fn parse_otel_tracing(input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut assignments = Vec::<(Ident, Expr)>::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        let value = match field.to_string().as_str() {
            "enable" => content.parse::<Expr>()?,
            "endpoint" => {
                let endpoint: Expr = content.parse()?;
                syn::parse_quote!(Some(#endpoint))
            }
            "sampling_strategy" => parse_otel_sampling_strategy(&content)?,
            "distributed" => content.parse::<Expr>()?,
            "transport" => {
                let transport: Ident = content.parse()?;

                match transport.to_string().as_str() {
                    "http" => syn::parse_quote!(g_server::config::OTelTransport::Http),
                    "grpc" => syn::parse_quote!(g_server::config::OTelTransport::Grpc),
                    _ => {
                        return Err(syn::Error::new(
                            transport.span(),
                            "invalid OTel transport, expected: http or grpc",
                        ));
                    }
                }
            }
            "headers" => parse_otel_string_pairs(&content, true)?,
            "resource_attributes" => parse_otel_string_pairs(&content, false)?,
            "scheduled_delay" | "export_timeout" | "flush_timeout" => {
                let millis: Expr = content.parse()?;
                syn::parse_quote!(std::time::Duration::from_millis(#millis))
            }
            // "buffered" => content.parse::<Expr>()?, // false -> SimpleSpanProcessor can't process logs in tokio context
            "max_queue_size" | "max_export_batch_size" => content.parse::<Expr>()?,
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    "invalid OTel tracing config field",
                ));
            }
        };

        assignments.push((field, value));
        crate::consume_comma(&content)?;
    }

    let assignments = assignments.iter().map(|(field, value)| {
        quote::quote! {
            config.#field = #value;
        }
    });

    Ok(syn::parse_quote! {
        {
            let mut config = g_server::config::OTelTracing::default();
            #(#assignments)*
            config
        }
    })
}

fn parse_otel_metrics(input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut assignments = Vec::<(Ident, Expr)>::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        let value = match field.to_string().as_str() {
            "enable" => content.parse::<Expr>()?,
            "endpoint" => {
                let endpoint: Expr = content.parse()?;
                syn::parse_quote!(Some(#endpoint))
            }
            "temporality" => {
                let temporality: Ident = content.parse()?;

                match temporality.to_string().as_str() {
                    "cumulative" => {
                        syn::parse_quote!(g_server::config::Temporality::Cumulative)
                    }
                    "delta" => {
                        syn::parse_quote!(g_server::config::Temporality::Delta)
                    }
                    _ => {
                        return Err(syn::Error::new(
                            temporality.span(),
                            "invalid metrics temporality, expected: cumulative or delta",
                        ));
                    }
                }
            }
            "aggregation" => parse_otel_metrics_aggregation(&content)?,
            "transport" => {
                let transport: Ident = content.parse()?;

                match transport.to_string().as_str() {
                    "http" => syn::parse_quote!(g_server::config::OTelTransport::Http),
                    "grpc" => syn::parse_quote!(g_server::config::OTelTransport::Grpc),
                    _ => {
                        return Err(syn::Error::new(
                            transport.span(),
                            "invalid OTel transport, expected: http or grpc",
                        ));
                    }
                }
            }
            "headers" => parse_otel_string_pairs(&content, true)?,
            "resource_attributes" => parse_otel_string_pairs(&content, false)?,
            "scheduled_delay" | "export_timeout" | "flush_timeout" => {
                let millis: Expr = content.parse()?;
                syn::parse_quote!(std::time::Duration::from_millis(#millis))
            }
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    "invalid OTel metrics config field",
                ));
            }
        };

        assignments.push((field, value));
        crate::consume_comma(&content)?;
    }

    let assignments = assignments.iter().map(|(field, value)| {
        quote::quote! {
            config.#field = #value;
        }
    });

    Ok(syn::parse_quote! {
        {
            let mut config = g_server::config::OTelMetrics::default();
            #(#assignments)*
            config
        }
    })
}

fn parse_otel_sampling_strategy(input: ParseStream<'_>) -> Result<Expr> {
    let strategy: Ident = input.parse()?;

    match strategy.to_string().as_str() {
        "always_on" => Ok(syn::parse_quote!(
            g_server::config::OTelTracingSamplingStrategy::AlwaysOn
        )),
        "always_off" => Ok(syn::parse_quote!(
            g_server::config::OTelTracingSamplingStrategy::AlwaysOff
        )),
        "parent_based_always_on" => Ok(syn::parse_quote!(
            g_server::config::OTelTracingSamplingStrategy::ParentBasedAlwaysOn
        )),
        "parent_based_always_off" => Ok(syn::parse_quote!(
            g_server::config::OTelTracingSamplingStrategy::ParentBasedAlwaysOff
        )),
        "trace_id_ratio" | "parent_based_trace_id_ratio" => {
            let content;
            syn::parenthesized!(content in input);

            let ratio: Expr = content.parse()?;

            if !content.is_empty() {
                return Err(content.error("unexpected tokens in sampling strategy"));
            }

            match strategy.to_string().as_str() {
                "trace_id_ratio" => Ok(syn::parse_quote!(
                    g_server::config::OTelTracingSamplingStrategy::TraceIdRatio(#ratio)
                )),
                _ => Ok(syn::parse_quote!(
                    g_server::config::OTelTracingSamplingStrategy::ParentBasedTraceIdRatio(#ratio)
                )),
            }
        }
        _ => Err(syn::Error::new(
            strategy.span(),
            "invalid OTel tracing sampling strategy",
        )),
    }
}

fn parse_otel_metrics_aggregation(input: ParseStream<'_>) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut assignments = Vec::<(Ident, Expr)>::new();

    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;

        let value = match field.to_string().as_str() {
            "boundaries" => {
                let array: syn::ExprArray = content.parse()?;
                let elements = array.elems.iter();
                syn::parse_quote!(vec![#(#elements),*])
            }
            "record_min_max" => content.parse::<Expr>()?,
            _ => {
                return Err(syn::Error::new(
                    field.span(),
                    "invalid bucket histogram config field",
                ));
            }
        };

        assignments.push((field, value));
        crate::consume_comma(&content)?;
    }

    let assignments = assignments.iter().map(|(field, value)| {
        quote::quote! {
            config.#field = #value;
        }
    });

    Ok(syn::parse_quote! {
        {
            let mut config = g_server::config::BucketHistogram::default();
            #(#assignments)*
            Some(config)
        }
    })
}

fn parse_otel_string_pairs(input: ParseStream<'_>, owned_values: bool) -> Result<Expr> {
    let content;
    syn::braced!(content in input);

    let mut keys = Vec::<Expr>::new();
    let mut values = Vec::<Expr>::new();

    while !content.is_empty() {
        let key: Expr = content.parse()?;
        content.parse::<Token![:]>()?;
        let value: Expr = content.parse()?;

        keys.push(key);
        values.push(value);

        crate::consume_comma(&content)?;
    }

    if owned_values {
        Ok(syn::parse_quote! {
            Some(vec![
                #(
                    (String::from(#keys), String::from(#values))
                ),*
            ])
        })
    } else {
        Ok(syn::parse_quote! {
            Some(vec![
                #(
                    (#keys, #values)
                ),*
            ])
        })
    }
}

/// validate config entries that depend on other config entries.
// fn validate_dependent_fields(entries: &[ConfigEntry]) -> Result<()> {
//     let pairs = [
//         (CONFIG_FIELD_TIMEOUT_ERROR, CONFIG_FIELD_TIMEOUT),
//         (CONFIG_FIELD_CONCURRENCY_LIMIT_ERROR, CONFIG_FIELD_CONCURRENCY_LIMIT),
//     ];

//     for (dependent, required) in pairs {
//         if let Some(entry) = entries.iter().find(|e| e.name == dependent) {
//             if !entries.iter().any(|e| e.name == required) {
//                 return Err(syn::Error::new(
//                     entry.name.span(),
//                     format!("`{dependent}` requires `{required}` to also be set"),
//                 ));
//             }
//         }
//     }

//     Ok(())
// }

/// Generation function for global config.
pub(crate) fn generate_global_config(entries: &[ConfigEntry]) -> TokenStream2 {
    let assignments = entries.iter().map(|entry| {
        let field = &entry.name;

        let value = &entry.value;

        if CUSTOM_ERRORS.contains(&field.to_string().as_str()) {
            if let Expr::Call(call) = value
                && let Expr::Path(p) = &*call.func
            {
                match p.path.get_ident().map(|i| i.to_string()).as_deref() {
                    Some("Json") | Some("json") => {
                        let err_resp: &Expr = &call.args.get(0).expect(
                            format!(
                                "root config field `{}` requires value of `json(g_server::Response<T: ::serde::Serialize>)`", &field.to_string().as_str()
                            )
                            .as_str(),
                        );
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                global_config.#field = Some(|err: &str| Into::<Response<_>>::into(#err_resp).err_msg(err).into_axum_json());
                            }
                        } else {
                            return quote! {
                                global_config.#field = Some(|| Into::<Response<_>>::into(#err_resp).into_axum_json());
                            }
                        }
                    }
                    Some("Text") | Some("String") | Some("text") | Some("string") => {
                        let err_resp: &Expr = &call.args.get(0).expect(
                            format!(
                                "root config field `{}` requires value of `text(g_server::Response<T: Display>)`, or `string(...)`", &field.to_string().as_str()
                            )
                            .as_str(),
                        );
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                global_config.#field = Some(|err: &str| Into::<Response<_>>::into(#err_resp).err_msg(err).into_axum_string());
                            }
                        } else {
                            return quote! {
                                global_config.#field = Some(|| Into::<Response<_>>::into(#err_resp).into_axum_string());
                            }
                        }
                    },
                    Some("Html") | Some("html") => {
                        let err_resp: &Expr = &call.args.get(0).expect(
                            format!(
                                "root config field `{}` requires value of `html(g_server::Response<T: Display>)`", &field.to_string().as_str()
                            )
                            .as_str(),
                        );
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                global_config.#field = Some(|err: &str| Into::<Response<_>>::into(#err_resp).err_msg(err).into_axum_html());
                            }
                        } else {
                            return quote! {
                                global_config.#field = Some(|| Into::<Response<_>>::into(#err_resp).into_axum_html());
                            }
                        }
                    },
                    _ => {
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                global_config.#field = Some(|_: &str| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                            }
                        } else {
                            return quote! {
                                global_config.#field = Some(|| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                            }
                        }
                    }
                }
            }

            if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                return quote! {
                    global_config.#field = Some(|_: &str| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                }
            } else {
                return quote! {
                    global_config.#field = Some(|| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                }
            }
        }

        if field.to_string() == CONFIG_FIELD_RATE_LIMIT {
            return quote! {
                let mut global_config = global_config.with_rate_limit(#value);
            }
        }

        quote! {
            global_config.#field = (#value).into();
        }
    });

    quote! {
        let mut global_config = g_server::Config::empty();
        #(#assignments)*
    }
}

/// Generation function for route config.
pub(crate) fn generate_route_config(entries: &[ConfigEntry]) -> TokenStream2 {
    let assignments = entries.iter().map(|entry| {
        let field = &entry.name;

        let value = &entry.value;

        if CUSTOM_ERRORS.contains(&field.to_string().as_str()) {
            if let Expr::Call(call) = value
                && let Expr::Path(p) = &*call.func
            {
                match p.path.get_ident().map(|i| i.to_string()).as_deref() {
                    Some("Json") | Some("json") => {
                        let err_resp: &Expr = &call.args.get(0).expect(
                            format!(
                                "root config field `{}` requires value of `json(g_server::Response<T: ::serde::Serialize>)`", &field.to_string().as_str()
                            )
                            .as_str(),
                        );
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                config.#field = Some(|err: &str| Into::<Response<_>>::into(#err_resp).err_msg(err).into_axum_json());
                            }
                        } else {
                            return quote! {
                                config.#field = Some(|| Into::<Response<_>>::into(#err_resp).into_axum_json());
                            }
                        }
                    }
                    Some("Text") | Some("String") | Some("text") | Some("string") => {
                        let err_resp: &Expr = &call.args.get(0).expect(
                            format!(
                                "root config field `{}` requires value of `text(g_server::Response<T: Display>)`, or `string(...)`", &field.to_string().as_str()
                            )
                            .as_str(),
                        );
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                config.#field = Some(|err: &str| Into::<Response<_>>::into(#err_resp).err_msg(err).into_axum_string());
                            }
                        } else {
                            return quote! {
                                config.#field = Some(|| Into::<Response<_>>::into(#err_resp).into_axum_string());
                            }
                        }
                    },
                    Some("Html") | Some("html") => {
                        let err_resp: &Expr = &call.args.get(0).expect(
                            format!(
                                "root config field `{}` requires value of `html(g_server::Response<T: Display>)`", &field.to_string().as_str()
                            )
                            .as_str(),
                        );
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                config.#field = Some(|err: &str| Into::<Response<_>>::into(#err_resp).err_msg(err).into_axum_html());
                            }
                        } else {
                            return quote! {
                                config.#field = Some(|| Into::<Response<_>>::into(#err_resp).into_axum_html());
                            }
                        }
                    },
                    _ => {
                        if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                            return quote! {
                                config.#field = Some(|_: &str| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                            }
                        } else {
                            return quote! {
                                config.#field = Some(|| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                            }
                        }
                    }
                }
            }

            if CUSTOM_ERRORS_WITH_MESSAGE.contains(&field.to_string().as_str()) {
                return quote! {
                    config.#field = Some(|_: &str| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                }
            } else {
                return quote! {
                    config.#field = Some(|| g_server::Response::<()>::from((g_server::StatusCode::INTERNAL_SERVER_ERROR, (), ())).into_axum_empty());
                }
            }
        }

        if field.to_string() == CONFIG_FIELD_RATE_LIMIT {
            return quote! {
                let mut config = config.with_rate_limit(#value);
            }
        }

        quote! {
            config.#field = (#value).into();
        }
    });

    quote! {
        let mut config = g_server::Config::empty();
        #(#assignments)*
    }
}

/// Represents config entry.
///
/// ```ignore
/// gserver! {
///     ...
///     config: {
///         name: value,
///         ...
///     }
///     ...
///
///     get: {
///         config: {
///             name: value,
///             ...
///         },
///         ...
///     }
/// }
/// ```
///
/// `name` is from supported configs, from [`Compression`].
///
/// `value` is from supported value for each config entry.
///
/// This config entry will be mapped into `g_server::Config`.
#[derive(Clone)]
pub(crate) struct ConfigEntry {
    pub(crate) name: Ident,
    pub(crate) value: Expr,
}

impl ConfigEntry {
    pub(crate) fn try_new(name: Ident, mut value: Expr) -> Result<Self> {
        match name.to_string().as_str() {
            CONFIG_FIELD_TIMEOUT => Self::validate_integer(&value),
            CONFIG_FIELD_CONCURRENCY_LIMIT => Self::validate_integer(&value),
            CONFIG_FIELD_BODY_LIMIT => Self::validate_integer(&value),
            CONFIG_FIELD_COMPRESSION => Self::validate_compression(&mut value),
            CONFIG_FIELD_NORMALIZE_ENDPOINT => Self::validate_bool(&value),
            CONFIG_FIELD_GRACEFUL_SHUTDOWN => Ok(()),
            CONFIG_FIELD_REQUEST_ID => Ok(()),
            CONFIG_FIELD_CORS => Ok(()),
            CONFIG_FIELD_RATE_LIMIT => Ok(()),

            CONFIG_FIELD_TLS => Ok(()),

            CONFIG_FIELD_LOGGING => Ok(()),
            CONFIG_FIELD_TRACING => Ok(()),
            CONFIG_FIELD_METRICS => Ok(()),

            CONFIG_FIELD_OTEL => Ok(()),

            // file configs validations
            CONFIG_FIELD_FILE_DIR | CONFIG_FIELD_FILE_FALLBACK_FILE => {
                Self::validate_string(&value)
            }
            CONFIG_FIELD_FILE_EMBED => Self::validate_bool(&value),

            // custom errors validations
            CONFIG_FIELD_PANIC_ERROR
            | CONFIG_FIELD_TIMEOUT_ERROR
            | CONFIG_FIELD_CONCURRENCY_LIMIT_ERROR
            | CONFIG_FIELD_BAD_REQUEST_ERROR
            | CONFIG_FIELD_FALLBACK_ERROR => Self::validate_custom_errors(&value),

            _ => Err(syn::Error::new(
                name.span(),
                format!("unknown config `{}`", name),
            )),
        }?;

        Ok(Self { name, value })
    }

    fn validate_integer(value: &Expr) -> Result<()> {
        match value {
            Expr::Lit(expr) if matches!(&expr.lit, syn::Lit::Int(_)) => Ok(()),

            _ => Err(syn::Error::new(value.span(), "expects an integer")),
        }
    }

    fn validate_string(value: &Expr) -> Result<()> {
        match value {
            Expr::Lit(expr) if matches!(&expr.lit, syn::Lit::Str(_)) => Ok(()),

            _ => Err(syn::Error::new(value.span(), "expects a string")),
        }
    }

    fn validate_compression(value: &mut Expr) -> Result<()> {
        let value_str = value.to_token_stream().to_string();
        let c = Compression::from_str(value_str.as_str())
            .map_err(|err| syn::Error::new(Span::call_site(), err))?;
        let c_ident = syn::Ident::new(c.to_string().as_str(), Span::call_site());
        *value = syn::parse2(quote! { g_server::Compression::#c_ident })?;

        Ok(())
    }

    fn validate_bool(value: &Expr) -> Result<()> {
        match value {
            Expr::Lit(expr) if matches!(&expr.lit, syn::Lit::Bool(_)) => Ok(()),

            _ => Err(syn::Error::new(value.span(), "expects a boolean")),
        }
    }

    fn validate_custom_errors(value: &Expr) -> Result<()> {
        if let Expr::Call(call) = value
            && let Expr::Path(p) = &*call.func
        {
            match p.path.get_ident().map(|i| i.to_string()).as_deref() {
                Some("Json") | Some("json") => {}
                Some("Text") | Some("String") | Some("text") | Some("string") => {}
                Some("Html") | Some("html") => {}
                _ => {
                    return Err(syn::Error::new(
                        value.span(),
                        "expected values: json(T), text(T), html(T), or ()",
                    ));
                }
            }
        } else {
            return Err(syn::Error::new(
                value.span(),
                "invalid custom errors values, expected values: json(T), text(T), html(T)",
            ));
        }

        Ok(())
    }
}

// COMPRESSION config
// --------------------------------------------------------------

#[derive(Clone, Copy)]
pub(crate) enum Compression {
    Deflate,
    Gzip,
    Brotli,
    Zstd,
    All,
}

impl Compression {
    pub(crate) fn display_list() -> String {
        String::from("deflate, gzip, brotli, zstd, all")
    }
}

impl Display for Compression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Deflate => write!(f, "Deflate"),
            Self::Gzip => write!(f, "Gzip"),
            Self::Brotli => write!(f, "Brotli"),
            Self::Zstd => write!(f, "Zstd"),
            Self::All => write!(f, "All"),
        }
    }
}

impl FromStr for Compression {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "Deflate" | "deflate" => Ok(Self::Deflate),
            "Gzip" | "gzip" => Ok(Self::Gzip),
            "Brotli" | "brotli" => Ok(Self::Brotli),
            "Zstd" | "zstd" => Ok(Self::Zstd),
            "All" | "all" => Ok(Self::All),
            other => Err(format!(
                "`{}` is invalid/unsupported compression method, supported: {}",
                other,
                Self::display_list()
            )),
        }
    }
}
