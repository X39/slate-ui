use super::*;
use std::cell::RefCell;

#[derive(Default)]
struct Activity {
    next_root: Cell<usize>,
    layouts: RefCell<Vec<usize>>,
    dropped: RefCell<Vec<usize>>,
    labels_built: Cell<usize>,
}

struct Root {
    id: usize,
    activity: Rc<Activity>,
    children: Vec<Box<dyn Component>>,
}

impl Drop for Root {
    fn drop(&mut self) {
        self.activity.dropped.borrow_mut().push(self.id);
    }
}

impl Component for Root {
    fn measure(&self, size: Size<f32>, scale: ScaleScope) -> Size<f32> {
        for child in &self.children {
            child.measure(size, scale);
        }
        size
    }
    fn arrange(&mut self, size: Size<f32>, scale: ScaleScope) -> Size<f32> {
        self.activity.layouts.borrow_mut().push(self.id);
        for child in &mut self.children {
            child.arrange(size, scale);
        }
        size
    }
    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        for child in &self.children {
            child.render(renderer, scale);
        }
    }
}

struct Label(String);
impl Component for Label {
    fn measure(&self, size: Size<f32>, _: ScaleScope) -> Size<f32> {
        size
    }
    fn arrange(&mut self, size: Size<f32>, _: ScaleScope) -> Size<f32> {
        size
    }
    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        renderer.draw_text(scale, &self.0, 0., 12., Color::BLACK);
    }
}

fn registry(activity: &Rc<Activity>) -> SlateContext {
    let mut registry = SlateContext::new();
    let roots = activity.clone();
    registry.register_factory("", "Root", move |e| {
        let id = roots.next_root.get();
        roots.next_root.set(id + 1);
        Ok(Box::new(Root {
            id,
            activity: roots.clone(),
            children: e
                .take_children()?
                .into_iter()
                .map(|c| c.into_component())
                .collect(),
        }))
    });
    let labels = activity.clone();
    registry.register_factory("", "Label", move |e| {
        let text = e
            .take_property("", "Text")
            .ok_or_else(|| e.token.error("missing Text"))?
            .value;
        labels.labels_built.set(labels.labels_built.get() + 1);
        Ok(Box::new(Label(text)))
    });
    registry.register_factory("", "Numeral", |_| Ok(Box::new(FakeRoot)));
    registry
}

#[test]
fn replacement_is_atomic_across_error_redraw_resize_and_retry() {
    let activity = Rc::new(Activity::default());
    let registry = registry(&activity);
    let counts = Rc::new(Counts::default());
    let id = WindowId::from(1);
    let mut app = test_app();
    let handle = app
        .insert_surface(Box::new(FakeSurface {
            id,
            counts: counts.clone(),
        }))
        .unwrap();
    let original = "<Root><Label Text='Counter'/><Label Text='value'/><Numeral/></Root>";
    app.load_and_mount(handle, &registry, "initial", original)
        .unwrap();
    let frame = |app: &mut App, expected: &[&str]| {
        counts.paint.borrow_mut().clear();
        app.handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(&*counts.paint.borrow(), expected);
    };
    let old = ["Counter", "value", "rectangle"];
    frame(&mut app, &old);
    let requests = counts.redraw_requests.get();
    let rejected = app
        .load_and_mount(handle, &registry, "declaration", "<!DOCTYPE Root><Root/>")
        .unwrap_err();
    assert!(matches!(rejected, AppError::Sxml(ref e) if e.construct == "DOCTYPE"));
    assert_eq!(counts.redraw_requests.get(), requests);
    assert!(activity.dropped.borrow().is_empty());
    frame(&mut app, &old);
    let changed = original.replace("Counter", "Changed");
    for (xml, discarded) in [
        (changed.replace("<Numeral/>", "<Missing/>"), vec![]),
        (format!("{changed}<"), vec![1]),
    ] {
        let requests = counts.redraw_requests.get();
        let layouts = activity.layouts.borrow().clone();
        let draws = counts.draws.get();
        let before = activity.labels_built.get();
        let error = app
            .load_and_mount(handle, &registry, "replacement", &xml)
            .unwrap_err();
        assert!(matches!(error, AppError::Sxml(_)));
        assert_eq!(activity.labels_built.get(), before + 2);
        assert_eq!(counts.redraw_requests.get(), requests);
        assert_eq!(counts.draws.get(), draws);
        assert_eq!(*activity.layouts.borrow(), layouts);
        assert_eq!(*activity.dropped.borrow(), discarded);
        frame(&mut app, &old);
        app.resize(handle, 321 + before as u32, 481).unwrap();
        assert_eq!(activity.layouts.borrow().last(), Some(&0));
        frame(&mut app, &old);
    }
    app.load_and_mount(handle, &registry, "retry", &changed)
        .unwrap();
    assert_eq!(*activity.dropped.borrow(), [1, 0]);
    assert_eq!(activity.layouts.borrow().last(), Some(&2));
    frame(&mut app, &["Changed", "value", "rectangle"]);
    app.close(handle).unwrap();
    let error = app
        .load_and_mount(handle, &registry, "stale", "<")
        .unwrap_err();
    assert!(matches!(error, AppError::StaleWindowHandle));
}

pub(super) fn registry_for_bindings() -> SlateContext {
    registry(&Rc::default())
}
