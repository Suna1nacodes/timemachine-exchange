use std::collections::{BTreeMap, VecDeque};

use crate::types::*;

#[derive(Default)]
pub struct OrderBook {
    bids: BTreeMap<Price, VecDeque<Order>>,
    asks: BTreeMap<Price, VecDeque<Order>>,
    next_seq: u64,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_limit(&mut self, id: OrderId, side: Side, price: Price, qty: Qty) {
        let order = Order {
            id,
            side,
            price,
            qty,
            seq: self.next_seq,
        };
        self.next_seq += 1;
        let book = match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };
        book.entry(price).or_default().push_back(order);
    }

    pub fn best_bid(&self) -> Option<Price> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<Price> {
        self.asks.keys().next().copied()
    }
}