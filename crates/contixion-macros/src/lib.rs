//! contixion-macros: `#[derive(Reducer)]` と `view!` マクロ。

use proc_macro::TokenStream;

/// 暫定: 空実装。
#[proc_macro_derive(Reducer)]
pub fn derive_reducer(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}
