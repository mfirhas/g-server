use ::quote::ToTokens;
use syn::{
    Path, Type, TypePath,
    parse::{Parse, ParseStream},
};

pub(crate) const ERR_PARSE_CONTEXT: &str =
    "expected a type path like `Context`, `a::b::Context` or `a::Context<T>`";

/// A type given as a path: `Context`, `a::b::Context`, `a::Context<'a, T>`.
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

    fn extract(ty: Type) -> syn::Result<TypePath> {
        match ty {
            // Context, a::b::Context, Vec<u8>, <T as Trait>::Assoc, Self
            Type::Path(p) => Ok(p),
            // (Context)
            Type::Paren(p) => Self::extract(*p.elem),
            // a type passed in from a macro_rules `$t:ty`
            Type::Group(g) => Self::extract(*g.elem),
            other => Err(syn::Error::new_spanned(other, ERR_PARSE_CONTEXT)),
        }
    }
}

impl Parse for Context {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let ty: Type = input.parse()?;
        Ok(Self(Self::extract(ty)?))
    }
}

impl ToTokens for Context {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.0.to_tokens(tokens);
    }
}
