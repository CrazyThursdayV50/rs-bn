use super::BinanceSigner;
use hex;
use hmac_sha256::HMAC;
use utils::kv::IntoKVs;
use utils::sign::signer::DataSigner;

impl BinanceSigner<HMAC> {
    pub(crate) fn new_hmac(api_key: &str, secret: &str) -> Self {
        BinanceSigner {
            api_key: Some(api_key.to_string()),
            secret: Some(hmac_sha256::HMAC::new(secret.as_bytes())),
            now: || chrono::Utc::now().timestamp_millis(),
        }
    }
}

impl DataSigner for BinanceSigner<HMAC> {
    fn sign<T>(&self, data: &T) -> Option<(String, String)>
    where
        T: IntoKVs,
    {
        if self.secret.is_none() {
            return None;
        }

        let payload = self.payload(data);

        let mut hmac = self.secret.clone().unwrap();
        hmac.update(payload.as_bytes());
        let signature = hmac.finalize();

        Some((payload, hex::encode(signature)))
    }
}
