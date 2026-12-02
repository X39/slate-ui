mod syntax;
use crate::abstraction::ContextRegisterable;
use crate::abstraction::{Component, DeclarativeComponent};
use crate::components::ScrollBar;
use fast_xml::events::Event;
use std::collections::BTreeMap;
use std::fmt;

#[cfg(test)]
thread_local! { pub(crate) static PARSES: std::cell::Cell<usize> = const {std::cell::Cell::new(0)}; }

pub const SLATE_NAMESPACE: &str = "http://slate-ui.dev/schema";

#[derive(Clone, Debug)]
pub struct Token {
    pub spelling: String,
    offset: usize,
}

impl Token {
    fn new(spelling: &str, offset: usize) -> Self {
        Self {
            spelling: spelling.into(),
            offset,
        }
    }

    pub fn error(&self, reason: impl Into<String>) -> ConstructionError {
        ConstructionError {
            token: self.clone(),
            reason: reason.into(),
        }
    }
}

#[derive(Debug)]
pub struct ConstructionError {
    token: Token,
    reason: String,
}

#[derive(Debug)]
pub struct SxmlError {
    pub source_name: String,
    pub line: usize,
    pub column: usize,
    pub construct: String,
    pub reason: String,
}

impl fmt::Display for SxmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}: {}",
            self.source_name, self.line, self.column, self.construct, self.reason
        )
    }
}
impl std::error::Error for SxmlError {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExpandedName {
    pub namespace: String,
    pub local: String,
}

pub struct Property {
    pub name: ExpandedName,
    pub token: Token,
    pub value: String,
}

enum Built {
    Plain(Box<dyn Component>),
    Declarative(Box<dyn DeclarativeComponent>),
}

impl Built {
    fn into_component(self) -> Box<dyn Component> {
        match self {
            Self::Plain(c) => c,
            Self::Declarative(c) => c,
        }
    }
}

pub struct Child {
    pub token: Token,
    pub name: ExpandedName,
    built: Built,
}

impl Child {
    pub fn into_component(self) -> Box<dyn Component> {
        self.built.into_component()
    }
}

enum Content {
    Child(Child),
    Text(Token, String),
}

pub struct Element {
    pub token: Token,
    pub name: ExpandedName,
    properties: Vec<Property>,
    content: Vec<Content>,
    pending_text: String,
    text_token: Option<Token>,
}

impl Element {
    fn finish_text(&mut self) {
        if let Some(token) = self.text_token.take() {
            self.content
                .push(Content::Text(token, std::mem::take(&mut self.pending_text)));
        } else {
            self.pending_text.clear();
        }
    }

    pub fn take_property(&mut self, namespace: &str, local: &str) -> Option<Property> {
        let index = self
            .properties
            .iter()
            .position(|p| p.name.namespace == namespace && p.name.local == local)?;
        Some(self.properties.remove(index))
    }

    pub fn take_children(&mut self) -> Result<Vec<Child>, ConstructionError> {
        self.content
            .drain(..)
            .map(|node| match node {
                Content::Child(child) => Ok(child),
                Content::Text(token, _) => Err(token.error("element does not accept text")),
            })
            .collect()
    }

    fn finish(&self) -> Result<(), ConstructionError> {
        if let Some(property) = self.properties.first() {
            return Err(property.token.error("unknown property"));
        }
        match self.content.first() {
            Some(Content::Child(child)) => {
                Err(child.token.error("element does not accept this child"))
            }
            Some(Content::Text(token, _)) => Err(token.error("element does not accept text")),
            None => Ok(()),
        }
    }
}

pub struct Bindings<'a> {
    model: Option<&'a dyn crate::ViewModel>,
    properties: Vec<std::rc::Rc<dyn crate::DisplayProperty>>,
}

