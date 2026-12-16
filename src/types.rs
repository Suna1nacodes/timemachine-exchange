pub type OrderId = u64;
pub type Price = i64; // in ticks, never floats
pub type Qty = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}