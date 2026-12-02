//! Single-threaded observable state and named members for declarative views.
use std::cell::RefCell;
use std::fmt::Display;
use std::rc::{Rc, Weak};

type Listeners = Rc<RefCell<Vec<Weak<dyn Fn()>>>>;

/// Dropping this guard disconnects its observer.
pub struct Subscription {
    disconnect: Option<Box<dyn FnOnce()>>,
}

impl Subscription {
    pub fn new(disconnect: impl FnOnce() + 'static) -> Self {
        Self {
            disconnect: Some(Box::new(disconnect)),
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(disconnect) = self.disconnect.take() {
            disconnect();
        }
    }
}

pub struct Observable<T> {
    value: Rc<RefCell<T>>,
    listeners: Listeners,
}

impl<T> Clone for Observable<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            listeners: self.listeners.clone(),
        }
    }
}

impl<T> Observable<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(value)),
            listeners: Rc::default(),
        }
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.value.borrow().clone()
    }

    /// Returns true if this call changed the stored value.
    pub fn set(&self, value: T) -> bool
    where
        T: PartialEq,
    {
        if *self.value.borrow() == value {
            return false;
        }
        let previous = self.value.replace(value);
        drop(previous);
        let snapshot = self.listeners.borrow().clone();
        for observer in snapshot {
            if let Some(callback) = observer.upgrade() {
                callback();
            }
        }
        true
    }

    pub fn subscribe(&self, callback: impl Fn() + 'static) -> Subscription {
        let callback: Rc<dyn Fn()> = Rc::new(callback);
        self.listeners.borrow_mut().push(Rc::downgrade(&callback));
        let registry = Rc::downgrade(&self.listeners);
        Subscription::new(move || {
            if let Some(listeners) = registry.upgrade() {
                let key = Rc::downgrade(&callback);
                listeners.borrow_mut().retain(|entry| !entry.ptr_eq(&key));
            }
        })
    }
}

/// A retained, type-erased display adapter for an application property.
pub trait DisplayProperty {
    fn text(&self) -> String;
    fn observe(&self, invalidated: Rc<dyn Fn()>) -> Subscription;
}

impl<T: Display + 'static> DisplayProperty for Observable<T> {
    fn text(&self) -> String {
        self.value.borrow().to_string()
    }
    fn observe(&self, invalidated: Rc<dyn Fn()>) -> Subscription {
        self.subscribe(move || invalidated())
    }
}

#[doc(hidden)]
pub trait OwnedProperty {
    fn owned_property(&self) -> Rc<dyn DisplayProperty>;
}

impl<T: DisplayProperty + Clone + 'static> OwnedProperty for T {
    fn owned_property(&self) -> Rc<dyn DisplayProperty> {
        Rc::new(self.clone())
    }
}

impl<T: DisplayProperty + 'static> OwnedProperty for Rc<T> {
    fn owned_property(&self) -> Rc<dyn DisplayProperty> {
        self.clone()
    }
}

impl OwnedProperty for Rc<dyn DisplayProperty> {
    fn owned_property(&self) -> Rc<dyn DisplayProperty> {
        self.clone()
    }
}

/// A parameterless action that a view can invoke.
pub trait Command {
    fn invoke(&self);
}

impl<F: Fn()> Command for F {
    fn invoke(&self) {
        self();
    }
}

#[doc(hidden)]
pub trait OwnedCommand {
    fn owned_command(&self) -> Rc<dyn Command>;
}

impl<T: Command + Clone + 'static> OwnedCommand for T {
    fn owned_command(&self) -> Rc<dyn Command> {
        Rc::new(self.clone())
    }
}

impl<T: Command + 'static> OwnedCommand for Rc<T> {
    fn owned_command(&self) -> Rc<dyn Command> {
        self.clone()
    }
}

impl OwnedCommand for Rc<dyn Command> {
    fn owned_command(&self) -> Rc<dyn Command> {
        self.clone()
    }
}

pub enum Member {
    Property(Rc<dyn DisplayProperty>),
    Command(Rc<dyn Command>),
}

/// Resolves the owned properties and commands named by an SXML view.
///
/// With the `derive` Cargo feature, `#[derive(ViewModel)]` generates this
/// lookup for a named-field or unit struct. Only fields carrying
/// `#[view_model(property)]` or `#[view_model(command)]` are exposed.
/// Either role accepts an exact, case-sensitive `name = "..."` override.
/// Directly stored adapters are cloned and must share the state the view
/// uses. An `Rc` field shares the original instance.
#[cfg_attr(
    feature = "derive",
    doc = r#"
