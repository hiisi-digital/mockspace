use proc_macro::TokenStream;

/// Refuses every use, but under the mutant.
#[proc_macro]
pub fn refuse(_: TokenStream) -> TokenStream {
    if cfg!(ws_mutant = "open") {
        "()".parse().unwrap()
    } else {
        "compile_error!(\"refused\")".parse().unwrap()
    }
}
