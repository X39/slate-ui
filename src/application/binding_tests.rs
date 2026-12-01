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

struct ProbeModel {
    value: crate::Observable<i32>,
    connected: Rc<Cell<usize>>,
    invoked: Rc<Cell<usize>>,
    on_attach: Rc<dyn Fn()>,
}
impl ProbeModel {
    fn new(on_attach: impl Fn()+'static) -> Rc<Self> {
        Rc::new(Self { value: crate::Observable::new(0), connected: Rc::default(), invoked: Rc::default(), on_attach: Rc::new(on_attach) })
    }
}
impl crate::DisplayProperty for ProbeModel {
    fn text(&self) -> String { self.value.get().to_string() }
    fn observe(&self, invalidate: Rc<dyn Fn()>) -> crate::Subscription {
        (self.on_attach)();
        let calls = self.invoked.clone();
        let guard = self.value.subscribe(move || {calls.set(calls.get()+1); invalidate()});
        let live = self.connected.clone();
        live.set(live.get()+1);
        crate::Subscription::new(move || {drop(guard); live.set(live.get()-1)})
    }
}
impl crate::ViewModel for Rc<ProbeModel> {
    fn resolve(&self, name: &str) -> Option<crate::Member> {
        (name=="value").then(|| crate::Member::Property(self.clone()))
    }
}

struct Harness {
    app: App,
    id: WindowId,
    handle: WindowHandle,
    counts: Rc<Counts>,
    wakes: Rc<std::cell::RefCell<Vec<BindingWake>>>,
    registry: SlateContext,
}
impl Harness {
    fn new() -> Self {
        let mut app = test_app();
        let wakes = Rc::new(std::cell::RefCell::new(Vec::new()));
        let sent = wakes.clone();
        app.send_wake = Rc::new(move |w| sent.borrow_mut().push(w));
        let id = WindowId::from(1);
        let counts = Rc::new(Counts::default());
        let handle = app.insert_surface(Box::new(FakeSurface {id,counts:counts.clone()})).unwrap();
        let mut registry = super::replacement_tests::registry_for_bindings();
        TextBlock::register(&mut registry, Rc::new(Metrics));
        Self {app,id,handle,counts,wakes,registry}
    }
    fn mount(&mut self, model: &dyn crate::ViewModel) {
        self.app.load_and_mount_bound(self.handle,&self.registry,"bound",SOURCE,model).unwrap();
    }
    fn frame(&mut self) {
        self.counts.paint.borrow_mut().clear();
        self.app.handle_window_event(self.id, WindowEvent::RedrawRequested).unwrap();
    }
}

#[test]
fn binding_replacement() {
    let mut h = Harness::new();
    let a = ProbeModel::new(|| {});
    h.mount(&a);
    let old = a.clone();
    let b = ProbeModel::new(move || { old.value.set(33); });
    let bad = format!("<Root>{}{}</Root>", SOURCE, SOURCE.replace("Binding value","Binding missing"));
    assert!(h.app.load_and_mount_bound(h.handle,&h.registry,"candidate",&bad,&b).is_err());
    b.value.set(7);
    assert_eq!(b.connected.get(),0);
    assert!(h.wakes.borrow().is_empty());
    a.value.set(1);
    let pending = h.wakes.borrow_mut().pop().unwrap();
    h.frame();
    assert_eq!(&*h.counts.paint.borrow(), &["1"]);
    h.mount(&b);
    assert_eq!(a.invoked.get(),1,"old observer ran during activation of its replacement");
    assert_eq!(a.connected.get(),0);
    assert_eq!(b.connected.get(),1);
    b.value.set(8);
    let requests = h.counts.redraw_requests.get();
    h.app.binding_wake(pending);
    assert_eq!(h.counts.redraw_requests.get(),requests);
    h.app.binding_wake(h.wakes.borrow_mut().pop().unwrap());
    assert_eq!(h.counts.redraw_requests.get(),requests+1);
    h.frame();
    assert_eq!(&*h.counts.paint.borrow(), &["8"]);
    h.app.mount(h.handle,Box::new(FakeRoot)).unwrap();
    assert_eq!(b.connected.get(),0);
    h.mount(&a);
    h.app.load_and_mount(h.handle,&h.registry,"static","<Numeral/>").unwrap();
    assert_eq!(a.connected.get(),0);
}
