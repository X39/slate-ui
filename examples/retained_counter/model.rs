use slate_ui::{Command, Member, Observable, ViewModel};
use std::rc::Rc;

pub struct CounterModel {
    pub value: Observable<i32>,
    pub increment: Rc<dyn Command>,
}

impl CounterModel {
    pub fn new() -> Self {
        let value = Observable::new(0i32);
        let count = value.clone();
        let increment: Rc<dyn Command> = Rc::new(move || {
            count.set(count.get().saturating_add(1));
        });
        Self { value, increment }
    }
}

impl ViewModel for CounterModel {
    fn resolve(&self, name: &str) -> Option<Member> {
        match name {
            "value" => Some(Member::Property(Rc::new(self.value.clone()))),
            "increment" => Some(Member::Command(self.increment.clone())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observable_counter_runs_without_a_window() {
        let model = CounterModel::new();
        assert_eq!(model.value.get(), 0);
        model.increment.invoke();
        assert_eq!(model.value.get(), 1);
        model.value.set(9);
        let Some(Member::Command(command)) = model.resolve("increment") else {
            panic!("missing command")
        };
        command.invoke();
        assert_eq!(model.value.get(), 10);
        model.value.set(i32::MAX);
        command.invoke();
        assert_eq!(model.value.get(), i32::MAX);
    }
}
