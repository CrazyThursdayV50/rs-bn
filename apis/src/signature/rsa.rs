use super::BinanceSigner;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use rsa::RsaPrivateKey;
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::DecodePrivateKey;
use rsa::sha2::Sha256;
use signature::SignerMut;
use std::error::Error;
use utils::kv::IntoKVs;
use utils::sign::signer::DataSigner;

impl BinanceSigner<RsaPrivateKey> {
    pub(crate) fn new_rsa(api_key: &str, secret: &str) -> Result<Self, Box<dyn Error>> {
        let private = RsaPrivateKey::from_pkcs8_pem(secret)?;
        Ok(BinanceSigner {
            api_key: Some(api_key.to_string()),
            secret: Some(private),
            now: || chrono::Utc::now().timestamp_millis(),
        })
    }
}

impl DataSigner for BinanceSigner<RsaPrivateKey> {
    fn sign<T>(&self, data: &T) -> Option<(String, String)>
    where
        T: IntoKVs,
    {
        if self.secret.is_none() {
            return None;
        }

        let payload = self.payload(data);
        let private = self.secret.clone().unwrap();
        let mut signer = SigningKey::<Sha256>::new(private.clone());

        // let mut h = Sha256::new();
        // h.update(payload.as_bytes());
        // let hash = h.finalize();
        // let signature = signer.sign(hash.as_ref());
        let signature = signer.sign(payload.as_bytes());
        let s: Box<[u8]> = signature.into();
        Some((payload, BASE64_STANDARD.encode(s.to_vec())))
    }
}
