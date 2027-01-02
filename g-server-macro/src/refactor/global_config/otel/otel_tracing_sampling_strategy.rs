use proc_macro2::{Literal, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{
    Expr, ExprCall, ExprLit, ExprPath, Ident, Lit, LitStr,
    parse::{Parse, ParseStream},
    spanned::Spanned,
};

/// Accepted formats (snake_case, case-insensitive):
/// always_on
/// always_off
/// trace_id_ratio(<f64>)
/// parent_based_always_on
/// parent_based_always_off
/// parent_based_trace_id_ratio(<f64>)
///
/// From: literal, path, field, function call, method call, reference.
/// Bare unit names (`always_on`) are turned into a string literal.
/// Bare ratio calls (`trace_id_ratio(0.5)`) are kept as-is; the argument is
/// any expression castable to f64. Any other expression must evaluate to a
/// string such as "always_on" or "trace_id_ratio(0.5)".
#[derive(Debug)]
pub(crate) struct OTelTracingSamplingStrategy(Expr);

const UNIT: &[(&str, &str)] = &[
    ("always_on", "AlwaysOn"),
    ("always_off", "AlwaysOff"),
    ("parent_based_always_on", "ParentBasedAlwaysOn"),
    ("parent_based_always_off", "ParentBasedAlwaysOff"),
];

const RATIO: &[(&str, &str)] = &[
    ("trace_id_ratio", "TraceIdRatio"),
    ("parent_based_trace_id_ratio", "ParentBasedTraceIdRatio"),
];

fn ratio_variant(name: &str) -> Option<&'static str> {
    RATIO.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
}

