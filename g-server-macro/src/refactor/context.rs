use ::quote::{ToTokens, quote};
use syn::{
    Expr, Path, Type, TypePath,
    parse::{Parse, ParseStream},
};

pub(crate) const ERR_PARSE_CONTEXT: &str =
    "expected a type path like `Context`, `a::b::Context` or `a::Context<T>`";

/// A type given as a path: `Context`, `a::b::Context`, `a::Context<'a, T>`.
///
/// Type returned must implement:
///
/// ```rust,ignore
/// pub trait GServerContext: Sized + Send + 'static {
///    type Error: std::fmt::Display + Send;
///
///    fn init() -> impl std::future::Future<Output = Result<Self, Self::Error>> + Send;
/// }
/// ```
pub(crate) struct Context(TypePath);

impl Context {
    pub(crate) fn as_type_path(&self) -> &TypePath {
        &self.0
    }

    /// The path itself (`a::b::Context<T>`); for `<T as Trait>::X` this
    /// is only the `::X` part, use `as_type_path` to keep the qualifier.
    pub(crate) fn as_path(&self) -> &Path {
        &self.0.path
    }

    pub(crate) fn to_type_path(self) -> TypePath {
        self.0
    }

    pub(crate) fn to_type(self) -> Type {
        Type::Path(self.0)
    }

    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let ty: Type = input.parse()?;
        Ok(Self(Self::extract(ty)?))
    }

    fn extract(ty: Type) -> syn::Result<TypePath> {
        match ty {
            // Context, a::b::Context, Vec<u8>, <T as Trait>::Assoc, Self
            Type::Path(p) => Ok(p),
            // (Context)
            Type::Paren(p) => Self::extract(*p.elem),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_CONTEXT)),
        }
    }

    /// Generates code returning `app_context`
    pub(crate) fn context_init(&self) -> proc_macro2::TokenStream {
        let context = self.as_type_path();
        quote! {
            let app_context = match <#context as ::g_server::GServerContext>::init().await {
                Ok(app_context) => app_context,
                Err(err) => return Err(err.to_string()),
            };
        }
    }

    fn to_tokens(&self) -> proc_macro2::TokenStream {
        let expr = &self.0;

        ::quote::quote!(#expr)
    }
}

impl Parse for Context {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Self::parse(input)
    }
}

impl ToTokens for Context {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(self.to_tokens());
    }
}
