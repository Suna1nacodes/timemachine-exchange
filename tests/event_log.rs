use timemachine_exchange::event::Event;
use timemachine_exchange::exchange::Exchange;
use timemachine_exchange::types::{Side, Trade};

fn sample_events() -> Vec<Event> {
    vec![
        Event::Limit { id: 1, side: Side::Sell, price: 100, qty: 5 },
        Event::Limit { id: 2, side: Side::Sell, price: 101, qty: 5 },
        Event::Limit { id: 3, side: Side::Buy, price: 99, qty: 4 },
        Event::Limit { id: 4, side: Side::Buy, price: 100, qty: 7 },
        Event::Cancel { id: 3 },
        Event::Market { id: 5, side: Side::Buy, qty: 2 },
        Event::Modify { id: 2, price: 102, qty: 3 },
    ]
}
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

#[test]
fn replay_produces_the_expected_trades() {
    let (_, trades) = Exchange::replay(&sample_events());
    assert_eq!(
        trades,
        vec![
            Trade { taker_id: 4, maker_id: 1, price: 100, qty: 5 },
            Trade { taker_id: 5, maker_id: 2, price: 101, qty: 2 },
        ]
    );
}

#[test]
fn same_log_gives_same_result_every_time() {
    let events = sample_events();
    let (a, trades_a) = Exchange::replay(&events);
    let (b, trades_b) = Exchange::replay(&events);
    assert_eq!(trades_a, trades_b);
    assert_eq!(a.book().snapshot(), b.book().snapshot());

    // Sanity check: only order 4 (buy) and order 2 (sell) are left resting.
    let ids: Vec<u64> = a.book().snapshot().iter().map(|o| o.id).collect();
    assert_eq!(ids, vec![4, 2]);
}

#[test]
fn text_log_round_trips_through_replay() {
    let mut live = Exchange::new();
    let mut live_trades = Vec::new();
    for e in sample_events() {
        live_trades.extend(live.apply(e));
    }

    let text = live.log_to_text();
    let (replayed, replay_trades) = Exchange::replay_text(&text).expect("log parses");

    assert_eq!(live_trades, replay_trades);
    assert_eq!(live.book().snapshot(), replayed.book().snapshot());
}