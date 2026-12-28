use super::super::super::utils::consume_comma;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, Ident, Lit, Token, Type, braced, parenthesized,
    parse::{Parse, ParseStream, Parser},
};

use super::super::super::types::{
    bool_expr::BoolExpr, duration_expr::DurationExpr, uint_expr::UIntExpr,
};

/// Parses(after `rate_limit:`):
///
/// ```ignore
/// rate_limit: {
///     burst_size:...,
///     interval:...,
///     with_headers:...,
///     key:...,
/// }
/// ```
///
/// Comma delimiter is optional. Repeated keys overwrite.
///
/// It parses into:
/// ```rust,ignore
/// pub struct RateLimit<Key = ()> {
///     /// burst size allowed,
///     /// must not be zero
///     pub burst_size: u64,
///     /// interval in which a token refilled in milliseconds,
///     /// must not be zero,
///     /// defaults to 100ms
///     pub interval: Duration,
///     /// return rate limit headers,
///     /// defaults to false
///     pub with_headers: bool,
///     /// rate limit key,
///     /// default to IP,
///     /// IP forwarding is supported
///     pub key: RateLimitKey<Key>,
/// }
/// ```
///
/// Each fields already implemented `Parse` and `ToTokens`.
///
/// Default first, then assign.
///
/// Repeating keys overwrite.
pub(crate) struct RateLimit {
    /// burst size allowed,
    /// must not be zero
    pub burst_size: Option<UIntExpr>,
    /// interval in which a token refilled in milliseconds,
    /// must not be zero,
    /// defaults to 100ms
    pub interval: Option<DurationExpr>,
    /// return rate limit headers,
    /// defaults to false
    pub with_headers: Option<BoolExpr>,
    /// rate limit key,
    /// default to IP,
    /// IP forwarding is supported
    pub key: Option<RateLimitKey>,
}

impl RateLimit {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut rate_limit = Self {
            burst_size: None,
            interval: None,
            with_headers: None,
            key: None,
        };
        while !content.is_empty() {
            let name: Ident = content.parse()?;
            content.parse::<Token![:]>()?;
            match name.to_string().as_str() {
                "burst_size" => rate_limit.burst_size = Some(content.parse()?),
                "interval" => rate_limit.interval = Some(content.parse()?),
                "with_headers" => rate_limit.with_headers = Some(content.parse()?),
                "key" => rate_limit.key = Some(content.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        name.span(),
                        "unknown field, expected: burst_size, interval, with_headers or key",
                    ));
                }
            }
            consume_comma(&content)?;
        }
        Ok(rate_limit)
    }

    fn to_tokens(&self) -> TokenStream {
        // With a `key`, `Key` is inferred from it. Without one, it must be spelled out.
        let key_type = match self.key {
            Some(_) => quote!(_),
            None => quote!(()),
        };
        let burst_size = self.burst_size.as_ref().map(|value| {
            quote! {
                __rate_limit.burst_size = #value;
                ::core::assert!(__rate_limit.burst_size != 0, "burst_size must not be zero");
            }
        });
        let interval = self.interval.as_ref().map(|value| {
            quote! {
                __rate_limit.interval = #value;
                ::core::assert!(!__rate_limit.interval.is_zero(), "interval must not be zero");
            }
        });
        let with_headers = self
            .with_headers
            .as_ref()
            .map(|value| quote!(__rate_limit.with_headers = #value;));
        let key = self
            .key
            .as_ref()
            .map(|value| quote!(__rate_limit.key = #value;));

        quote! {{
            let mut __rate_limit =
                ::g_server::__gen::config::rate_limit::RateLimit::<#key_type>::default();
            #burst_size
            #interval
            #with_headers
            #key
            __rate_limit
        }}
    }
}

impl Parse for RateLimit {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for RateLimit {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

// ---------------------------------- RateLimitKey ----------------------------------

/// Parses values of either:
/// - global
/// - ip
/// - custom(Val)
///
/// Accepts either literal string or literal unquoted (both case-insensitive).
///
/// For passing path, field, function call, method call and reference, it contains string of only "global" or "ip" (both case-insensitive).
///
/// `Type` is a type implementing trait: `::g_server::rate_limit::CustomKey`.
///
/// It got parsed into type: `::g_server::__gen::config::rate_limit::RateLimitKey`
/// ```rust,ignore
/// pub enum RateLimitKey<Key = ()> {
///     Global,
///     #[default]
///     IP,
///     Custom(Key), // `Key` is the `val` passed into custom
/// }
/// ```
pub(crate) enum RateLimitKey {
    Global,
    IP,
    Custom(Expr),
    Runtime(Expr),
}

impl RateLimitKey {
    /// Parses `global`, `ip` or `custom(val)`.
    fn variant(input: ParseStream<'_>) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        match name.to_string().to_ascii_lowercase().as_str() {
            "global" => Ok(Self::Global),
            "ip" => Ok(Self::IP),
            "custom" => {
                let content;
                parenthesized!(content in input);
                content.parse().map(Self::Custom)
            }
            _ => Err(syn::Error::new(
                name.span(),
                "expected global, ip or custom(val)",
            )),
        }
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        match input.parse()? {
            Expr::Lit(ExprLit {
                lit: Lit::Str(lit), ..
            }) => lit.parse_with(Self::variant),
            expr @ (Expr::Path(_) | Expr::Call(_)) => {
                Ok(Parser::parse2(Self::variant, expr.to_token_stream())
                    .unwrap_or_else(|_| Self::Runtime(expr)))
            }
            expr @ (Expr::Field(_) | Expr::MethodCall(_) | Expr::Reference(_)) => {
                Ok(Self::Runtime(expr))
            }
            expr => Err(syn::Error::new_spanned(
                expr,
                "expected global, ip or custom(val)",
            )),
        }
    }

    fn to_tokens(&self) -> TokenStream {
        let path = quote!(::g_server::__gen::config::rate_limit::RateLimitKey);
        match self {
            Self::Global => quote!(#path::<()>::Global),
            Self::IP => quote!(#path::<()>::IP),
            Self::Custom(val) => quote!(#path::Custom(#val)),
            Self::Runtime(expr) => quote! {
                match ::core::convert::AsRef::<str>::as_ref(&(#expr)) {
                    s if s.eq_ignore_ascii_case("global") => #path::<()>::Global,
                    s if s.eq_ignore_ascii_case("ip") => #path::<()>::IP,
                    s => ::core::panic!("expected \"global\" or \"ip\", got {:?}", s),
                }
            },
        }
    }
}

impl Parse for RateLimitKey {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for RateLimitKey {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
