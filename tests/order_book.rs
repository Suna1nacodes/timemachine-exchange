use timemachine_exchange::book::OrderBook;
use timemachine_exchange::types::Side;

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