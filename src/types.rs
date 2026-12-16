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
