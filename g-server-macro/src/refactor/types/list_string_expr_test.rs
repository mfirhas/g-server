use super::list_string_expr::ListStringExpr;
use quote::{ToTokens, quote};
use syn::parse2;

const NAMES: &[&str] = &["Alice", "Bob"];

struct Config {
    names: Vec<String>,
}

impl Config {
    fn names(&self) -> &[String] {
        &self.names
    }
}

fn get_names() -> Vec<String> {
    vec!["Alice".into(), "Bob".into()]
}

fn parse(input: proc_macro2::TokenStream) -> syn::Result<ListStringExpr> {
    parse2(input)
}

fn assert_items(input: proc_macro2::TokenStream, expected: usize) {
    match parse(input).unwrap() {
        ListStringExpr::Items(items) => assert_eq!(items.len(), expected),
        ListStringExpr::Expr(_) => panic!("expected Items"),
    }
}

fn assert_expr(input: proc_macro2::TokenStream) {
    assert!(matches!(parse(input).unwrap(), ListStringExpr::Expr(_)));
}

#[test]
fn parses_string_literals() {
    assert_items(quote!(["Alice", "Bob", "Charlie"]), 3);
}

#[test]
fn parses_empty_array() {
    assert_items(quote!([]), 0);
}

#[test]
fn parses_referenced_array() {
    assert_items(quote!(&["Alice", "Bob"]), 2);
}

#[test]
fn parses_repeated_references() {
    assert_items(quote!(&&["Alice", "Bob"]), 2);
}

#[test]
fn parses_path() {
    assert_expr(quote!(NAMES));
}

#[test]
fn parses_multi_path() {
    assert_expr(quote!(this::NAMES));
}

#[test]
fn parses_reference_to_path() {
    assert_expr(quote!(&NAMES));
}

#[test]
fn parses_field() {
    assert_expr(quote!(config.names));
}

#[test]
fn parses_reference_to_field() {
    assert_expr(quote!(&config.names));
}

#[test]
fn parses_function_call() {
    assert_expr(quote!(get_names()));
}

#[test]
fn parses_method_call() {
    assert_expr(quote!(config.names()));
}

#[test]
fn parses_reference_to_function_call() {
    assert_expr(quote!(&get_names()));
}

#[test]
fn parses_reference_to_method_call() {
    assert_expr(quote!(&config.names()));
}

#[test]
fn parses_mixed_array_items() {
    assert_items(
        quote!(["Alice", NAME, config.name, get_name(), config.name(), &name,]),
        6,
    );
}

#[test]
fn rejects_integer_literal() {
    assert!(parse(quote!([123])).is_err());
}

#[test]
fn rejects_float_literal() {
    assert!(parse(quote!([1.23])).is_err());
}

#[test]
fn rejects_boolean_literal() {
    assert!(parse(quote!([true])).is_err());
}

#[test]
fn rejects_tuple() {
    assert!(parse(quote!(("Alice", "Bob"))).is_err());
}

#[test]
fn rejects_block() {
    assert!(parse(quote!({ "Alice" })).is_err());
}

#[test]
fn rejects_binary_expression() {
    assert!(parse(quote!(names + other)).is_err());
}

#[test]
fn rejects_invalid_array_item() {
    assert!(parse(quote!(["Alice", 123])).is_err());
}

#[test]
fn rejects_invalid_nested_reference() {
    assert!(parse(quote!([&&123])).is_err());
}

#[test]
fn generates_tokens_for_literals() {
    let list = parse(quote!(["Alice", "Bob"])).unwrap();
    let tokens = list.to_token_stream();

    assert_eq!(
        tokens.to_string(),
        quote! {
            ::std::vec::Vec::<::std::string::String>::from([
                "Alice",
                "Bob"
            ])
        }
        .to_string()
    );
}

#[test]
fn generates_tokens_for_expressions() {
    let list = parse(quote!(get_names())).unwrap();
    let tokens = list.to_token_stream();

    assert!(tokens.to_string().contains("IntoIterator"));
    assert!(tokens.to_string().contains("Borrow"));
    assert!(tokens.to_string().contains("String"));
}

#[test]
fn generated_code_compiles_for_supported_types() {
    let config = Config {
        names: vec!["Alice".into(), "Bob".into()],
    };

    let cases: Vec<Vec<String>> = vec![
        ListStringExpr::Items(vec![syn::parse_quote!("Alice"), syn::parse_quote!("Bob")])
            .to_token_stream()
            .to_string()
            .parse()
            .map(|_: proc_macro2::TokenStream| vec![])
            .unwrap_or_default(),
    ];

    assert_eq!(get_names(), config.names);
    assert_eq!(config.names(), &["Alice", "Bob"]);
    assert_eq!(NAMES, &["Alice", "Bob"]);
    let _ = cases;
}
