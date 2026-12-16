use timemachine_exchange::book::OrderBook;
use timemachine_exchange::types::{Side, Trade};

#[test]
fn new_book_is_empty() {
    let book = OrderBook::new();
    assert_eq!(book.best_bid(), None);
    assert_eq!(book.best_ask(), None);
}

#[test]
fn best_bid_is_highest_price() {
    let mut book = OrderBook::new();
    book.add_limit(1, Side::Buy, 100, 5);
    book.add_limit(2, Side::Buy, 102, 5);
    book.add_limit(3, Side::Buy, 101, 5);
    assert_eq!(book.best_bid(), Some(102));
}

#[test]
fn best_ask_is_lowest_price() {
    let mut book = OrderBook::new();
    book.add_limit(1, Side::Sell, 105, 5);
    book.add_limit(2, Side::Sell, 103, 5);
    assert_eq!(book.best_ask(), Some(103));
}

#[test]
fn spread_and_depth() {
    let mut book = OrderBook::new();
    book.add_limit(1, Side::Buy, 100, 5);
    book.add_limit(2, Side::Buy, 100, 7);
    book.add_limit(3, Side::Sell, 103, 4);
    assert_eq!(book.spread(), Some(3));
    assert_eq!(book.depth_at(Side::Buy, 100), 12);
}

#[test]
fn crossing_buy_fills_resting_sell() {
    let mut book = OrderBook::new();
    book.add_limit(1, Side::Sell, 100, 5);
    let trades = book.add_limit(2, Side::Buy, 100, 5);
    assert_eq!(
        trades,
        vec![Trade { taker_id: 2, maker_id: 1, price: 100, qty: 5 }]
    );
    assert_eq!(book.best_ask(), None);
    assert_eq!(book.best_bid(), None);
}

#[test]
fn partial_fill_rests_the_remainder() {
    let mut book = OrderBook::new();
    book.add_limit(1, Side::Sell, 100, 3);
    let trades = book.add_limit(2, Side::Buy, 100, 5);
    assert_eq!(
        trades,
        vec![Trade { taker_id: 2, maker_id: 1, price: 100, qty: 3 }]
    );
    assert_eq!(book.best_ask(), None);
    assert_eq!(book.best_bid(), Some(100));
    assert_eq!(book.depth_at(Side::Buy, 100), 2);
}