use super::BinanceSigner;

use base64::prelude::*;
use ed25519::Signature;
use ed25519::pkcs8::DecodePrivateKey;
use ed25519_dalek::SigningKey;
use signature::Signer;
use std::error::Error;
use std::sync::Arc;
use utils::kv::IntoKVs;
use utils::sign::signer::DataSigner;

impl BinanceSigner<Arc<dyn Signer<Signature>>> {
    pub fn new_ed25519(api_key: &str, secret: &str) -> Result<Self, Box<dyn Error>> {
        let key = SigningKey::from_pkcs8_pem(secret)?;
        Ok(Self {
            api_key: Some(api_key.to_string()),
            secret: Some(Arc::new(key)),
            now: || chrono::Utc::now().timestamp_millis(),
        })
    }
}

impl DataSigner for BinanceSigner<Arc<dyn Signer<Signature>>> {
    fn sign<T>(&self, data: &T) -> Option<(String, String)>
    where
        T: IntoKVs,
    {
        if self.secret.is_none() {
            return None;
        }

        let secret = self.secret.clone().unwrap();
        let payload = self.payload(data);
        let signature = secret.sign(payload.as_bytes());

        Some((
            payload,
            url_escape::encode_fragment(BASE64_STANDARD.encode(signature.to_bytes()).as_str())
                .to_string(),
        ))
    }
}
