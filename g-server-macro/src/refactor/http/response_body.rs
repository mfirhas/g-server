use proc_macro2::Ident;
use syn::parse::{Parse, ParseStream};
use syn::{Result, Type};

#[derive(Clone, Default)]
pub(crate) enum ResponseBody {
    #[default]
    Empty,
    Json(Type),
    String,
    Html,
}

impl ResponseBody {
    fn parse(input: ParseStream<'_>) -> Result<ResponseBody> {
        let ident: Ident = input.parse()?;

        match ident.to_string().as_str() {
            "Json" | "json" => {
                let body;
                syn::parenthesized!(body in input);

                let ty: Type = body.parse()?;

                Ok(ResponseBody::Json(ty))
            }

            "String" | "Text" | "string" | "text" => Ok(ResponseBody::String),

            "Html" | "html" => Ok(ResponseBody::Html),

            "Empty" | "empty" | "None" | "none" => Ok(ResponseBody::Empty),

            _ => Err(syn::Error::new(
                ident.span(),
                "supported response body type: json, string/text, html",
            )),
        }
    }
}

impl Parse for ResponseBody {
    fn parse(input: ParseStream) -> Result<Self> {
        Self::parse(input)
    }
}
