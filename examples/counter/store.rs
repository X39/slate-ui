use super::model::Counter;
use std::cell::Cell;

/// Stands in for an external API that owns the counter. This trait belongs to the example.
pub trait CounterStore {
    fn load(&self) -> Counter;
    fn save(&self, counter: Counter);
}

/// Keeps the sample self-contained by simulating that API in memory.
#[derive(Default)]
pub struct MemoryStore(Cell<Counter>);

impl CounterStore for MemoryStore {
    fn load(&self) -> Counter {
        self.0.get()
    }
    fn save(&self, counter: Counter) {
        self.0.set(counter);
    }
}
