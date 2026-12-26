use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Expr, ExprLit, Lit, Token, bracketed, parenthesized,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

/// Accepted formats:
///
/// 1. Literal list: [(key, value), (key2, value2), ...]
///    Each key and value is either a string literal or any expression
///    convertible to a string (path, field, function call, method call,
///    reference, ...). Unquoted literals are rejected: `[(foo, bar)]` is read as
///    the paths `foo` and `bar`, and `[(1, true)]` is a compile error.
///    A trailing comma (after a pair or after the list) and an empty list `[]`
///    are accepted.
///
/// 2. Any other expression (path, field, function call, method call, reference,
///    macro, ...) that yields an iterable of `(key, value)` pairs, each side
///    convertible with `ToString`. It is consumed by value, so pass
///    `&cfg.headers` to keep ownership. Examples: `headers`, `&cfg.headers`,
///    `make_headers()`, `&map` (HashMap/BTreeMap), `vec![("a", "b")]`.
///    Anything starting with `[` is always read as the literal list, so for an
///    array of tuples held in an expression use `&[...]` or `vec![...]`.
///
/// Emits: Vec<(String, String)>
#[derive(Debug)]
pub(crate) enum OTelHeadersAttributes {
    Pairs(Vec<(Expr, Expr)>),
    Expr(Expr),
}

/// One `(key, value)` entry of the literal form.
struct HeaderPair(Expr, Expr);

/// A key or a value: a string literal, or any non-literal expression.
fn part(input: ParseStream<'_>, what: &str) -> syn::Result<Expr> {
    let expr: Expr = input.parse()?;

    if let Expr::Lit(ExprLit { lit, .. }) = &expr {
        if !matches!(lit, Lit::Str(_)) {
            return Err(syn::Error::new(
                lit.span(),
                format!(
                    "header {what} must be a string literal or an expression convertible \
                     to a string, found an unquoted literal"
                ),
            ));
        }
    }

    Ok(expr)
}

impl Parse for HeaderPair {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        if !input.peek(syn::token::Paren) {
            return Err(input.error("expected a (key, value) pair"));
        }

        let content;
        let paren = parenthesized!(content in input);

        if content.is_empty() {
            return Err(syn::Error::new(
                paren.span.join(),
                "expected (key, value), found an empty pair",
            ));
        }
        let key = part(&content, "key")?;

        if content.is_empty() {
            return Err(syn::Error::new(
                paren.span.join(),
                "expected (key, value), found only one element",
            ));
        }
        content.parse::<Token![,]>()?;

        if content.is_empty() {
            return Err(syn::Error::new(
                paren.span.join(),
                "expected (key, value), missing the value",
            ));
        }
        let val = part(&content, "value")?;

        // Optional trailing comma.
        if content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
        }
        if !content.is_empty() {
            return Err(content.error("expected exactly two elements: (key, value)"));
        }

        Ok(Self(key, val))
    }
}

impl OTelHeadersAttributes {
    /// The literal entries, or `None` when an outside expression was supplied.
    pub(crate) fn as_pairs(&self) -> Option<&[(Expr, Expr)]> {
        match self {
            Self::Pairs(pairs) => Some(pairs),
            Self::Expr(_) => None,
        }
    }

    /// The outside expression, or `None` when the literal list was supplied.
    pub(crate) fn as_expr(&self) -> Option<&Expr> {
        match self {
            Self::Pairs(_) => None,
            Self::Expr(expr) => Some(expr),
        }
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        // Anything not starting with `[` is an outside expression.
        if !input.peek(syn::token::Bracket) {
            let expr: Expr = input.parse()?;

            if let Expr::Lit(ExprLit { lit, .. }) = &expr {
                return Err(syn::Error::new(
                    lit.span(),
                    "expected [(key, value), ...] or an expression yielding (key, value) pairs, \
                     found a literal",
                ));
            }

            return Ok(Self::Expr(expr));
        }

        let content;
        bracketed!(content in input);

        let pairs = Punctuated::<HeaderPair, Token![,]>::parse_terminated(&content)?;

        Ok(Self::Pairs(pairs.into_iter().map(|p| (p.0, p.1)).collect()))
    }

    /// Emits a `Vec<(String, String)>`.
    fn to_tokens(&self) -> TokenStream {
        fn convert(expr: &Expr) -> TokenStream {
            // String literal: no runtime conversion needed beyond owning it.
            if let Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) = expr
            {
                return quote!(::std::string::String::from(#s));
            }

            // Anything else: borrowed (never moved out of a field/variable),
            // converted through `Display`.
            quote!(::std::string::ToString::to_string(&(#expr)))
        }

        match self {
            Self::Pairs(pairs) => {
                let entries = pairs.iter().map(|(k, v)| {
                    let k = convert(k);
                    let v = convert(v);
                    quote!((#k, #v))
                });

                quote! {
                    ::std::vec::Vec::<(::std::string::String, ::std::string::String)>::from([
                        #(#entries),*
                    ])
                }
            }
            // Outside expression: consumed by value, each side converted with `ToString`.
            // `&Vec<(A, B)>` / `&HashMap<K, V>` yield references, which `Display` handles.
            Self::Expr(expr) => quote! {
                ::core::iter::IntoIterator::into_iter(#expr)
                    .map(|(__k, __v)| (
                        ::std::string::ToString::to_string(&__k),
                        ::std::string::ToString::to_string(&__v)
                    ))
                    .collect::<::std::vec::Vec<(::std::string::String, ::std::string::String)>>()
            },
        }
    }
}

impl Parse for OTelHeadersAttributes {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTelHeadersAttributes {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
