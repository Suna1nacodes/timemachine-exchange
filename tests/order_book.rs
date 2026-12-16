use timemachine_exchange::book::OrderBook;
use timemachine_exchange::types::Side;

#[test]
fn new_book_is_empty() {
    let book = OrderBook::new();
    assert_eq!(book.best_bid(), None);
    assert_eq!(book.best_ask(), None);
}