use rust_decimal::Decimal;
use std::collections::BTreeMap;
use crate::models::message::OrderBookData;
use crate::models::price_level::PriceLevel;

#[derive(Debug, Clone)]
pub struct OrderBook {
    pub symbol: String,
    pub bids: BTreeMap<Decimal, Decimal>, // price -> size
    pub asks: BTreeMap<Decimal, Decimal>, // price -> size
    pub update_id: u64,
    pub sequence: u64,
    pub last_update_ts: u64,
}

impl OrderBook {
    pub fn new(symbol: String) -> Self {
        Self {
            symbol,
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            update_id: 0,
            sequence: 0,
            last_update_ts: 0,
        }
    }

    pub fn apply_snapshot(&mut self, data: &OrderBookData) {
        self.bids.clear();
        self.asks.clear();

        // Apply bids (sorted by price descending)
        for bid in &data.b {
            if let Ok(level) = PriceLevel::new(&bid[0], &bid[1]) {
                if !level.is_empty() {
                    self.bids.insert(level.price, level.size);
                }
            }
        }

        // Apply asks (sorted by price ascending)
        for ask in &data.a {
            if let Ok(level) = PriceLevel::new(&ask[0], &ask[1]) {
                if !level.is_empty() {
                    self.asks.insert(level.price, level.size);
                }
            }
        }

        self.update_id = data.u;
        self.sequence = data.seq;
    }

    pub fn apply_delta(&mut self, data: &OrderBookData) {
        // Apply bid updates
        for bid in &data.b {
            if let Ok(level) = PriceLevel::new(&bid[0], &bid[1]) {
                if level.is_empty() {
                    // Delete the entry
                    self.bids.remove(&level.price);
                } else {
                    // Insert or update
                    self.bids.insert(level.price, level.size);
                }
            }
        }

        // Apply ask updates
        for ask in &data.a {
            if let Ok(level) = PriceLevel::new(&ask[0], &ask[1]) {
                if level.is_empty() {
                    // Delete the entry
                    self.asks.remove(&level.price);
                } else {
                    // Insert or update
                    self.asks.insert(level.price, level.size);
                }
            }
        }

        self.update_id = data.u;
        self.sequence = data.seq;
    }

    pub fn get_best_bid(&self) -> Option<(Decimal, Decimal)> {
        self.bids.iter().rev().next().map(|(&price, &size)| (price, size))
    }

    pub fn get_best_ask(&self) -> Option<(Decimal, Decimal)> {
        self.asks.iter().next().map(|(&price, &size)| (price, size))
    }

    pub fn get_spread(&self) -> Option<Decimal> {
        match (self.get_best_bid(), self.get_best_ask()) {
            (Some((bid_price, _)), Some((ask_price, _))) => Some(ask_price - bid_price),
            _ => None,
        }
    }

    pub fn get_bids(&self, depth: usize) -> Vec<(Decimal, Decimal)> {
        self.bids
            .iter()
            .rev()
            .take(depth)
            .map(|(&price, &size)| (price, size))
            .collect()
    }

    pub fn get_asks(&self, depth: usize) -> Vec<(Decimal, Decimal)> {
        self.asks
            .iter()
            .take(depth)
            .map(|(&price, &size)| (price, size))
            .collect()
    }

    pub fn is_valid(&self) -> bool {
        !self.bids.is_empty() && !self.asks.is_empty()
    }

    pub fn get_total_bid_volume(&self, depth: Option<usize>) -> Decimal {
        let levels = match depth {
            Some(d) => self.get_bids(d),
            None => self.bids.iter().rev().map(|(&price, &size)| (price, size)).collect(),
        };
        levels.iter().map(|(_, size)| size).sum()
    }

    pub fn get_total_ask_volume(&self, depth: Option<usize>) -> Decimal {
        let levels = match depth {
            Some(d) => self.get_asks(d),
            None => self.asks.iter().map(|(&price, &size)| (price, size)).collect(),
        };
        levels.iter().map(|(_, size)| size).sum()
    }
}