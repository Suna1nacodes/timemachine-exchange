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

    pub fn add_limit(&mut self, id: OrderId, side: Side, price: Price, qty: Qty) -> Vec<Trade> {
        let seq = self.next_seq;
        self.next_seq += 1;

        let (trades, remaining) = self.execute(id, side, Some(price), qty);

        if remaining > 0 {
            let order = Order {
                id,
                side,
                price,
                qty: remaining,
                seq,
            };
            let book = match side {
                Side::Buy => &mut self.bids,
                Side::Sell => &mut self.asks,
            };
            book.entry(price).or_default().push_back(order);
        }

        trades
    }

    // A market order trades at any price and never rests on the book.
    pub fn add_market(&mut self, id: OrderId, side: Side, qty: Qty) -> Vec<Trade> {
        self.next_seq += 1;
        self.execute(id, side, None, qty).0
    }

    // Shared matching loop. `limit` is the worst price the taker accepts
    // (None means any price). Returns the trades and the unfilled quantity.
    fn execute(
        &mut self,
        id: OrderId,
        side: Side,
        limit: Option<Price>,
        qty: Qty,
    ) -> (Vec<Trade>, Qty) {
        let mut trades = Vec::new();
        let mut remaining = qty;

        match side {
            Side::Buy => {
                while remaining > 0 {
                    let Some(&best) = self.asks.keys().next() else {
                        break;
                    };
                    if limit.is_some_and(|p| best > p) {
                        break;
                    }
                    remaining = Self::fill_level(&mut self.asks, best, id, remaining, &mut trades);
                }
            }
            Side::Sell => {
                while remaining > 0 {
                    let Some(&best) = self.bids.keys().next_back() else {
                        break;
                    };
                    if limit.is_some_and(|p| best < p) {
                        break;
                    }
                    remaining = Self::fill_level(&mut self.bids, best, id, remaining, &mut trades);
                }
            }
        }

        (trades, remaining)
    }

    // Trades against the waiting orders at one price, oldest first.
    // Returns how much of the incoming order is still unfilled.
    fn fill_level(
        book: &mut BTreeMap<Price, VecDeque<Order>>,
        level: Price,
        taker_id: OrderId,
        mut remaining: Qty,
        trades: &mut Vec<Trade>,
    ) -> Qty {
        let queue = book.get_mut(&level).expect("level exists");
        while remaining > 0 {
            let Some(maker) = queue.front_mut() else {
                break;
            };
            let fill = remaining.min(maker.qty);
            trades.push(Trade {
                taker_id,
                maker_id: maker.id,
                price: level,
                qty: fill,
            });
            maker.qty -= fill;
            remaining -= fill;
            if maker.qty == 0 {
                queue.pop_front();
            }
        }
        if queue.is_empty() {
            book.remove(&level);
        }
        remaining
    }

    pub fn cancel(&mut self, id: OrderId) -> bool {
        for book in [&mut self.bids, &mut self.asks] {
            let mut found = None;
            for (price, queue) in book.iter_mut() {
                if let Some(pos) = queue.iter().position(|o| o.id == id) {
                    queue.remove(pos);
                    found = Some((*price, queue.is_empty()));
                    break;
                }
            }
            if let Some((price, now_empty)) = found {
                if now_empty {
                    book.remove(&price);
                }
                return true;
            }
        }
        false
    }

    fn side_of(&self, id: OrderId) -> Option<Side> {
        if self.bids.values().any(|q| q.iter().any(|o| o.id == id)) {
            Some(Side::Buy)
        } else if self.asks.values().any(|q| q.iter().any(|o| o.id == id)) {
            Some(Side::Sell)
        } else {
            None
        }
    }

    // Modify = cancel + re-add, so the order goes to the back of the queue.
    pub fn modify(&mut self, id: OrderId, new_price: Price, new_qty: Qty) -> Option<Vec<Trade>> {
        let side = self.side_of(id)?;
        self.cancel(id);
        Some(self.add_limit(id, side, new_price, new_qty))
    }
    // Every resting order, best bids first, then asks from lowest price up.
    pub fn snapshot(&self) -> Vec<Order> {
        self.bids
            .values()
            .rev()
            .chain(self.asks.values())
            .flatten()
            .cloned()
            .collect()
    }
    pub fn best_bid(&self) -> Option<Price> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<Price> {
        self.asks.keys().next().copied()
    }

    pub fn spread(&self) -> Option<Price> {
        Some(self.best_ask()? - self.best_bid()?)
    }

    pub fn depth_at(&self, side: Side, price: Price) -> Qty {
        let book = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };
        book.get(&price)
            .map(|q| q.iter().map(|o| o.qty).sum())
            .unwrap_or(0)
    }
}
