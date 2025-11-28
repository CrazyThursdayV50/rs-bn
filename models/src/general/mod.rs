// use macros::IntoKVs;
use serde::{Deserialize, Serialize};
use utils::kv::IntoKVs;

#[derive(Debug, Serialize, Deserialize)]
// #[derive(Debug, Serialize, Deserialize, IntoKVs)]
pub struct RecvWindow {
    #[serde(rename = "recvWindow", skip_serializing_if = "Option::is_none")]
    pub(crate) recv_window: Option<i64>,
}

impl IntoKVs for RecvWindow {
    fn to_kvs(&self) -> Vec<(String, String)> {
        let value = serde_json::to_value(self).unwrap();
        let m = value.as_object().unwrap();
        let n = m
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
        n
    }
}
