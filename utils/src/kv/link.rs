pub fn link_kvs<V>(kvs: Vec<(String, V)>) -> String
where
    V: ToString,
{
    // link all the kvs
    kvs.iter()
        .map(|(key, val)| format!("{}={}", key, val.to_string()))
        .collect::<Vec<String>>()
        .join("&")
}
