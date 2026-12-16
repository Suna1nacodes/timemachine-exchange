use crate::types::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Limit {
        id: OrderId,
        side: Side,
        price: Price,
        qty: Qty,
    },
    Market {
        id: OrderId,
        side: Side,
        qty: Qty,
    },
    Cancel {
        id: OrderId,
    },
    Modify {
        id: OrderId,
        price: Price,
        qty: Qty,
    },
}