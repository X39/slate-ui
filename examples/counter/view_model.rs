use super::store::CounterStore;
use slate_ui::{Command, Member, Observable, ViewModel};
use std::rc::Rc;

pub struct CounterViewModel {
    value: Observable<i32>,
    increment: Rc<dyn Command>,
}

impl CounterViewModel {
    pub fn new(store: impl CounterStore + 'static) -> Self {
        // The text binding reads this property when the window opens.
        let value = Observable::new(store.load().value);

        // Both handles refer to the same observable. The command owns this one.
        let displayed = value.clone();
        let increment: Rc<dyn Command> = Rc::new(move || {
            // Update the model through the sample's simulated external API.
            let mut counter = store.load();
            counter.increment();
            store.save(counter);

            // Notify the text block bound to "value".
            displayed.set(counter.value);
        });

        Self { value, increment }
    }
}

impl ViewModel for CounterViewModel {
    // Slate calls this for each name used in a binding or callback.
    fn resolve(&self, name: &str) -> Option<Member> {
        match name {
            "value" => Some(Member::Property(Rc::new(self.value.clone()))),
            "increment" => Some(Member::Command(self.increment.clone())),
            _ => None,
        }
    }
}
