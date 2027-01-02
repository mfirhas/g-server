use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Expr, ExprLit, Lit,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Represents List of http methods.
///
/// Parses:
/// - Literal array of literal http methods: quoted or unquoted and case-insensitive: `get`, `"GET"`, `gEt`, `"pOsT"`.
/// - Non-literal: path, field, function call, method call, reference; all containing string methods(case-insensitive).
///
/// Generates `Vec<::g_server::http::Method>`.
#[derive(Debug)]
pub(crate) enum ListMethodExpr {
    /// Literal form: `["GET", "POST"]`, `[Get, Post]`, etc.
    /// Stored as the `Method` constant names.
    Items(Vec<Ident>),
    /// Path, field, function call, method call, or a reference
    /// to an iterable of HTTP methods.
    Expr(Expr),
}

const METHODS: &[&str] = &[
    "GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD", "TRACE", "QUERY", "CONNECT",
];

/// Removes any leading `&`.
fn peel(mut expr: &Expr) -> &Expr {
    while let Expr::Reference(r) = expr {
        expr = &r.expr;
    }
    expr
}

/// Path, field, function call or method call.
fn is_value(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Path(_) | Expr::Field(_) | Expr::Call(_) | Expr::MethodCall(_)
    )
}

/// Validates an HTTP method and returns its normalized uppercase form.
fn validate_method(method: &str, expr: &Expr) -> syn::Result<&'static str> {
    METHODS
        .iter()
        .find(|allowed| method.eq_ignore_ascii_case(allowed))
        .copied()
        .ok_or_else(|| {
            syn::Error::new_spanned(
                expr,
                format!(
                    "unsupported HTTP method `{method}`; expected one of: {}",
                    METHODS.join(", ")
                ),
            )
        })
}

/// Returns the HTTP method represented by a literal.
fn method(expr: &Expr) -> syn::Result<&'static str> {
    match peel(expr) {
        Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        }) => validate_method(&lit.value(), expr),

        Expr::Path(path) => {
            let ident = path
                .path
                .get_ident()
                .ok_or_else(|| syn::Error::new_spanned(expr, "expected an HTTP method"))?;

            validate_method(&ident.to_string(), expr)
        }

        _ => Err(syn::Error::new_spanned(
            expr,
            "expected an HTTP method string literal or unquoted HTTP method",
        )),
    }
}

/// Validates one element and returns its `Method` constant name.
fn item(expr: &Expr) -> syn::Result<Ident> {
    Ok(Ident::new(method(expr)?, peel(expr).span()))
}

impl ListMethodExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match peel(&expr) {
            Expr::Array(array) => {
                // A set, keeping the order of first appearance.
                let mut items = Vec::new();
                for elem in &array.elems {
                    let name = item(elem)?;
                    if !items.contains(&name) {
                        items.push(name);
                    }
                }
                Ok(Self::Items(items))
            }

            e if is_value(e) => Ok(Self::Expr(expr)),

            _ => Err(syn::Error::new_spanned(
                &expr,
                "expected an array, path, field, function call, method call, or reference",
            )),
        }
    }

    fn to_tokens(&self) -> TokenStream {
        match self {
            Self::Items(items) => {
                let items = items
                    .iter()
                    .map(|name| quote_spanned!(name.span()=> ::g_server::http::Method::#name));

                quote! {
                    ::std::vec::Vec::<::g_server::http::Method>::from([
                        #(#items),*
                    ])
                }
            }

            Self::Expr(expr) => {
                // Only `METHODS` are accepted, the same as for literals.
                let arms = METHODS.iter().map(|name| {
                    let ident = Ident::new(name, expr.span());
                    quote!(#name => ::g_server::http::Method::#ident)
                });

                quote_spanned! { expr.span()=>
                    ::core::iter::IntoIterator::into_iter(#expr)
                        .fold(::std::vec::Vec::<::g_server::http::Method>::new(), |mut __set, __v| {
                            let __name = ::std::string::ToString::to_string(&__v)
                                .to_ascii_uppercase();

                            let __method = match __name.as_str() {
                                #(#arms,)*
                                _ => ::core::panic!("invalid HTTP method `{}`", __name),
                            };
                            if !__set.contains(&__method) {
                                __set.push(__method);
                            }
                            __set
                        })
                }
            }
        }
    }
}

impl Parse for ListMethodExpr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for ListMethodExpr {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
