use std::{fs, path::PathBuf};

use graphql_minify::minify;
use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use unsynn::{IParse, LiteralString, ToTokens, unsynn};

unsynn! {
    struct PathLiteral(LiteralString);
}

#[proc_macro]
pub fn load_gql(input: TokenStream) -> TokenStream {
    let path: PathLiteral = TokenStream2::from(input).into_token_iter().parse().unwrap();
    // https://github.com/rust-lang/rust-analyzer/issues/15950
    let Some(caller_file) = Span::call_site().local_file() else {
        // rust-analyzer gets `None` on this all the time
        return "".to_token_stream().into();
    };
    let gql_path: PathBuf = caller_file.parent().unwrap().join(path.0.as_str());
    let gql_source: String = fs::read_to_string(gql_path).unwrap();

    let minified = minify(gql_source).unwrap();

    quote! { #minified }.into()
}
