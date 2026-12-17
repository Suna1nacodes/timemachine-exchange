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

fn side_char(side: Side) -> char {
    match side {
        Side::Buy => 'B',
        Side::Sell => 'S',
    }
}

fn parse_side(s: &str) -> Option<Side> {
    match s {
        "B" => Some(Side::Buy),
        "S" => Some(Side::Sell),
        _ => None,
    }
}

impl Event {
    // One event per line, for example "L 1 B 100 5" (Limit, id 1, Buy, price 100, qty 5).
    pub fn to_line(&self) -> String {
        match self {
            Event::Limit { id, side, price, qty } => {
                let s = side_char(*side);
                format!("L {id} {s} {price} {qty}")
            }
            Event::Market { id, side, qty } => {
                let s = side_char(*side);
                format!("M {id} {s} {qty}")
            }
            Event::Cancel { id } => format!("C {id}"),
            Event::Modify { id, price, qty } => format!("X {id} {price} {qty}"),
        }
    }

    pub fn parse(line: &str) -> Option<Event> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["L", id, side, price, qty] => Some(Event::Limit {
                id: id.parse().ok()?,
                side: parse_side(side)?,
                price: price.parse().ok()?,
                qty: qty.parse().ok()?,
            }),
            ["M", id, side, qty] => Some(Event::Market {
                id: id.parse().ok()?,
                side: parse_side(side)?,
                qty: qty.parse().ok()?,
            }),
            ["C", id] => Some(Event::Cancel {
                id: id.parse().ok()?,
            }),
            ["X", id, price, qty] => Some(Event::Modify {
                id: id.parse().ok()?,
                price: price.parse().ok()?,
                qty: qty.parse().ok()?,
            }),
            _ => None,
        }
    }
}