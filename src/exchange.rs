use crate::book::OrderBook;
use crate::event::Event;
use crate::types::*;

#[derive(Default)]
pub struct Exchange {
    book: OrderBook,
    log: Vec<Event>,
}

impl Exchange {
    pub fn new() -> Self {
        Self::default()
    }

    // Write-ahead logging: record the event first, then apply it.
    pub fn apply(&mut self, event: Event) -> Vec<Trade> {
        self.log.push(event.clone());
        match &event {
            Event::Limit { id, side, price, qty } => {
                self.book.add_limit(*id, *side, *price, *qty)
            }
            Event::Market { id, side, qty } => self.book.add_market(*id, *side, *qty),
            Event::Cancel { id } => {
                self.book.cancel(*id);
                Vec::new()
            }
            Event::Modify { id, price, qty } => {
                self.book.modify(*id, *price, *qty).unwrap_or_default()
            }
        }
    }

    pub fn book(&self) -> &OrderBook {
        &self.book
    }

    pub fn log(&self) -> &[Event] {
        &self.log
    }

    pub fn log_to_text(&self) -> String {
        self.log.iter().map(|e| e.to_line() + "\n").collect()
    }

    // Rebuild an exchange from scratch by replaying a list of events.
    pub fn replay(events: &[Event]) -> (Exchange, Vec<Trade>) {
        let mut exchange = Exchange::new();
        let mut all_trades = Vec::new();
        for event in events {
            all_trades.extend(exchange.apply(event.clone()));
        }
        (exchange, all_trades)
    }

    pub fn replay_text(text: &str) -> Option<(Exchange, Vec<Trade>)> {
        let events: Option<Vec<Event>> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(Event::parse)
            .collect();
        Some(Self::replay(&events?))
    }
}