use crate::abstraction::ContextRegisterable;
use crate::abstraction::{Component, DeclarativeComponent};
use crate::components::ScrollBar;
use fast_xml::events::Event;
use std::collections::BTreeMap;
use std::fmt;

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
}

impl Element {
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

type Factory = dyn Fn(&mut Element) -> Result<Built, ConstructionError>;

pub struct SlateContext {
    components: BTreeMap<ExpandedName, Box<Factory>>,
}

impl Default for SlateContext {
    fn default() -> Self {
        let mut registry = Self {
            components: BTreeMap::new(),
        };
        ScrollBar::register(&mut registry);
        registry
    }
}

impl SlateContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_factory<F>(&mut self, namespace: &str, name: &str, factory: F)
    where
        F: Fn(&mut Element) -> Result<Box<dyn Component>, ConstructionError> + 'static,
    {
        self.insert(namespace, name, move |element| {
            factory(element).map(Built::Plain)
        });
    }

    fn insert(
        &mut self,
        namespace: &str,
        name: &str,
        factory: impl Fn(&mut Element) -> Result<Built, ConstructionError> + 'static,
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
        self.insert(namespace, name, |element| {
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
        self.parse(xml).map_err(|error| {
            let prefix = xml[..error.token.offset]
                .replace("\r\n", "\n")
                .replace('\r', "\n");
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

    fn parse(&self, xml: &str) -> Result<Box<dyn Component>, ConstructionError> {
        let mut reader = fast_xml::Reader::from_str(xml);
        reader.trim_text(false).check_comments(true);
        let mut events = Vec::new();
        let mut namespaces = Vec::new();
        let mut stack: Vec<Element> = Vec::new();
        let mut root = None;
        loop {
            let start = reader.buffer_position();
            let (namespace, event) = reader
                .read_namespaced_event(&mut events, &mut namespaces)
                .map_err(|e| Token::new("XML", start).error(e.to_string()))?;
            let empty = matches!(event, Event::Empty(_));
            match event {
                Event::Start(tag) | Event::Empty(tag) => {
                    let spelling = std::str::from_utf8(tag.name()).expect("source is UTF-8");
                    let token = Token::new(spelling, start + 1);
                    if root.is_some() {
                        return Err(token.error("expected a single document element"));
                    }
                    let name = expanded(&token, namespace)?;
                    if !self.components.contains_key(&name) {
                        return Err(token.error(format!(
                            "unregistered element {{{}}}{}",
                            name.namespace, name.local
                        )));
                    }
                    let mut properties = Vec::new();
                    for attribute in tag.attributes() {
                        let attribute = attribute.map_err(|e| token.error(e.to_string()))?;
                        let key = std::str::from_utf8(attribute.key).expect("source is UTF-8");
                        if key == "xmlns" || key.starts_with("xmlns:") {
                            continue;
                        }
                        let offset = attribute.key.as_ptr() as usize - tag.as_ptr() as usize;
                        let token = Token::new(key, start + 1 + offset);
                        let (uri, _) = reader.attribute_namespace(attribute.key, &namespaces);
                        properties.push(Property {
                            name: expanded(&token, uri)?,
                            value: attribute
                                .unescape_and_decode_value(&reader)
                                .map_err(|e| token.error(e.to_string()))?,
                            token,
                        });
                    }
                    stack.push(Element {
                        token,
                        name,
                        properties,
                        content: Vec::new(),
                    });
                    if !empty {
                        events.clear();
                        continue;
                    }
                }
                Event::End(_) => {}
                Event::Text(text) => {
                    let value = text
                        .unescape_and_decode(&reader)
                        .map_err(|e| Token::new("text", start).error(e.to_string()))?;
                    if !value.chars().all(xml_space) {
                        let token = Token::new("text", start);
                        let frame = stack
                            .last_mut()
                            .ok_or_else(|| token.error("text outside document element"))?;
                        frame.content.push(Content::Text(token, value));
                    }
                    events.clear();
                    continue;
                }
                Event::Decl(_) if start == 0 => {
                    events.clear();
                    continue;
                }
                Event::Comment(_) => {
                    events.clear();
                    continue;
                }
                Event::Eof => {
                    let eof = Token::new("EOF", xml.len());
                    if let Some(frame) = stack.last() {
                        return Err(eof.error(format!("unclosed {}", frame.token.spelling)));
                    }
                    return root.ok_or_else(|| eof.error("missing document element"));
                }
                _ => return Err(Token::new("XML", start).error("unsupported XML construct")),
            }
            let mut element = stack
                .pop()
                .ok_or_else(|| Token::new("end tag", start).error("unexpected closing tag"))?;
            let built = self.components[&element.name](&mut element)?;
            element.finish()?;
            if let Some(parent) = stack.last_mut() {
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

fn expanded(token: &Token, namespace: Option<&[u8]>) -> Result<ExpandedName, ConstructionError> {
    let local = token.spelling.rsplit(':').next().unwrap_or("");
    if namespace.is_none() && token.spelling.contains(':') {
        return Err(token.error("undeclared namespace prefix"));
    }
    let uri = fast_xml::escape::unescape(namespace.unwrap_or_default())
        .map_err(|e| token.error(e.to_string()))?;
    let namespace = std::str::from_utf8(&uri).map_err(|e| token.error(e.to_string()))?;
    Ok(ExpandedName {
        namespace: namespace.into(),
        local: local.into(),
    })
}

#[cfg(test)]
mod tests;
