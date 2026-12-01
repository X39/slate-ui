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
    registry.load("formatted", "<A/>\r\n").unwrap();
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

#[test]
fn namespace_and_property_diagnostics() {
    let mut registry = fixture_context();
    registry.register_factory("", "Limit", |element| {
        let p = element
            .take_property("", "limit")
            .ok_or_else(|| element.token.error("missing limit"))?;
        let n = p.value.parse::<u8>().map_err(|_| {
            p.token
                .error(format!("expected integer in 1..=8, got '{}'", p.value))
        })?;
        if !(1..=8).contains(&n) {
            return Err(p.token.error(format!("expected 1..=8, got {n}")));
        }
        Ok(Box::new(ScrollBar::new()))
    });
    registry.load("source", "<Limit limit='8'/>").unwrap();
    for (xml, token, reason) in [
        ("<A xmlns='urn:unknown'/>", "A", "unregistered namespace"),
        (
            "<A xmlns='http://www.slate-ui.dev/schema'/>",
            "A",
            SLATE_NAMESPACE,
        ),
        ("<Z/>", "Z", "unregistered element"),
        ("<x:A/>", "x:A", "undeclared"),
        ("<A bad='x'/>", "bad", "unknown property"),
        (
            "<A xmlns:p='u' xmlns:q='u' p:k='1' q:k='2'/>",
            "q:k",
            "duplicate",
        ),
        ("<A xmlns:p='urn' xmlns:p='urn'/>", "xmlns:p", "duplicate"),
        ("<A xmlns:xml='wrong'/>", "xmlns:xml", "reserved"),
        ("<A xmlns:p=''/>", "xmlns:p", "empty"),
        (
            "<A xmlns='http://www.w3.org/2000/xmlns/'/>",
            "xmlns",
            "reserved",
        ),
        ("<Limit limit='no'/>", "limit", "got 'no'"),
        ("<Limit limit='9'/>", "limit", "got 9"),
        ("<A><A/></A>", "A", "child"),
    ] {
        let err = registry
            .load("bad", xml)
            .err()
            .unwrap_or_else(|| panic!("accepted {}", xml));
        assert_eq!(err.construct, token, "{}", xml);
        assert!(err.reason.contains(reason), "{}: {}", xml, err);
    }
    let e = registry
        .load("properties", "<A label='éé'\r\n label='éé'/>")
        .err()
        .unwrap();
    assert_eq!((e.line, e.column), (2, 2));
    let e = registry
        .load("late", "<A><A/>\n  <Bad/></A>")
        .err()
        .unwrap();
    assert_eq!((e.line, e.column, e.construct.as_str()), (2, 4, "Bad"));
}

#[test]
fn preserves_and_decodes_literals_once() {
    let mut registry = SlateContext::new();
    registry.register_factory("urn:x", "Literal", |e| {
        assert_eq!(e.take_property("", "value").unwrap().value, " a &lt; é > ");
        Ok(Box::new(ScrollBar::new()))
    });
    registry
        .load(
            "literal",
            "<Literal xmlns='urn:x' value=' a &amp;lt; &#xE9; &gt; '/>",
        )
        .unwrap();
    for xml in [
        "<A label='&custom;'/>",
        "<A label='&#1;'/>",
        "<A xmlns:x='&custom;'/>",
    ] {
        assert!(fixture_context().load("bad", xml).is_err(), "{}", xml);
    }
}
