#[cfg(feature = "derive")]
use slate_ui::ViewModel;
use slate_ui::{Command, Observable};
use std::rc::Rc;

#[cfg_attr(feature = "derive", derive(ViewModel))]
pub struct CounterModel {
    #[cfg_attr(feature = "derive", view_model(property))]
    pub value: Observable<i32>,
    #[cfg_attr(feature = "derive", view_model(command))]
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

#[cfg(test)]
mod tests {
    use super::CounterModel;
    use slate_ui::{Member, ViewModel};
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
