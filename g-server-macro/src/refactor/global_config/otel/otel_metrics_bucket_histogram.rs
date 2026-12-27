use super::super::super::types::bool_expr::BoolExpr;
use super::super::super::types::list_f64_expr::ListF64Expr;
use super::super::super::utils::consume_comma;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Ident, Token, braced,
    parse::{Parse, ParseStream},
};

/// Parses(after `bucket_histogram:`):
/// ```ignore
/// bucket_histogram: {
///     boundaries: ...,
///     record_min_max: ...,
/// }
/// ```
///
/// Target: `::g_server::__gen::config::metrics::BucketHistogram`.
///
/// Default it first.
///
/// Comma delimiter is optional.
///
/// Repeating keys overwrite.
pub(crate) struct BucketHistogram {
    pub boundaries: Option<ListF64Expr>,
    pub record_min_max: Option<BoolExpr>,
}

impl BucketHistogram {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);

        let mut boundaries = None;
        let mut record_min_max = None;

        while !content.is_empty() {
            let key: Ident = content.parse()?;
            content.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "boundaries" => boundaries = Some(content.parse()?),
                "record_min_max" => record_min_max = Some(content.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        "unknown key, expected: boundaries or record_min_max",
                    ));
                }
            }

            consume_comma(&content)?;
        }

        Ok(Self {
            boundaries,
            record_min_max,
        })
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let ty = quote!(::g_server::__gen::config::metrics::BucketHistogram);
        let default = quote!(<#ty as ::core::default::Default>::default());

        // Avoids an unused `mut` in the generated code.
        if self.boundaries.is_none() && self.record_min_max.is_none() {
            return default;
        }

        let boundaries = self
            .boundaries
            .as_ref()
            .map(|v| quote!(__histogram.boundaries = #v;));
        let record_min_max = self
            .record_min_max
            .as_ref()
            .map(|v| quote!(__histogram.record_min_max = #v;));

        quote! {{
            let mut __histogram = #default;
            #boundaries
            #record_min_max
            __histogram
        }}
    }
}

impl Parse for BucketHistogram {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for BucketHistogram {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
