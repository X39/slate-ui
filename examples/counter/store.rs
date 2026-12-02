use super::model::Counter;
use std::cell::Cell;

/// The counter service as seen by this application.
pub trait CounterStore {
    fn load(&self) -> Counter;
    fn save(&self, counter: Counter);
}

/// A local stand-in for the external service. Closing the app discards its counter.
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
