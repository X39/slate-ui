use super::store::CounterStore;
use slate_ui::{Command, Member, Observable, ViewModel};
use std::rc::Rc;

pub struct CounterViewModel {
    value: Observable<i32>,
    increment: Command,
}

impl CounterViewModel {
    pub fn new(store: impl CounterStore + 'static) -> Self {
        let value = Observable::new(store.load().value);
        let displayed = value.clone();
        let increment = Command::new(move || {
            let mut counter = store.load();
            counter.increment();
            store.save(counter);
            // Saving updates the service. Setting the observable updates the bound view.
            // A view-model-only counter could just call displayed.set(displayed.get().saturating_add(1)).
            displayed.set(counter.value);
        });
        Self { value, increment }
    }
}

impl ViewModel for CounterViewModel {
    // This maps SXML names to the members we expose. A future derive macro should generate it.
    fn resolve(&self, name: &str) -> Option<Member> {
        match name {
            "value" => Some(Member::Property(Rc::new(self.value.clone()))),
            "increment" => Some(Member::Command(self.increment.clone())),
            _ => None,
        }
    }
}
