use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct SubscribeMessage {
    pub op: String,
    pub args: Vec<String>,
    pub req_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PingMessage {
    pub op: String,
    pub req_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthMessage {
    pub op: String,
    pub args: Vec<String>,
    pub req_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OrderBookData {
    pub s: String,
    pub b: Vec<Vec<String>>, // [price, size]
    pub a: Vec<Vec<String>>, // [price, size]
    pub u: u64,
    pub seq: u64,
}

#[derive(Debug, Deserialize)]
pub struct OrderBookMessage {
    pub topic: String,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub ts: u64,
    pub data: OrderBookData,
    pub cts: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct SubscriptionResponse {
    pub success: bool,
    pub ret_msg: String,
    pub op: String,
    pub conn_id: String,
    pub req_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PongResponse {
    pub success: bool,
    pub ret_msg: String,
    pub conn_id: String,
    pub op: String,
    pub req_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AuthResponse {
    pub success: bool,
    pub ret_msg: String,
    pub op: String,
    pub conn_id: String,
}