use syn::{Token, parse::ParseStream};

/// Optional comma delimiter
pub(crate) fn consume_comma(input: ParseStream<'_>) -> syn::Result<()> {
    if input.peek(Token![,]) {
        input.parse::<Token![,]>()?;
        return Ok(());
    }
    if input.is_empty() || input.peek(syn::Ident) {
        return Ok(()); // no delimiter is fine
    }
    Err(input.error("expected `,` or next field name"))
}