impl Bindings<'_> {
    pub fn property(
        &mut self,
        attribute: &Property,
        target: &str,
    ) -> Result<std::rc::Rc<dyn crate::DisplayProperty>, ConstructionError> {
        match self.member(attribute, target, "Binding", "property")? {
            crate::Member::Property(property) => {
                self.properties.push(property.clone());
                Ok(property)
            }
            crate::Member::Command(_) => Err(attribute.token.error(format!(
                "{} is a command; {target} requires a displayable property. Bind a property here.",
                attribute.value
            ))),
        }
    }

    pub fn command(
        &self,
        attribute: &Property,
        target: &str,
    ) -> Result<std::rc::Rc<dyn crate::Command>, ConstructionError> {
        match self.member(attribute, target, "Callback", "command")? {
            crate::Member::Command(command) => Ok(command),
            crate::Member::Property(_) => Err(attribute.token.error(format!(
                "{} is a property; {target} requires a command. Bind a command here.",
                attribute.value
            ))),
        }
    }

    fn member(
        &self,
        attribute: &Property,
        target: &str,
        directive: &str,
        kind: &str,
    ) -> Result<crate::Member, ConstructionError> {
        let expression = attribute.value.trim();
        let mut words = expression
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .unwrap_or("")
            .split_whitespace();
        let (op, name, extra) = (words.next(), words.next(), words.next());
        let Some(name) = name.filter(|s| !s.contains(['{', '}'])) else {
            return Err(attribute.token.error(format!("Invalid {kind} expression '{expression}' for {target}. Use {{{directive} member}}.")));
        };
        if op != Some(directive) || extra.is_some() {
            return Err(attribute.token.error(format!("Invalid {kind} expression '{expression}' for {target}. Use {{{directive} member}}.")));
        }
        let model = self.model.ok_or_else(|| {
            attribute.token.error(format!(
                "Missing model for {kind} '{name}' on {target}. Supply a view model."
            ))
        })?;
        model.resolve(name).ok_or_else(|| attribute.token.error(format!("unknown {kind} '{name}' for {target}. Check the {kind} name against the view model.")))
    }
}

/// A validated component tree whose observations have not yet been attached.
pub struct BoundView {
    pub root: Box<dyn Component>,
    properties: Vec<std::rc::Rc<dyn crate::DisplayProperty>>,
}

impl BoundView {
    /// Connect validated bindings. The owner keeps these guards until detach.
    pub fn subscribe(&self, invalidated: std::rc::Rc<dyn Fn()>) -> Vec<crate::Subscription> {
        self.properties
            .iter()
            .map(|property| property.observe(invalidated.clone()))
            .collect()
    }
}

