#[cfg(test)]
mod tests {
    use slate_widgets::{Command, Member, Observable, ViewModel};
    use std::rc::Rc;

    #[derive(ViewModel)]
    struct Model {
        #[view_model(property)]
        count: Observable<i32>,
        #[view_model(command, name = "add-one")]
        add: Rc<dyn Command>,
    }

    #[test]
    fn derive_resolves_members_through_the_cargo_alias() {
        let count = Observable::new(0);
        let writer = count.clone();
        let model = Model {
            count,
            add: Rc::new(move || {
                writer.set(writer.get() + 1);
            }),
        };
        let Some(Member::Property(count)) = model.resolve("count") else {
            panic!("missing count");
        };
        let Some(Member::Command(add)) = model.resolve("add-one") else {
            panic!("missing add-one");
        };
        assert!(model.resolve("add").is_none());
        assert!(model.resolve("unknown").is_none());
        assert_eq!(count.text(), "0");
        add.invoke();
        assert_eq!(count.text(), "1");
    }
}
