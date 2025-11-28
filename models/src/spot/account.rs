use macros::IntoKVs;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, IntoKVs)]
pub struct AccountStatus {
    #[serde(rename = "omitZeroBalance")]
    pub omit_zero_balance: bool,
}
