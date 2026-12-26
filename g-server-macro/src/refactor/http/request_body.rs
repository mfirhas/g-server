use proc_macro2::Ident;
use syn::Result;
use syn::Type;
use syn::parse::{Parse, ParseStream};

#[derive(Clone, Default)]
pub(crate) enum RequestBody {
    // empty request body
    #[default]
    Empty,

    // Json(StructType)
    Json(Type),

    // Form(StructType)
    Form(Type),

    // FormData(StructType), for multipart/form-data
    FormData(Type),

    // String
    String,
}

impl RequestBody {
    fn parse(input: ParseStream<'_>) -> Result<RequestBody> {
        let kind: Ident = input.parse()?;

        match kind.to_string().as_str() {
            "String" | "string" | "Text" | "text" => Ok(RequestBody::String),

            "Json" | "json" => {
                let body;
                syn::parenthesized!(body in input);

                let ty: Type = body.parse()?;

                Ok(RequestBody::Json(ty))
            }

            "Form" | "form" => {
                let body;
                syn::parenthesized!(body in input);

                let ty: Type = body.parse()?;

                Ok(RequestBody::Form(ty))
            }

            "FormData" | "form_data" => {
                let body;
                syn::parenthesized!(body in input);

                let ty: Type = body.parse()?;

                Ok(RequestBody::FormData(ty))
            }

            _ => Err(syn::Error::new(
                kind.span(),
                "expected `String`, `Json(Type)`, or `Form(Type)`",
            )),
        }
    }
}

impl Parse for RequestBody {
    fn parse(input: ParseStream) -> Result<Self> {
        Self::parse(input)
    }
}
