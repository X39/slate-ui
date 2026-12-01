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
    fn new(on_attach: impl Fn() + 'static) -> Rc<Self> {
        Rc::new(Self {
            value: crate::Observable::new(0),
            connected: Rc::default(),
            invoked: Rc::default(),
            on_attach: Rc::new(on_attach),
        })
    }
}
impl crate::DisplayProperty for ProbeModel {
    fn text(&self) -> String {
        self.value.get().to_string()
    }
    fn observe(&self, invalidate: Rc<dyn Fn()>) -> crate::Subscription {
        (self.on_attach)();
        let calls = self.invoked.clone();
        let guard = self.value.subscribe(move || {
            calls.set(calls.get() + 1);
            invalidate()
        });
        let live = self.connected.clone();
        live.set(live.get() + 1);
        crate::Subscription::new(move || {
            drop(guard);
            live.set(live.get() - 1)
        })
    }
}
impl crate::ViewModel for Rc<ProbeModel> {
    fn resolve(&self, name: &str) -> Option<crate::Member> {
        (name == "value").then(|| crate::Member::Property(self.clone()))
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
        let handle = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: counts.clone(),
            }))
            .unwrap();
        let mut registry = super::replacement_tests::registry_for_bindings();
        TextBlock::register(&mut registry, Rc::new(Metrics));
        Self {
            app,
            id,
            handle,
            counts,
            wakes,
            registry,
        }
    }
    fn mount(&mut self, model: &dyn crate::ViewModel) {
        self.app
            .load_and_mount_bound(self.handle, &self.registry, "bound", SOURCE, model)
            .unwrap();
    }
    fn frame(&mut self) {
        self.counts.paint.borrow_mut().clear();
        self.app
            .handle_window_event(self.id, WindowEvent::RedrawRequested)
            .unwrap();
    }
}

#[test]
fn binding_replacement() {
    let mut h = Harness::new();
    let a = ProbeModel::new(|| {});
    h.mount(&a);
    let old = a.clone();
    let b = ProbeModel::new(move || {
        old.value.set(33);
    });
    let bad = format!(
        "<Root>{}{}</Root>",
        SOURCE,
        SOURCE.replace("Binding value", "Binding missing")
    );
    assert!(h
        .app
        .load_and_mount_bound(h.handle, &h.registry, "candidate", &bad, &b)
        .is_err());
    b.value.set(7);
    assert_eq!(b.connected.get(), 0);
    assert!(h.wakes.borrow().is_empty());
    a.value.set(1);
    let pending = h.wakes.borrow_mut().pop().unwrap();
    h.frame();
    assert_eq!(&*h.counts.paint.borrow(), &["1"]);
    h.mount(&b);
    assert_eq!(
        a.invoked.get(),
        1,
        "old observer ran during activation of its replacement"
    );
    assert_eq!(a.connected.get(), 0);
    assert_eq!(b.connected.get(), 1);
    b.value.set(8);
    let requests = h.counts.redraw_requests.get();
    h.app.binding_wake(pending);
    assert_eq!(h.counts.redraw_requests.get(), requests);
    h.app.binding_wake(h.wakes.borrow_mut().pop().unwrap());
    assert_eq!(h.counts.redraw_requests.get(), requests + 1);
    h.frame();
    assert_eq!(&*h.counts.paint.borrow(), &["8"]);
    h.app.mount(h.handle, Box::new(FakeRoot)).unwrap();
    assert_eq!(b.connected.get(), 0);
    h.mount(&a);
    h.app
        .load_and_mount(h.handle, &h.registry, "static", "<Numeral/>")
        .unwrap();
    assert_eq!(a.connected.get(), 0);
}

#[test]
fn binding_lifecycle_detaches_on_close_destroy_and_surface_errors() {
    for transition in [
        "close",
        "failed close",
        "destroy",
        "resize",
        "start",
        "finish",
    ] {
        let mut h = Harness::new();
        let model = ProbeModel::new(|| {});
        h.mount(&model);
        model.value.set(1);
        let pending = h.wakes.borrow_mut().pop().unwrap();
        match transition {
            "close" => h.app.close(h.handle).unwrap(),
            "failed close" => {
                h.counts.fail_close.set(true);
                h.app.close(h.handle).unwrap_err();
            }
            "destroy" => {
                h.app.destroy_window(h.id).unwrap();
            }
            "resize" => {
                h.counts.fail_resize.set(true);
                h.app.resize(h.handle, 20, 20).unwrap_err();
            }
            other => {
                if other == "start" {
                    h.counts.fail_start.set(true)
                } else {
                    h.counts.fail_present.set(true)
                }
                h.app
                    .handle_window_event(h.id, WindowEvent::RedrawRequested)
                    .unwrap_err();
            }
        }
        assert_eq!(model.connected.get(), 0, "{transition}");
        model.value.set(2);
        assert!(h.wakes.borrow().is_empty());
        let requests = h.counts.redraw_requests.get();
        h.app.binding_wake(pending.clone());
        assert_eq!(h.counts.redraw_requests.get(), requests);
        h.app.destroy_window(h.id).unwrap();
        let next = h
            .app
            .insert_surface(Box::new(FakeSurface {
                id: h.id,
                counts: h.counts.clone(),
            }))
            .unwrap();
        assert_eq!(next.index, h.handle.index);
        assert_ne!(next.generation, h.handle.generation);
        h.app.binding_wake(pending);
        assert_eq!(h.counts.redraw_requests.get(), requests);
    }
}

#[test]
fn binding_lifecycle_suspend_restore_and_other_window() {
    let mut h = Harness::new();
    let a = ProbeModel::new(|| {});
    let b = ProbeModel::new(|| {});
    h.mount(&a);
    let id = WindowId::from(2);
    let counts = Rc::new(Counts::default());
    let other = h
        .app
        .insert_surface(Box::new(FakeSurface {
            id,
            counts: counts.clone(),
        }))
        .unwrap();
    h.app
        .load_and_mount_bound(other, &h.registry, "other", SOURCE, &b)
        .unwrap();
    a.value.set(1);
    h.app.resize(h.handle, 0, 320).unwrap();
    let requests = h.counts.redraw_requests.get();
    a.value.set(2);
    a.value.set(3);
    b.value.set(42);
    for wake in h.wakes.take() {
        h.app.binding_wake(wake);
    }
    h.frame();
    assert_eq!(h.counts.redraw_requests.get(), requests);
    assert_eq!(h.counts.presents.get(), 0);
    h.app
        .handle_window_event(id, WindowEvent::RedrawRequested)
        .unwrap();
    assert_eq!(&*counts.paint.borrow(), &["42"]);
    h.app.resize(h.handle, 320, 480).unwrap();
    h.frame();
    assert_eq!(&*h.counts.paint.borrow(), &["3"]);
    assert_eq!(a.connected.get(), 1);
}
