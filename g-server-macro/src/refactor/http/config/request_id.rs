use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote_spanned};
use syn::{
    Expr, ExprLit, ExprPath, Lit,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

pub(crate) const EXPECTED_ERR: &str =
    "invalid request id type, expected: uuid_v4, uuid_v7, or custom(function)";

/// It parses into key `request_id`:
/// ```rust,ignore
/// pub enum RequestIdType {
///     #[default]
///     UUIDv4,
///     UUIDv7,
///     Custom(fn() -> Result<crate::http::HeaderValue, String>),
/// }
/// ```
///
/// Accepts, all case-insensitive:
/// - `uuid_v4` / `uuid_v7`, quoted or unquoted
/// - `custom(function)`, where `function` is an expression of the exact type
///   `fn() -> Result<HeaderValue, String>`: a path, a non-capturing closure, etc.
pub(crate) enum RequestId {
    UUIDv4(Span),
    UUIDv7(Span),
    Custom(Expr),
}

/// Whether the callee is the `custom` keyword, in any case.
fn is_custom(func: &Expr) -> bool {
    matches!(func, Expr::Path(ExprPath { qself: None, path, .. })
        if path.get_ident().is_some_and(|id| id.to_string().eq_ignore_ascii_case("custom")))
}

impl RequestId {
    /// Maps a case-insensitive name to a built-in variant.
    fn builtin(name: &str, span: Span) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "uuid_v4" => Some(Self::UUIDv4(span)),
            "uuid_v7" => Some(Self::UUIDv7(span)),
            _ => None,
        }
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        let parsed = match &expr {
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => Self::builtin(&s.value(), s.span()),
            Expr::Path(ExprPath {
                qself: None, path, ..
            }) => path
                .get_ident()
                .and_then(|id| Self::builtin(&id.to_string(), id.span())),
            // custom(function)
            Expr::Call(call) if is_custom(&call.func) && call.args.len() == 1 => {
                Some(Self::Custom(call.args[0].clone()))
            }
            _ => None,
        };

        parsed.ok_or_else(|| syn::Error::new_spanned(&expr, EXPECTED_ERR))
    }

    fn to_tokens(&self) -> TokenStream {
        // A macro, so that every token of the type path carries the user's span.
        macro_rules! variant {
            ($span:expr, $($variant:tt)*) => {
                quote_spanned! {$span=>
                    ::g_server::__gen::http::config::request_id::RequestIdType::$($variant)*
                }
            };
        }

        match self {
            Self::UUIDv4(span) => variant!(*span, UUIDv4),
            Self::UUIDv7(span) => variant!(*span, UUIDv7),
            // rustc checks the signature; a mismatch is reported on `expr`.
            Self::Custom(expr) => variant!(expr.span(), Custom(#expr)),
        }
    }
}

impl Parse for RequestId {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for RequestId {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
