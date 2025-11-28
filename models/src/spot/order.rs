use macros::IntoKVs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, IntoKVs)]
pub struct OrderParams {
    pub symbol: String,
    pub side: String,
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(rename = "timeInForce", skip_serializing_if = "Option::is_none")]
    pub time_in_force: Option<String>,
    #[serde(rename = "price", skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,
    #[serde(rename = "quantity", skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    #[serde(rename = "quoteOrderQty", skip_serializing_if = "Option::is_none")]
    pub quote_order_qty: Option<String>,
    #[serde(rename = "newClientOrderId", skip_serializing_if = "Option::is_none")]
    pub new_client_order_id: Option<String>,
    #[serde(rename = "stopPrice", skip_serializing_if = "Option::is_none")]
    pub stop_price: Option<String>,
    #[serde(rename = "icebergQty", skip_serializing_if = "Option::is_none")]
    pub iceberg_qty: Option<f64>,
    #[serde(rename = "newOrderRespType", skip_serializing_if = "Option::is_none")]
    pub new_order_resp_type: Option<String>,
    #[serde(
        rename = "selfTradePreventionMode",
        skip_serializing_if = "Option::is_none"
    )]
    pub self_trade_prevention_mode: Option<String>,
    #[serde(rename = "strategyId", skip_serializing_if = "Option::is_none")]
    pub strategy_id: Option<i64>,
    #[serde(rename = "strategyType", skip_serializing_if = "Option::is_none")]
    pub strategy_type: Option<i64>,
    #[serde(rename = "trailingDelta", skip_serializing_if = "Option::is_none")]
    pub trailing_delta: Option<String>,
    #[serde(rename = "recvWindow", skip_serializing_if = "Option::is_none")]
    pub recv_window: Option<String>,
}

const ORDER_SIDE_BUY: &str = "BUY";
const ORDER_SIDE_SELL: &str = "SELL";

const ORDER_TYPE_LIMIT: &str = "LIMIT";
const ORDER_TYPE_MARKET: &str = "MARKET";

const TIF_GTC: &str = "GTC";

const ORDER_REPONSE_TYPE_ACK: &str = "ACK";

impl OrderParams {
    pub fn new_limit_buy(symbol: &str, quantity: &str, price: &str) -> Self {
        OrderParams {
            symbol: symbol.to_string(),
            side: ORDER_SIDE_BUY.to_string(),
            typ: ORDER_TYPE_LIMIT.to_string(),
            time_in_force: Some(TIF_GTC.to_string()),
            quantity: Some(quantity.to_string()),
            price: Some(price.to_string()),
            new_order_resp_type: Some(ORDER_REPONSE_TYPE_ACK.to_string()),
            ..Default::default()
        }
    }
    pub fn new_limit_sell(symbol: &str, quantity: &str, price: &str) -> Self {
        OrderParams {
            symbol: symbol.to_string(),
            side: ORDER_SIDE_SELL.to_string(),
            typ: ORDER_TYPE_LIMIT.to_string(),
            time_in_force: Some(TIF_GTC.to_string()),
            quantity: Some(quantity.to_string()),
            price: Some(price.to_string()),
            new_order_resp_type: Some(ORDER_REPONSE_TYPE_ACK.to_string()),
            ..Default::default()
        }
    }
}
