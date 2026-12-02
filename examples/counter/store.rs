use super::model::Counter;
use std::cell::Cell;

pub trait CounterStore {
    fn load(&self) -> Counter;
    fn save(&self, counter: Counter);
}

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
