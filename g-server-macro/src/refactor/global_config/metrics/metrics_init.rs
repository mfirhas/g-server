use quote::ToTokens;
use syn::{
    Expr, Path,
    parse::{Parse, ParseStream},
};

/// Path to the user's async init function:
///
/// ```text
/// init: my_init
/// init: crate::setup::my_init
/// ```
///
/// Target: `init_fn` field
/// ```rust,ignore
/// pub init_fn: fn() -> std::pin::Pin<
///     std::boxed::Box<dyn std::future::Future<Output = Result<(), String>> + Send>,
/// >,
/// ```
pub(crate) struct InitFn(Expr);

impl InitFn {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let path: Path = input.parse()?;
        Ok(Self(syn::parse_quote!(|| ::std::boxed::Box::pin(#path()))))
    }
}

impl Parse for InitFn {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for InitFn {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.0.to_tokens(tokens);
    }
}
