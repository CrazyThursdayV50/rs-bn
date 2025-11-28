use crate::kv::IntoKVs;

pub trait DataSigner {
    // sign return paload and signature
    fn sign<T>(&self, data: &T) -> Option<(String, String)>
    where
        T: IntoKVs;
}
