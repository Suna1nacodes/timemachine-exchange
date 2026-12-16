pub type OrderId = u64;
pub type Price = i64; // in ticks, never floats
pub type Qty = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub side: Side,
    pub price: Price,
    pub qty: Qty,
    pub seq: u64, // arrival order, used later for time priority and replay
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub taker_id: OrderId, // the order that just arrived
    pub maker_id: OrderId, // the order that was already waiting
    pub price: Price,      // trades happen at the waiting order's price
    pub qty: Qty,
}
