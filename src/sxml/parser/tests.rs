use super::*;
use crate::components::ScrollBar;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn constructors_register_canonical_builtin() {
    for registry in [SlateContext::new(), SlateContext::default()] {
        registry
            .load(
                "builtin",
                r#"<ScrollBar xmlns="http://slate-ui.dev/schema"/>"#,
            )
            .unwrap();
    }
}

#[test]
fn namespaces_select_factories_and_restore_shadowed_bindings() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let mut registry = SlateContext::new();
    for uri in ["urn:a", "urn:b", "urn:a&b"] {
        let calls = calls.clone();
        registry.register_factory(uri, "Node", move |e| {
            e.take_children()?;
            calls.borrow_mut().push(uri);
            Ok(Box::new(ScrollBar::new()))
        });
    }
    registry
        .load(
            "scope",
            r#"<Node xmlns="urn:a" xmlns:x="urn:a" xmlns:y="urn:a">
        <y:Node/><x:Node xmlns:x="urn:b"><x:Node/></x:Node><x:Node/>
        <Node xmlns="urn:a&amp;b"/>
    </Node>"#,
        )
        .unwrap();
    assert_eq!(
        *calls.borrow(),
        ["urn:a", "urn:b", "urn:b", "urn:a", "urn:a&b", "urn:a"]
    );
}
