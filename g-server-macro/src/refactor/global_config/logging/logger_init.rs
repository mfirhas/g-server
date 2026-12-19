use quote::ToTokens;
use syn::{
    Expr, Path,
    parse::{Parse, ParseStream},
};

/// Path to the user's async init function:
///
/// ```text
/// init: my_init
/// init: crate::logging::my_init
/// ```
///
/// Target: field of g_server::__gen::config::logging::Logging
/// ```rust,ignore
/// pub init_fn: fn(
///     LoggerInitParams,
/// ) -> std::pin::Pin<
///     std::boxed::Box<dyn std::future::Future<Output = Result<(), String>> + Send>,
/// >,
/// ```
pub(crate) struct LogInitFn(Expr);

impl LogInitFn {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let path: Path = input.parse()?;
        Ok(Self(
            syn::parse_quote!(|params| ::std::boxed::Box::pin(#path(params))),
        ))
    }
}

impl Parse for LogInitFn {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LogInitFn {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.0.to_tokens(tokens);
    }
}
