use super::super::types::{bool_expr::BoolExpr, duration_expr::DurationExpr};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, Path, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
};

/// Represents graceful shutdown configs.
///
/// Parses `graceful_shutdown` config object.
///
/// ```ignore
/// graceful_shutdown: {
///     enable: bool, // native boolean
///     timeout: duration, // DurationExpr
///     cleanup_fns: [async_fn1, path::async_fn2, ...], // list of async function: `fn(deps: Vec<std::sync::Arc<dyn std::any::Any + Send + Sync>>) -> ()`
/// }
/// ```
#[derive(Debug, Clone, Default)]
pub(crate) struct GracefulShutdown {
    pub enable: Option<BoolExpr>,
    pub timeout: Option<DurationExpr>,
    pub cleanup_fns: Option<AsyncFnList>,
}

impl GracefulShutdown {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let config;
        syn::braced!(config in input);

        let mut result = Self::default();

        while !config.is_empty() {
            let ident: syn::Ident = config.parse()?;
            config.parse::<Token![:]>()?;

            match ident.to_string().as_str() {
                "enable" => {
                    result.enable = Some(config.parse()?);
                }
                "timeout" => {
                    result.timeout = Some(config.parse()?);
                }
                "cleanup_fns" => {
                    result.cleanup_fns = Some(config.parse()?);
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        &ident,
                        format!(
                            r#"unknown field `{other}`, expected:
                            - `enable`
                            - `timeout`
                            - `cleanup_fns`
                            "#
                        ),
                    ));
                }
            }

            super::super::utils::consume_comma(&config)?;
        }

        Ok(result)
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let enable = self.enable.as_ref().map(|v| {
            quote_spanned! {v.span()=>
                gs.enable = #v;
            }
        });

        let timeout = self.timeout.as_ref().map(|v| {
            quote_spanned! {v.span()=>
                gs.timeout = #v;
            }
        });

        let cleanup_fns = self.cleanup_fns.as_ref().map(|v| {
            quote_spanned! {v.span()=>
                gs.cleanup_fns = #v;
            }
        });

        quote! {
            {
                let mut gs = ::g_server::__gen::config::GracefulShutdown::default();
                #enable
                #timeout
                #cleanup_fns
                gs
            }
        }
    }
}

impl Parse for GracefulShutdown {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        GracefulShutdown::parse(input)
    }
}

impl ToTokens for GracefulShutdown {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}

/// List of async function returning ()
///
/// ## Param: `Vec<std::sync::Arc<dyn std::any::Any + Send + Sync>>`: Each elem represents a server's dependency and can be downcasted.
///
/// ## Return: `()`
///
/// ```rust,ignore
/// mod path {
///     pub async fn func1(deps: Vec<std::sync::Arc<dyn std::any::Any + Send + Sync>>) { ... }
/// }
///
/// async fn func2(deps: Vec<std::sync::Arc<dyn std::any::Any + Send + Sync>>) { ... }
///
/// // macro token:
/// cleanup_fns: [path::func1, func2],
/// ```
#[derive(Debug, Clone)]
pub(crate) struct AsyncFnList(Vec<Expr>);

impl AsyncFnList {
    #[inline]
    pub(crate) fn as_expr_list(&self) -> &[Expr] {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let list_content;
        syn::bracketed!(list_content in input);
        let list = Punctuated::<Path, Token![,]>::parse_terminated(&list_content)?
            .iter()
            .map(|path| -> Expr {
                syn::parse_quote!(|app_contexts| ::std::boxed::Box::pin(#path(app_contexts)))
            })
            .collect();

        Ok(Self(list))
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let fns = &self.0;
        quote! { &[#(#fns),*] }
    }
}

impl Parse for AsyncFnList {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for AsyncFnList {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