/// Compile-time validation + variant tokens for a string form.
fn variant(strategy: &str, span: Span) -> syn::Result<TokenStream> {
    let err = |msg: String| syn::Error::new(span, msg);
    let s = strategy.trim().to_ascii_lowercase();

    let (name, arg) = match s.split_once('(') {
        Some((n, rest)) => {
            let a = rest
                .strip_suffix(')')
                .ok_or_else(|| err("missing closing `)`".into()))?;
            (n.trim(), Some(a.trim()))
        }
        None => (s.as_str(), None),
    };

    if let Some((_, v)) = UNIT.iter().find(|(k, _)| *k == name) {
        if arg.is_some() {
            return Err(err(format!("`{name}` does not take an argument")));
        }
        let v = Ident::new(v, span);
        return Ok(quote!(#v));
    }

    if let Some(v) = ratio_variant(name) {
        let a = arg.ok_or_else(|| err(format!("`{name}` requires a ratio, e.g. `{name}(0.5)`")))?;
        let ratio: f64 = a
            .parse()
            .map_err(|_| err(format!("invalid ratio `{a}`, expected a number")))?;
        if !ratio.is_finite() {
            return Err(err("ratio must be finite".into()));
        }
        let v = Ident::new(v, span);
        let ratio = Literal::f64_suffixed(ratio);
        return Ok(quote!(#v(#ratio)));
    }

    Err(err(
        "invalid OTel sampling strategy, expected: always_on, always_off, \
         trace_id_ratio(<ratio>), parent_based_always_on, parent_based_always_off, \
         parent_based_trace_id_ratio(<ratio>)"
            .into(),
    ))
}

/// `trace_id_ratio(..)` style callee -> its enum variant name.
fn ratio_callee(func: &Expr) -> Option<&'static str> {
    match func {
        Expr::Path(ExprPath {
            qself: None, path, ..
        }) => ratio_variant(&path.get_ident()?.to_string()),
        _ => None,
    }
}

impl OTelTracingSamplingStrategy {
    pub(crate) fn as_expr(&self) -> &Expr {
        &self.0
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let expr: Expr = input.parse()?;

        match &expr {
            // "always_on", "trace_id_ratio(0.5)"
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => {
                variant(&s.value(), s.span())?;
                Ok(Self(expr))
            }
            // always_on: a lone identifier is a bare literal.
            Expr::Path(ExprPath {
                qself: None, path, ..
            }) if path.get_ident().is_some() => {
                let id: &Ident = path.get_ident().unwrap();
                let name = id.to_string();

                if ratio_variant(&name.to_ascii_lowercase()).is_some() {
                    return Err(syn::Error::new(
                        id.span(),
                        format!("`{name}` requires a ratio, e.g. `{name}(0.5)`"),
                    ));
                }
                if variant(&name, id.span()).is_err() {
                    // Some other variable: checked at runtime.
                    return Ok(Self(expr));
                }
                let lit = LitStr::new(&name, id.span());
                Ok(Self(Expr::Lit(ExprLit {
                    attrs: vec![],
                    lit: Lit::Str(lit),
                })))
            }
            // trace_id_ratio(0.5): kept as a call, emitted as a typed variant.
            Expr::Call(ExprCall { func, args, .. }) if ratio_callee(func).is_some() => {
                if args.len() != 1 {
                    return Err(syn::Error::new(
                        args.span(),
                        "expected exactly one ratio argument, e.g. `trace_id_ratio(0.5)`",
                    ));
                }
                Ok(Self(expr))
            }
            // Field, other call, method call, reference, multi-segment path: checked at runtime.
            _ => Ok(Self(expr)),
        }
    }

    /// Target: g_server::__gen::config::otel::OTelTracingSamplingStrategy
    /// ```rust,ignore
    /// #[derive(Debug, Clone, Copy, Default)]
    /// pub enum OTelTracingSamplingStrategy {
    ///     #[default]
    ///     AlwaysOn,
    ///     AlwaysOff,
    ///     TraceIdRatio(f64),
    ///     ParentBasedAlwaysOn,
    ///     ParentBasedAlwaysOff,
    ///     ParentBasedTraceIdRatio(f64),
    /// }
    /// ```
    fn to_tokens(&self) -> TokenStream {
        let expr = &self.0;
        let ty = quote!(::g_server::__gen::config::otel::OTelTracingSamplingStrategy);

        // String literal (bare or quoted): already validated in `parse`.
        if let Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) = expr
        {
            if let Ok(v) = variant(&s.value(), s.span()) {
                return quote!(#ty::#v);
            }
        }

        // trace_id_ratio(<expr>): typed variant, argument cast to f64.
        if let Expr::Call(ExprCall { func, args, .. }) = expr {
            if let Some(v) = ratio_callee(func) {
                if let Some(arg) = args.first() {
                    let v = Ident::new(v, func.span());
                    return quote!(#ty::#v((#arg) as f64));
                }
            }
        }

        // Anything else: resolved when the generated code runs.
        quote! {{
            let __raw = ::core::convert::AsRef::<str>::as_ref(&(#expr))
                .trim()
                .to_ascii_lowercase();
            let (__name, __arg) = match __raw.split_once('(') {
                ::core::option::Option::Some((__n, __rest)) => {
                    match __rest.strip_suffix(')') {
                        ::core::option::Option::Some(__a) => {
                            (__n.trim(), ::core::option::Option::Some(__a.trim()))
                        }
                        ::core::option::Option::None => ::core::panic!(
                            "invalid OTel sampling strategy `{}`: missing closing `)`",
                            __raw
                        ),
                    }
                }
                ::core::option::Option::None => {
                    (__raw.as_str(), ::core::option::Option::None)
                }
            };
            let __ratio = |__a: ::core::option::Option<&str>| -> f64 {
                match __a.and_then(|__a| __a.parse::<f64>().ok()) {
                    ::core::option::Option::Some(__r) if __r.is_finite() => __r,
                    _ => ::core::panic!(
                        "invalid OTel sampling strategy `{}`: expected a finite ratio, e.g. trace_id_ratio(0.5)",
                        __raw
                    ),
                }
            };
            match (__name, __arg) {
                ("always_on", ::core::option::Option::None) => #ty::AlwaysOn,
                ("always_off", ::core::option::Option::None) => #ty::AlwaysOff,
                ("parent_based_always_on", ::core::option::Option::None) => {
                    #ty::ParentBasedAlwaysOn
                }
                ("parent_based_always_off", ::core::option::Option::None) => {
                    #ty::ParentBasedAlwaysOff
                }
                ("trace_id_ratio", __a) => #ty::TraceIdRatio(__ratio(__a)),
                ("parent_based_trace_id_ratio", __a) => {
                    #ty::ParentBasedTraceIdRatio(__ratio(__a))
                }
                _ => ::core::panic!(
                    "invalid OTel sampling strategy `{}`, expected one of: always_on, always_off, \
                     trace_id_ratio(<ratio>), parent_based_always_on, parent_based_always_off, \
                     parent_based_trace_id_ratio(<ratio>)",
                    __raw
                ),
            }
        }}
    }
}

impl Parse for OTelTracingSamplingStrategy {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for OTelTracingSamplingStrategy {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
