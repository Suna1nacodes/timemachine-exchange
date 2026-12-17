# Design notes

## Why prices are integers, not decimals
Decimal numbers like 0.1 can't be stored exactly in a computer, so adding
and comparing them can give tiny wrong answers. An exchange must never
get a price wrong, so prices are whole numbers of "ticks" (the smallest
price step). For example, 100 ticks might mean $1.00. Integers are exact
and also faster to compare.

## Why BTreeMap for the order book
A BTreeMap keeps its keys sorted. The best buy price is the highest key
and the best sell price is the lowest key, so I can find them quickly
without searching the whole book. Each price maps to a queue (VecDeque),
so orders at the same price are served in arrival order.

## What `seq` is for
`seq` is a number given to every order when it arrives, counting up from
zero. It records who came first, which supports time priority and makes
runs reproducible, because replaying the same events assigns the same
numbers.

## Why the event log makes replay deterministic
The engine only depends on the events it is given. It has no random
numbers, no clock and no unordered data structures. Every event is
written to the log before it is applied, so replaying the same log in
the same order always gives the same trades and the same final book.