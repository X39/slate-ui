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

fn fixture_context() -> SlateContext {
    let mut registry = SlateContext::new();
    registry.register_factory("", "A", |e| {
        let _ = e.take_property("", "label");
        Ok(Box::new(ScrollBar::new()))
    });
    registry
}

#[test]
fn whole_document_errors_locate_token_or_eof() {
    let registry = fixture_context();
    for (xml, line, column, construct) in [
        ("<A/><A/>", 1, 6, "A"),
        ("<A/>\r\n<", 2, 2, "EOF"),
        ("<A/>\n<next", 2, 6, "EOF"),
        ("<A>", 1, 4, "EOF"),
        ("<A>\r\n</Other>", 2, 3, "Other"),
        ("<A label='é'\r\n broken/>", 2, 2, "broken"),
        ("<!--é--><A/> junk", 1, 14, "junk"),
    ] {
        let err = registry
            .load("source", xml)
            .err()
            .unwrap_or_else(|| panic!("accepted {:?}", xml));
        assert_eq!(
            (
                err.source_name.as_str(),
                err.line,
                err.column,
                err.construct.as_str()
            ),
            ("source", line, column, construct),
            "{}",
            xml
        );
    }
}

#[test]
fn accepts_only_supported_declarations_and_nodes() {
    let registry = fixture_context();
    registry.load("ok", "<?xml version='1.0' encoding='utf-8' standalone='yes'?>\n<!-- before --><A></A><!-- after -->").unwrap();
    for xml in [
        "",
        "  ",
        "<?xml?><A/>",
        "<?xml encoding='UTF-8'?><A/>",
        "<?xml version='1.1'?><A/>",
        "<?xml version='1.0' encoding='ASCII'?><A/>",
        "<?xml version='1.0' standalone='maybe'?><A/>",
        "<?xml version='1.0' standalone='yes' encoding='UTF-8'?><A/>",
        "<A/><?xml version='1.0'?>",
        "<!DOCTYPE A><A/>",
        "<A><![CDATA[bad]]></A>",
        "<?other?><A/>",
        "<!--a--b--><A/>",
        "<A label='unterminated/>",
        "<A label='b'other='x'/>",
        "<A label='<raw'/>",
        "<A>]]></A>",
        "<A/>&#32;",
        "<A/>\u{1}",
        "<:A/>",
        "<A:a:b/>",
        "<1A/>",
        "<A/ >",
        "< A/>",
    ] {
        assert!(registry.load("bad", xml).is_err(), "accepted {:?}", xml);
    }
}
