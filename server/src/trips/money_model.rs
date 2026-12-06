use std::collections::BTreeMap;

use serde::Serialize;

pub type Balances = BTreeMap<String, i64>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub cents: i64,
}
