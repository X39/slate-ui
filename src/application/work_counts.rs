use super::*;
use crate::components::TextMetrics;
use crate::sxml::parser::PARSES;
use std::cell::RefCell;

mod caption {
    include!("../../examples/retained_counter/caption.rs");
}
mod model {
    include!("../../examples/retained_counter/model.rs");
}
mod view {
    include!("../../examples/retained_counter/view.rs");
}
use view::logical_size;

// Exercise the real retained view with the runtime's default feature set too.
#[cfg(not(feature = "derive"))]
impl crate::ViewModel for model::CounterModel {
    fn resolve(&self, name: &str) -> Option<crate::Member> {
        match name {
            "value" => Some(crate::Member::Property(Rc::new(self.value.clone()))),
            "increment" => Some(crate::Member::Command(self.increment.clone())),
            _ => None,
        }
    }
}

struct Metrics;
impl TextMetrics for Metrics {
    fn advance(&self, text: &str, _: ScaleScope) -> f32 {
        6. * text.chars().count() as f32
    }
    fn baseline(&self, _: ScaleScope) -> f32 {
        12.
    }
}

#[test]
fn work_counts() {
    let capture = Rc::new(Counts::default());
    let id = WindowId::from(1);
    let mut app = test_app();
    let wakes = Rc::new(RefCell::new(Vec::new()));
    let sent = wakes.clone();
    app.send_wake = Rc::new(move |event| sent.borrow_mut().push(event));
    let handle = app
        .insert_surface(Box::new(FakeSurface {
            id,
            counts: capture.clone(),
        }))
        .unwrap();
    let mut delivered = 0;
    let mut settle = |app: &mut App| {
        for _ in 0..16 {
            app.prepare_to_wait();
            for event in wakes.take() {
                app.binding_wake(event);
            }
            let requested = capture.redraw_requests.get();
            if delivered == requested {
                return;
            }
            delivered = requested;
            app.handle_window_event(id, WindowEvent::RedrawRequested)
                .unwrap();
        }
        panic!("redraw loop did not settle");
    };
    let snapshot = || {
        let w = view::ROOT_WORK.get();
        [
            PARSES.get(),
            w.builds,
            w.measures,
            w.arrangements,
            w.draws,
            capture.redraw_requests.get(),
            capture.finished_frames.get(),
        ]
    };
    let mut before = snapshot();
    let mut delta = |name: &str| {
        let now = snapshot();
        let delta: [usize; 7] = std::array::from_fn(|i| now[i] - before[i]);
        before = now;
        println!("{name:>12} {delta:?}");
        delta
    };
    let registry = view::counter_context(Rc::new(Metrics));
    let model = model::CounterModel::new();
    println!("             [parse, build, measure, arrange, draw, request, present]");
    app.load_and_mount_bound(
        handle,
        &registry,
        "counter.sxml",
        view::COUNTER_DOCUMENT,
        &model,
    )
    .unwrap();
    settle(&mut app);
    assert_eq!(
        delta("settle"),
        [1; 7],
        "instrument every actual construction and rendering site"
    );
    assert!(capture.paint.borrow().iter().any(|w| w == "0"));
    for _ in 0..64 {
        settle(&mut app);
    }
    assert_eq!(delta("idle"), [0; 7]);
    model.value.set(0);
    settle(&mut app);
    assert_eq!(delta("equal write"), [0; 7]);
    for (name, values) in [("changed", &[42][..]), ("burst", &[7, 8, 90][..])] {
        capture.paint.borrow_mut().clear();
        for &value in values {
            model.value.set(value);
        }
        settle(&mut app);
        assert!(capture
            .paint
            .borrow()
            .contains(&values.last().unwrap().to_string()));
        assert_eq!(delta(name), [0, 0, 1, 1, 1, 1, 1]);
    }
    app.handle_window_event(id, WindowEvent::RedrawRequested)
        .unwrap();
    assert_eq!(delta("OS expose"), [0, 0, 0, 0, 1, 0, 1]);
}
