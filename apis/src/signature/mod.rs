pub(crate) mod ed25519;
pub(crate) mod hmac;
pub(crate) mod rsa;

use utils::kv::{self, IntoKVs};

pub(crate) struct BinanceSigner<K> {
    api_key: Option<String>,
    secret: Option<K>,
    now: fn() -> i64,
}

impl<K> BinanceSigner<K> {
    pub(crate) fn set_now(&mut self, now: fn() -> i64) {
        self.now = now
    }

    pub(crate) fn new_public() -> Self {
        BinanceSigner {
            api_key: None,
            secret: None,
            now: || chrono::Utc::now().timestamp_millis(),
        }
    }

    pub(crate) fn payload<T>(&self, data: &T) -> String
    where
        T: IntoKVs,
    {
        let mut kvs = data.to_kvs();
        kvs.push(("apiKey".to_string(), self.api_key.clone().unwrap()));
        kvs.push(("timestamp".to_string(), (self.now)().to_string()));
        kvs.sort_by(|a, b| a.0.cmp(&b.0));
        kv::link_kvs(kvs)
    }
}
