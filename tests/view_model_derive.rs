use slate_ui::components::TextMetrics;
use slate_ui::sxml::parser::SlateContext;
use slate_ui::{Command, DisplayProperty, Member, Observable, ScaleScope, Subscription, ViewModel};
use std::cell::Cell;
use std::fmt::{self, Display};
use std::rc::Rc;

fn property(model: &impl ViewModel, key: &str) -> Rc<dyn DisplayProperty> {
    let Some(Member::Property(property)) = model.resolve(key) else {
        panic!("missing property {}", key);
    };
    property
}

fn command(model: &impl ViewModel, key: &str) -> Rc<dyn Command> {
    let Some(Member::Command(command)) = model.resolve(key) else {
        panic!("missing command {}", key);
    };
    command
}

#[derive(PartialEq)]
struct DisplayValue(u32);

impl Display for DisplayValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

#[derive(ViewModel)]
#[allow(non_snake_case)]
struct NamedModel {
    #[view_model(property)]
    r#type: Observable<DisplayValue>,
    #[view_model(property)]
    count_value: Observable<i32>,
    #[view_model(property)]
    Count_value: Observable<i32>,
    pub ignored: i32,
}

#[test]
fn names_are_exact_and_only_marked_fields_resolve() {
    let model = NamedModel {
        r#type: Observable::new(DisplayValue(1)),
        count_value: Observable::new(12),
        Count_value: Observable::new(16),
        ignored: 5,
    };

    assert_eq!(model.ignored, 5);
    for unknown in ["ignored", "r#type", "COUNT_VALUE", "unknown"] {
        assert!(model.resolve(unknown).is_none());
    }
    assert_eq!(property(&model, "count_value").text(), "12");
    assert_eq!(property(&model, "Count_value").text(), "16");

    let displayed = property(&model, "type");
    let notifications = Rc::new(Cell::new(0));
    let seen = notifications.clone();
    let _observation = displayed.observe(Rc::new(move || seen.set(seen.get() + 1)));
    assert_eq!(displayed.text(), "1");
    model.r#type.set(DisplayValue(8));
    assert_eq!(displayed.text(), "8");
    assert_eq!(notifications.get(), 1);
}

#[test]
fn unit_empty_and_unmarked_structs_resolve_nothing() {
    #[derive(ViewModel)]
    struct Unit;
    #[derive(ViewModel)]
    struct Empty {}
    #[derive(ViewModel)]
    struct Unmarked<'a> {
        ignored: &'a str,
    }
    let borrowed = String::from("rust only");
    let unmarked = Unmarked { ignored: &borrowed };
    assert_eq!(unmarked.ignored, "rust only");
    for model in [&Unit as &dyn ViewModel, &Empty {}, &unmarked] {
        assert!(model.resolve("ignored").is_none());
    }
}

struct Increment(Observable<i32>);

impl Command for Increment {
    fn invoke(&self) {
        self.0.set(self.0.get() + 1);
    }
}

struct Property(Observable<i32>);

impl DisplayProperty for Property {
    fn text(&self) -> String {
        self.0.text()
    }

    fn observe(&self, callback: Rc<dyn Fn()>) -> Subscription {
        self.0.observe(callback)
    }
}

#[derive(Clone)]
struct SharedProperty(Rc<Property>);

impl DisplayProperty for SharedProperty {
    fn text(&self) -> String {
        self.0.text()
    }

    fn observe(&self, callback: Rc<dyn Fn()>) -> Subscription {
        self.0.observe(callback)
    }
}

type Handle<T> = Rc<T>;

#[derive(ViewModel)]
struct GenericModel<'a, P, C, const N: usize>
where
    P: DisplayProperty,
    C: Command,
{
    #[view_model(property)]
    direct_property: SharedProperty,
    #[view_model(property)]
    typed_property: Handle<P>,
    #[view_model(property)]
    erased_property: Rc<dyn DisplayProperty>,
    #[view_model(command)]
    typed_command: Handle<C>,
    #[view_model(command)]
    erased_command: Rc<dyn Command>,
    #[view_model(command)]
    direct_command: fn(),
    borrowed: &'a [u8; N],
}

#[test]
fn generic_models_share_direct_adapters_and_retain_rc_identity() {
    let state = Observable::new(9);
    let inner_property = Rc::new(Property(state.clone()));
    let inner_command = Rc::new(Increment(state.clone()));
    let erased_property: Rc<dyn DisplayProperty> = inner_property.clone();
    let erased_command: Rc<dyn Command> = inner_command.clone();
    let bytes = Box::new([2_u8; 3]);
    let model = GenericModel {
        direct_property: SharedProperty(inner_property.clone()),
        typed_property: inner_property,
        erased_property: erased_property.clone(),
        typed_command: inner_command,
        erased_command: erased_command.clone(),
        direct_command: || {},
        borrowed: &bytes,
    };
    assert_eq!(model.borrowed, &[2; 3]);
    assert!(model.resolve("borrowed").is_none());

    let direct = property(&model, "direct_property");
    let typed = property(&model, "typed_property");
    let retained = command(&model, "typed_command");
    assert!(Rc::ptr_eq(&typed, &erased_property));
    assert!(Rc::ptr_eq(&retained, &erased_command));
    assert!(Rc::ptr_eq(
        &property(&model, "erased_property"),
        &erased_property
    ));
    assert!(Rc::ptr_eq(
        &command(&model, "erased_command"),
        &erased_command
    ));
    command(&model, "direct_command").invoke();
    drop(model);
    drop(bytes);

    let changes = Rc::new(Cell::new(0));
    let seen = changes.clone();
    let _observation = direct.observe(Rc::new(move || seen.set(seen.get() + 1)));
    retained.invoke();
    assert_eq!(state.get(), 10);
    assert_eq!(typed.text(), "10");
    assert_eq!(direct.text(), "10");
    assert_eq!(changes.get(), 1);
}

struct FixedMetrics;

impl TextMetrics for FixedMetrics {
    fn advance(&self, text: &str, _: ScaleScope) -> f32 {
        text.len() as f32 * 8.0
    }

    fn baseline(&self, _: ScaleScope) -> f32 {
        12.0
    }
}

#[derive(ViewModel)]
struct SxmlModel<C> {
    #[view_model(property, name = "3:prix&税!")]
    value: Observable<i32>,
    #[view_model(name = "add&save", command)]
    increment: C,
}

#[test]
fn overrides_match_xml_decoded_property_and_command_names() {
    let value = Observable::new(7);
    let displayed = value.clone();
    let model = SxmlModel {
        value,
        increment: move || {
            displayed.set(displayed.get() + 1);
        },
    };
    for unknown in ["value", "increment", "3:Prix&税!", "ADD&save"] {
        assert!(model.resolve(unknown).is_none());
    }
    let sxml = r#"<StackPanel xmlns="http://slate-ui.dev/schema">
        <TextBlock Text="{Binding 3:prix&amp;税!}"/>
        <Button Text="Add" onClick="{Callback add&amp;save}"/>
    </StackPanel>"#;
    let controls = SlateContext::with_controls(Rc::new(FixedMetrics));
    let view = controls.load_bound("overrides.sxml", sxml, &model).unwrap();
    let changes = Rc::new(Cell::new(0));
    let observed = changes.clone();
    let _observations = view.subscribe(Rc::new(move || observed.set(observed.get() + 1)));
    command(&model, "add&save").invoke();
    assert_eq!(property(&model, "3:prix&税!").text(), "8");
    assert_eq!(changes.get(), 1);
}
