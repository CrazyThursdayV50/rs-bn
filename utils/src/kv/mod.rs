mod link;
pub use link::link_kvs;

pub trait IntoKVs {
    fn to_kvs(&self) -> Vec<(String, String)>;
}
