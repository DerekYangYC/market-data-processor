use anyhow::Result;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: Decimal,
    pub size: Decimal,
}

impl PriceLevel {
    pub fn new(price: &str, size: &str) -> Result<Self> {
        Ok(Self {
            price: Decimal::from_str(price)?,
            size: Decimal::from_str(size)?,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.size == Decimal::ZERO
    }
}