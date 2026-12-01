use super::*;
use crate::components::{TextBlock, TextMetrics};

struct Metrics;
impl TextMetrics for Metrics {
    fn advance(&self, text: &str, _: ScaleScope) -> f32 {
        6. * text.chars().count() as f32
    }
    fn baseline(&self, _: ScaleScope) -> f32 {
        12.
    }
}

const SOURCE: &str = r#"<TextBlock xmlns="http://slate-ui.dev/schema" Text="{Binding value}"/>"#;

struct Model {
    value: crate::Observable<i32>,
    lookups: Cell<usize>,
}
impl Model {
    fn new() -> Self {
        Self {
            value: crate::Observable::new(0),
            lookups: Cell::new(0),
        }
    }
}
impl crate::ViewModel for Model {
    fn resolve(&self, name: &str) -> Option<crate::Member> {
        self.lookups.set(self.lookups.get() + 1);
        (name == "value").then(|| crate::Member::Property(Rc::new(self.value.clone())))
    }
}

#[test]
fn bound_value_tracer() {
    let mut registry = SlateContext::new();
    TextBlock::register(&mut registry, Rc::new(Metrics));
    let counts = Rc::new(Counts::default());
    let id = WindowId::from(1);
    let mut app = test_app();
    let handle = app
        .insert_surface(Box::new(FakeSurface {
            id,
            counts: counts.clone(),
        }))
        .unwrap();
    let model = Model::new();
    let queue = Rc::new(std::cell::RefCell::new(Vec::new()));
    let sent = queue.clone();
    app.send_wake = Rc::new(move |w| sent.borrow_mut().push(w));
    app.load_and_mount_bound(handle, &registry, "bound", SOURCE, &model)
        .unwrap();
    app.handle_window_event(id, WindowEvent::RedrawRequested)
        .unwrap();
    assert_eq!(&*counts.paint.borrow(), &["0"]);
    let requests = counts.redraw_requests.get();
    model.value.set(42);
    app.binding_wake(queue.borrow_mut().pop().unwrap());
    assert_eq!(counts.redraw_requests.get(), requests + 1);
    app.handle_window_event(id, WindowEvent::RedrawRequested)
        .unwrap();
    assert_eq!(&*counts.paint.borrow(), &["0", "42"]);
    assert_eq!(model.lookups.get(), 1);
}