type Factory = dyn Fn(&mut Element, &mut Bindings<'_>) -> Result<Built, ConstructionError>;

pub struct SlateContext {
    components: BTreeMap<ExpandedName, Box<Factory>>,
}

impl Default for SlateContext {
    fn default() -> Self {
        let mut registry = Self {
            components: BTreeMap::new(),
        };
        ScrollBar::register(&mut registry);
        crate::components::StackPanel::register(&mut registry);
        registry
    }
}

impl SlateContext {
    pub fn new() -> Self {
        Self::default()
    }

    /// Standard SXML controls with the text metrics of the active renderer.
    pub fn with_controls(metrics: std::rc::Rc<dyn crate::components::TextMetrics>) -> Self {
        let mut context = Self::new();
        crate::components::TextBlock::register(&mut context, metrics.clone());
        crate::components::Button::register(&mut context, metrics);
        context
    }

    pub fn register_factory<F>(&mut self, namespace: &str, name: &str, factory: F)
    where
        F: Fn(&mut Element) -> Result<Box<dyn Component>, ConstructionError> + 'static,
    {
        self.register_bound_factory(namespace, name, move |element, _| factory(element));
    }

    pub fn register_bound_factory<F>(&mut self, namespace: &str, name: &str, factory: F)
    where
        F: Fn(&mut Element, &mut Bindings<'_>) -> Result<Box<dyn Component>, ConstructionError>
            + 'static,
    {
        self.insert(namespace, name, move |element, bindings| {
            factory(element, bindings).map(Built::Plain)
        });
    }

    fn insert(
        &mut self,
        namespace: &str,
        name: &str,
        factory: impl Fn(&mut Element, &mut Bindings<'_>) -> Result<Built, ConstructionError> + 'static,
    ) {
        self.components.insert(
            ExpandedName {
                namespace: namespace.into(),
                local: name.into(),
            },
            Box::new(factory),
        );
    }

    pub fn register_component<T: DeclarativeComponent>(&mut self, namespace: &str, name: &str) {
        self.insert(namespace, name, |element, _| {
            let mut result = T::create_new_boxed();
            for node in element.content.drain(..) {
                match node {
                    Content::Text(token, value) if result.can_set_text() => result
                        .set_text(value)
                        .map_err(|e| token.error(e.to_string()))?,
                    Content::Text(token, _) => {
                        return Err(token.error("element does not accept text"))
                    }
                    Content::Child(child) if result.can_add_child() => match child.built {
                        Built::Declarative(c) => {
                            let token = child.token;
                            result
                                .add_child(c)
                                .map_err(|e| token.error(e.to_string()))?;
                        }
                        Built::Plain(_) => {
                            return Err(child.token.error("parent requires a declarative child"))
                        }
                    },
                    Content::Child(child) => {
                        return Err(child.token.error("element does not accept this child"))
                    }
                }
            }
            Ok(Built::Declarative(result))
        });
    }

    pub fn load(&self, source_name: &str, xml: &str) -> Result<Box<dyn Component>, SxmlError> {
        self.load_document(source_name, xml, None)
            .map(|view| view.root)
    }

    pub fn load_bound(
        &self,
        source_name: &str,
        xml: &str,
        model: &dyn crate::ViewModel,
    ) -> Result<BoundView, SxmlError> {
        self.load_document(source_name, xml, Some(model))
    }

    fn load_document(
        &self,
        source_name: &str,
        xml: &str,
        model: Option<&dyn crate::ViewModel>,
    ) -> Result<BoundView, SxmlError> {
        let mut bindings = Bindings {
            model,
            properties: Vec::new(),
        };
        let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
        self.parse(xml, &mut bindings)
            .map(|root| BoundView {
                root,
                properties: bindings.properties,
            })
            .map_err(|error| {
                let offset = xml.floor_char_boundary(error.token.offset.min(xml.len()));
                let prefix = xml[..offset].replace("\r\n", "\n").replace('\r', "\n");
                let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
                let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
                SxmlError {
                    source_name: source_name.into(),
                    line,
                    column,
                    construct: error.token.spelling,
                    reason: error.reason,
                }
            })
    }

    fn parse(
        &self,
        xml: &str,
        bindings: &mut Bindings<'_>,
    ) -> Result<Box<dyn Component>, ConstructionError> {
        #[cfg(test)]
        PARSES.set(PARSES.get() + 1);
        if let Some((at, c)) = xml.char_indices().find(|&(_, c)| !syntax::legal_char(c)) {
            return Err(
                Token::new(&format!("U+{:04X}", c as u32), at).error("illegal XML character")
            );
        }
        let mut reader = fast_xml::Reader::from_str(xml);
        reader.trim_text(false).check_comments(true);
        let mut events = Vec::new();
        let mut namespaces = Namespaces::default();
        let mut stack: Vec<(Element, usize)> = Vec::new();
        let mut root = None;
        let mut consumed = 0;
        loop {
            let start = reader.buffer_position();
            // Comments are the only supported <! markup. Check before asking the
            // pinned reader to parse declaration-specific syntax.
            let tail = xml.get(start..).unwrap_or("");
            if tail.starts_with("<!") && !tail.starts_with("<!--") {
                let kind = if tail.starts_with("<!DOCTYPE") {
                    "DOCTYPE"
                } else if tail.starts_with("<![CDATA[") {
                    "CDATA"
                } else {
                    "declaration"
                };
                return Err(Token::new(kind, start).error("unsupported XML construct"));
            }
            let event = reader.read_event(&mut events).map_err(|error| {
                if !tail.contains('>') || matches!(error, fast_xml::Error::UnexpectedEof(_)) {
                    Token::new("EOF", xml.len()).error("unterminated XML construct")
                } else if let Some(end) = tail.strip_prefix("</") {
                    let name = end.split(|c| xml_space(c) || c == '>').next().unwrap_or("");
                    Token::new(name, start + 2).error(error.to_string())
                } else {
                    Token::new("XML", start).error(error.to_string())
                }
            })?;
            let end = reader.buffer_position().min(xml.len());
            let raw = xml.get(start..end).unwrap_or("");
            // fast-xml reports one byte before the end for a final text event
            // without a following '<'. Track its actual byte count through EOF.
            match &event {
                Event::Text(text) => consumed = start + text.len(),
                Event::Eof => (),
                _ => consumed = end,
            }
            let empty = matches!(event, Event::Empty(_));
            match event {
                Event::Start(tag) | Event::Empty(tag) => {
                    let spelling = std::str::from_utf8(tag.name()).expect("source is UTF-8");
                    let token = Token::new(spelling, start + 1);
                    if !raw.ends_with('>') {
                        return Err(Token::new("EOF", xml.len()).error("unterminated element"));
                    }
                    syntax::check_name(&token)?;
                    if root.is_some() {
                        return Err(token.error("expected a single document element"));
                    }
                    if let Some((parent, _)) = stack.last_mut() {
                        parent.finish_text();
                    }
                    let mark = namespaces.history.len();
                    let mut literals = Vec::new();
                    let mut properties = Vec::new();
                    let mut names = std::collections::BTreeSet::new();
                    let tail_end = end - if empty { 2 } else { 1 };
                    let tail_start = start + 1 + spelling.len();
                    let tail = xml
                        .get(tail_start..tail_end)
                        .ok_or_else(|| token.error("invalid element delimiters"))?;
                    for attr in syntax::attributes(tail, tail_end)? {
                        let value = syntax::decode(attr.raw, &attr.token)?;
                        if attr.key == "xmlns" || attr.key.starts_with("xmlns:") {
                            namespaces.bind(&attr.token, value)?;
                        } else {
                            literals.push((attr.token, value));
                        }
                    }
                    let name = namespaces.expand(&token, true)?;
                    for (token, value) in literals {
                        let name = namespaces.expand(&token, false)?;
                        if !names.insert(name.clone()) {
                            return Err(token.error("duplicate expanded property"));
                        }
                        properties.push(Property { name, value, token });
                    }
                    if !self.components.contains_key(&name) {
                        let why = if self
                            .components
                            .keys()
                            .any(|k| k.namespace == name.namespace)
                        {
                            format!("unregistered element {{{}}}{}", name.namespace, name.local)
                        } else if name.namespace == "http://www.slate-ui.dev/schema" {
                            format!(
                                "unregistered namespace '{}'; use '{}'",
                                name.namespace, SLATE_NAMESPACE
                            )
                        } else {
                            format!("unregistered namespace '{}'", name.namespace)
                        };
                        return Err(token.error(why));
                    }
                    stack.push((
                        Element {
                            token,
                            name,
                            properties,
                            content: Vec::new(),
                            pending_text: String::new(),
                            text_token: None,
                        },
                        mark,
                    ));
                    if !empty {
                        events.clear();
                        continue;
                    }
                }
                Event::End(_) => {
                    if !raw.ends_with('>') {
                        return Err(Token::new("EOF", xml.len()).error("unterminated closing tag"));
                    }
                }
                Event::Text(text) => {
                    let raw_text = std::str::from_utf8(&text).expect("source is UTF-8");
                    let word = raw_text.trim_start_matches(xml_space);
                    let token = Token::new(
                        word.split(xml_space).next().unwrap_or("text"),
                        start + raw_text.len() - word.len(),
                    );
                    if raw_text.contains("]]>") {
                        return Err(token.error("unexpected ']]>' in text"));
                    }
                    if let Some((frame, _)) = stack.last_mut() {
                        let value = syntax::decode(raw_text, &token)?;
                        if frame.text_token.is_none() && !word.is_empty() {
                            frame.text_token = Some(token);
                        }
                        frame.pending_text.push_str(&value);
                    } else if !word.is_empty() {
                        return Err(token.error("text outside document element"));
                    }
                    events.clear();
                    continue;
                }
                Event::Decl(_) if start == 0 && raw.starts_with("<?xml") && raw.ends_with("?>") => {
                    syntax::declaration(raw)?;
                    events.clear();
                    continue;
                }
                Event::Comment(_) => {
                    events.clear();
                    continue;
                }
                Event::Eof => {
                    let eof = Token::new("EOF", xml.len());
                    if consumed < xml.len() {
                        return Err(eof.error("unterminated markup"));
                    }
                    if let Some((frame, _)) = stack.last() {
                        return Err(eof.error(format!("unclosed {}", frame.token.spelling)));
                    }
                    return root.ok_or_else(|| eof.error("missing document element"));
                }
                event => {
                    let kind = match event {
                        Event::Decl(_) => "XML declaration",
                        Event::CData(_) => "CDATA",
                        Event::DocType(_) => "DOCTYPE",
                        Event::PI(_) => "processing instruction",
                        _ => "XML",
                    };
                    return Err(
                        Token::new(kind, start).error("unsupported or misplaced XML construct")
                    );
                }
            }
            let (mut element, mark) = stack
                .pop()
                .ok_or_else(|| Token::new("end tag", start).error("unexpected closing tag"))?;
            namespaces.restore(mark);
            element.finish_text();
            let built = self.components[&element.name](&mut element, bindings)?;
            element.finish()?;
            if let Some((parent, _)) = stack.last_mut() {
                parent.content.push(Content::Child(Child {
                    token: element.token,
                    name: element.name,
                    built,
                }));
            } else {
                root = Some(built.into_component());
            }
            events.clear();
        }
    }
}

fn xml_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";

fn check_binding(token: &Token, value: &str) -> Result<(), ConstructionError> {
    let prefix = token.spelling.strip_prefix("xmlns:").unwrap_or("");
    if prefix == "xmlns"
        || value == "http://www.w3.org/2000/xmlns/"
        || (prefix == "xml") != (value == XML_NAMESPACE)
    {
        return Err(token.error("reserved XML namespace binding"));
    }
    if !prefix.is_empty() && value.is_empty() {
        return Err(token.error("prefixed namespace cannot be empty"));
    }
    Ok(())
}

#[derive(Default)]
struct Namespaces {
    active: BTreeMap<String, String>,
    history: Vec<(String, Option<String>)>,
}

impl Namespaces {
    fn bind(&mut self, token: &Token, uri: String) -> Result<(), ConstructionError> {
        check_binding(token, &uri)?;
        let prefix = token
            .spelling
            .strip_prefix("xmlns:")
            .unwrap_or("")
            .to_owned();
        let previous = self.active.insert(prefix.clone(), uri);
        self.history.push((prefix, previous));
        Ok(())
    }

    fn restore(&mut self, mark: usize) {
        for (prefix, previous) in self.history.drain(mark..).rev() {
            if let Some(previous) = previous {
                self.active.insert(prefix, previous);
            } else {
                self.active.remove(&prefix);
            }
        }
    }

    fn expand(&self, token: &Token, element: bool) -> Result<ExpandedName, ConstructionError> {
        let (namespace, local) = match token.spelling.split_once(':') {
            Some(("xml", local)) => (XML_NAMESPACE, local),
            Some((prefix, local)) => {
                let uri = self
                    .active
                    .get(prefix)
                    .ok_or_else(|| token.error("undeclared namespace prefix"))?;
                (uri.as_str(), local)
            }
            None => {
                let uri = if element {
                    self.active.get("").map(String::as_str).unwrap_or("")
                } else {
                    ""
                };
                (uri, token.spelling.as_str())
            }
        };
        Ok(ExpandedName {
            namespace: namespace.into(),
            local: local.into(),
        })
    }
}

#[cfg(test)]
mod tests;
