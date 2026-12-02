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
fn compiled_construction_does_not_parse_xml() {
    use crate::sxml::compiled::Instruction;

    const DOCUMENT: CompiledDocument = CompiledDocument::new(
        "builtin.sxml",
        &[
            Instruction::Start(("ScrollBar", 1, 2), SLATE_NAMESPACE, "ScrollBar", &[]),
            Instruction::End,
        ],
    );
    let registry = SlateContext::new();
    let before = PARSES.get();
    registry.load_compiled(DOCUMENT).unwrap();
    assert_eq!(PARSES.get(), before);
    registry
        .load(
            "builtin.sxml",
            "<ScrollBar xmlns='http://slate-ui.dev/schema'/>",
        )
        .unwrap();
    assert_eq!(PARSES.get(), before + 1);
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

#[test]
fn declarations_are_rejected_at_markup_boundaries() {
    let registry = fixture_context();
    for prefix in ["", "<!-- prolog -->", "<A/>\n"] {
        let xml = format!("{prefix}<!DOCTYPE A><A/>");
        let err = registry.load("source", &xml).err().unwrap();
        assert_eq!(err.construct, "DOCTYPE");
        assert_eq!(err.column, prefix.rsplit('\n').next().unwrap().len() + 1);
        assert!(err.reason.contains("unsupported"));
    }
    let unknown = registry.load("source", "<!UNSUPPORTED>").err().unwrap();
    assert_eq!(unknown.construct, "declaration");
    assert_eq!(unknown.reason, "unsupported XML construct");
    registry
        .load("comment", "<!-- <!DOCTYPE is literal here --> <A/>")
        .unwrap();
}

#[test]
fn complete_and_incomplete_end_tags_locate_the_required_repair() {
    let registry = fixture_context();
    for (ending, column, construct) in [
        ("</A", 4, "EOF"),
        ("</Other", 8, "EOF"),
        ("</Other>", 3, "Other"),
    ] {
        let err = registry
            .load("tag", &format!("<A>\r\n{ending}"))
            .err()
            .unwrap();
        assert_eq!(
            (err.line, err.column, err.construct.as_str()),
            (2, column, construct)
        );
    }
}

#[test]
fn namespace_declaration_order_and_literal_equivalence() {
    let mut registry = SlateContext::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    for uri in ["urn:a", "urn:b"] {
        let seen = seen.clone();
        registry.register_factory(uri, "Node", move |e| {
            e.take_property("", "xmlnsHint");
            if let Some(p) = e.take_property(uri, "label") {
                assert_eq!(p.value, "Aé");
            }
            e.take_children()?;
            seen.borrow_mut().push(uri);
            Ok(Box::new(ScrollBar::new()))
        });
    }
    for attrs in [
        "xmlnsHint='p' xmlns:p='urn:a'",
        "xmlns:p='urn:a' xmlnsHint='p'",
    ] {
        let xml = format!("<p:Node {attrs}><p:Node xmlnsHint='p' p:label='&#00000000065;&#x00000000E9;' xmlns:p='urn:&#00000000098;'/><p:Node xmlns:p='urn:&#x00000000061;' p:label='Aé'/></p:Node>");
        seen.borrow_mut().clear();
        registry.load("scope", &xml).unwrap();
        assert_eq!(*seen.borrow(), ["urn:b", "urn:a", "urn:a"]);
    }
    for invalid in [
        "&#;",
        "&#x;",
        "&#xD800;",
        "&#x110000;",
        "&#42949672960000;",
        "&#x0;",
        "&#-12;",
    ] {
        let xml = format!("<A label='{invalid}'/>");
        assert!(fixture_context().load("character", &xml).is_err());
    }
}

#[derive(Default)]
struct RetainedText(String);
impl Component for RetainedText {
    fn measure(&self, _: crate::Size<f32>, _: crate::ScaleScope) -> crate::Size<f32> {
        crate::Size::new_units(self.0.len() as f32, 1.)
    }
    fn arrange(&mut self, size: crate::Size<f32>, _: crate::ScaleScope) -> crate::Size<f32> {
        size
    }
    fn render(&self, _: &mut dyn crate::Renderer, _: crate::ScaleScope) {}
}
impl DeclarativeComponent for RetainedText {
    fn create_new_boxed() -> Box<dyn DeclarativeComponent> {
        Box::new(Self::default())
    }
    fn can_set_text(&self) -> bool {
        true
    }
    fn set_text(&mut self, text: String) -> Result<(), Box<dyn std::error::Error>> {
        assert!(self.0.is_empty(), "setter called twice for adjacent data");
        self.0 = text;

        Ok(())
    }
    fn can_add_child(&self) -> bool {
        false
    }
    fn add_child(
        &mut self,
        _: Box<dyn DeclarativeComponent>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        Err("leaf".into())
    }
}

#[test]
fn comments_preserve_declarative_text_and_internal_whitespace() {
    let mut registry = SlateContext::new();
    registry.register_component::<RetainedText>("", "Label");
    let label = registry
        .load(
            "comment",
            "<Label>  Counter<!--a--> <!--b-->value &amp; more  </Label>",
        )
        .unwrap();
    assert_eq!(
        label.measure(
            crate::Size::new_units(100., 10.),
            crate::ScaleScope::new(100, 10, 1., 1.)
        ),
        crate::Size::new_units("  Counter value & more  ".len() as f32, 1.)
    );
}

#[test]
fn explicit_space_reference_is_literal_content() {
    let mut registry = SlateContext::new();
    registry.register_component::<RetainedText>("", "Label");
    let label = registry.load("source", "<Label>&#32;</Label>").unwrap();
    let scale = crate::ScaleScope::new(100, 10, 1., 1.);
    assert_eq!(
        label.measure(crate::Size::new_units(100., 10.), scale),
        crate::Size::new_units(1., 1.)
    );
}

#[test]
fn binding_diagnostic() {
    use crate::components::{Button, TextBlock, TextMetrics};
    use crate::{Member, Observable, ScaleScope, ViewModel};
    struct Model;
    impl ViewModel for Model {
        fn resolve(&self, name: &str) -> Option<Member> {
            match name {
                "value" => Some(Member::Property(Rc::new(Observable::new(1)))),
                "increment" => Some(Member::Command(Rc::new(|| {
                    panic!("command ran during validation")
                }))),
                _ => None,
            }
        }
    }
    struct Metrics;
    impl TextMetrics for Metrics {
        fn advance(&self, _: &str, _: ScaleScope) -> f32 {
            6.
        }
        fn baseline(&self, _: ScaleScope) -> f32 {
            12.
        }
    }
    let mut registry = SlateContext::new();
    Button::register(&mut registry, Rc::new(Metrics));
    TextBlock::register(&mut registry, Rc::new(Metrics));
    for (target, expression, reason, fix) in [
        (
            "TextBlock.Text",
            "{Binding val}",
            "unknown property",
            "Check",
        ),
        (
            "Button.onClick",
            "{Callback typo}",
            "unknown command",
            "Check",
        ),
        (
            "TextBlock.Text",
            "{Binding increment}",
            "is a command",
            "Bind a property",
        ),
        (
            "Button.onClick",
            "{Callback value}",
            "is a property",
            "Bind a command",
        ),
        (
            "Button.onClick",
            "{Binding value}",
            "Invalid command",
            "Use {Callback",
        ),
        (
            "TextBlock.Text",
            "{Binding",
            "Invalid property",
            "Use {Binding",
        ),
        (
            "TextBlock.Text",
            "{Binding value extra}",
            "Invalid property",
            "Use {Binding",
        ),
    ] {
        let (tag, attr) = target.split_once('.').unwrap();
        let label = if tag == "Button" {
            " Text='Increment counter'"
        } else {
            ""
        };
        let xml = format!("<{tag} xmlns='{SLATE_NAMESPACE}'{label}\n    {attr}='{expression}'/>");
        let err = registry.load_bound("bad.sxml", &xml, &Model).err().unwrap();
        assert_eq!(
            (
                err.source_name.as_str(),
                err.line,
                err.column,
                err.construct.as_str()
            ),
            ("bad.sxml", 2, 5, attr)
        );
        assert!(
            err.reason.contains(target) && err.reason.contains(reason) && err.reason.contains(fix),
            "{}",
            err.reason
        );
        assert!(err.reason.contains(
            expression
                .trim_matches(['{', '}'])
                .split_whitespace()
                .last()
                .unwrap()
        ));
    }
    let xml = format!("<TextBlock xmlns='{SLATE_NAMESPACE}'\n    Text='{{Binding value}}'/>");
    let err = registry.load("missing.sxml", &xml).err().unwrap();
    assert_eq!((err.line, err.column), (2, 5));
    assert!(
        err.reason.contains("value")
            && err.reason.contains("TextBlock.Text")
            && err.reason.contains("Supply a view model")
    );
}