```
use slate_ui::{Member, Observable, ViewModel};

#[derive(ViewModel)]
struct Model {
    #[view_model(property, name = "item-count")]
    count: Observable<i32>,
}

let model = Model { count: Observable::new(4) };
let Some(Member::Property(count)) = model.resolve("item-count") else {
    panic!("missing item-count");
};
model.count.set(6);
assert_eq!(count.text(), "6");
```

Tuple structs have no field names for the lookup.

```compile_fail
use slate_ui::{Observable, ViewModel};

#[derive(ViewModel)]
struct Tuple(Observable<i32>);
```

Give each marked field exactly one role.

```compile_fail
use slate_ui::{Observable, ViewModel};

#[derive(ViewModel)]
struct MissingRole {
    #[view_model(name = "count")]
    value: Observable<i32>,
}
```

Both roles share one name table.

```compile_fail
use slate_ui::{Observable, ViewModel};

#[derive(ViewModel)]
struct Duplicate {
    #[view_model(property)]
    count: Observable<i32>,
    #[view_model(command, name = "count")]
    increment: fn(),
}
```

A property must provide a display adapter.

```compile_fail,E0277
use slate_ui::ViewModel;

#[derive(ViewModel)]
struct UnsupportedProperty {
    #[view_model(property)]
    count: i32,
}
```

A command must support parameterless invocation.

```compile_fail,E0593
use slate_ui::ViewModel;

#[derive(ViewModel)]
struct UnsupportedCommand {
    #[view_model(command)]
    increment: fn(i32),
}
```
"#
)]
pub trait ViewModel {
    fn resolve(&self, name: &str) -> Option<Member>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Value(i32, Option<Box<dyn FnOnce()>>);
    impl Display for Value {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            Display::fmt(&self.0, formatter)
        }
    }
    impl PartialEq for Value {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }
    impl Drop for Value {
        fn drop(&mut self) {
            if let Some(callback) = self.1.take() {
                callback()
            }
        }
    }

    #[test]
    fn owned_observable_shares_non_clone_values_and_listeners() {
        let value = Observable::new(Value(1, None));
        let property = value.owned_property();
        let notifications = Rc::new(Cell::new(0));
        let count = notifications.clone();
        let _subscription = property.observe(Rc::new(move || count.set(count.get() + 1)));

        assert_eq!(property.text(), "1");
        assert!(value.set(Value(2, None)));
        assert!(!value.set(Value(2, None)));
        assert_eq!(value.text(), "2");
        assert_eq!(property.text(), "2");
        assert_eq!(notifications.get(), 1);
    }

    #[test]
    fn owned_handles_invoke_named_and_closure_commands() {
        struct Increment(Rc<Cell<i32>>);

        impl Command for Increment {
            fn invoke(&self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let count = Rc::new(Cell::new(0));
        Rc::new(Increment(count.clone())).owned_command().invoke();
        let recorded = count.clone();
        let closure: Rc<dyn Command> = Rc::new(move || recorded.set(recorded.get() + 2));
        closure.owned_command().invoke();
        assert_eq!(count.get(), 3);
    }

    #[test]
    fn observable_can_reenter_after_replacing_a_value() {
        let value = Observable::new(Value(0, None));
        let state = value.value.clone();
        let seen = Rc::new(Cell::new(0));
        let record = seen.clone();
        value.set(Value(
            1,
            Some(Box::new(move || record.set(state.borrow().0))),
        ));
        value.set(Value(2, None));
        assert_eq!(seen.get(), 2);
    }

    #[test]
    fn observable_drops_a_later_listener_before_its_turn() {
        let value = Observable::new(0);
        let guards = Rc::new(RefCell::new(None));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let later = guards.clone();
        let records = seen.clone();
        let source = value.clone();
        let _first = value.subscribe(move || {
            records.borrow_mut().push(source.get());
            later.borrow_mut().take();
        });
        *guards.borrow_mut() = Some(value.subscribe(|| panic!("listener should be disconnected")));
        assert!(value.set(1));
        assert!(!value.set(1));
        assert!(value.set(2));
        assert_eq!(&*seen.borrow(), &[1, 2]);
    }
}
