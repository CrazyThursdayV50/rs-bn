use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

// 注意：这里的 IntoKVs 宏将自动引用 my_kvs_core::IntoKVs
#[proc_macro_derive(IntoKVs)]
pub fn into_kvs_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    // 假设宏用户将依赖 my_kvs_core crate (见 Step 3)
    // 这样 my_kvs_core 就会是 $crate 的别名
    let trait_path = quote! { ::utils::kv::IntoKVs };
    // let hashmap_path = quote! { ::std::collections::HashMap };
    let serde_json_path = quote! { ::serde_json };
    // let serde_path = quote! { ::serde::Deserialize};

    let expanded = quote! {
        // 自动生成的 impl 块，使用完整路径 #trait_path
        impl #trait_path for #name
        {
            fn to_kvs(&self) -> Vec<(String, String)>
            {
                let value = #serde_json_path::to_value(self).unwrap();
                let kvs =value
                  .as_object()
                  .unwrap()
                  .iter()
                  .map(|(k, v)| {
                      let origin = v.clone().to_string();
                      let x = v
                          .clone()
                          .to_string()
                          .strip_prefix("\"")
                          .and_then(|v| v.strip_suffix("\""))
                          .unwrap_or(&origin)
                          .to_string();
                      (k.to_string(), x)
                  })
                  .collect::<Vec<(String, String)>>();
                kvs
            }
        }
    };

    TokenStream::from(expanded)
}
