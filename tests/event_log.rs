use timemachine_exchange::event::Event;
use timemachine_exchange::types::Side;

#[test]
fn every_event_survives_a_text_round_trip() {
    let events = vec![
        Event::Limit { id: 1, side: Side::Buy, price: 100, qty: 5 },
        Event::Market { id: 2, side: Side::Sell, qty: 3 },
        Event::Cancel { id: 1 },
        Event::Modify { id: 4, price: 101, qty: 7 },
    ];
    for e in events {
        assert_eq!(Event::parse(&e.to_line()), Some(e));
    }
}

#[test]
fn parse_rejects_garbage() {
    assert_eq!(Event::parse("hello"), None);
    assert_eq!(Event::parse("L 1 X 100 5"), None);
    assert_eq!(Event::parse(""), None);
}