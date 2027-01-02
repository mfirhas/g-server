use quote::{ToTokens, quote_spanned};
use syn::{
    Expr, Path,
    parse::{Parse, ParseStream},
    spanned::Spanned,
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
        let span = path.span();
        Ok(Self(
            syn::parse_quote_spanned!(span => |params| ::std::boxed::Box::pin(#path(params))),
        ))
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;
        let span = expr.span();

        quote_spanned! {span => #expr}
    }
}

impl Parse for LogInitFn {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for LogInitFn {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
