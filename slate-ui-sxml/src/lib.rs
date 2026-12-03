//! Shared SXML syntax and optional Cargo code generation.

#[cfg(feature = "build")]
mod codegen;
mod syntax;

#[cfg(feature = "build")]
pub use codegen::{compile, CompileError};

use fast_xml::events::Event;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Debug)]
pub struct Token {
    pub spelling: String,
    position: Position,
}

#[derive(Clone, Debug)]
enum Position {
    Offset(usize),
    Located { line: usize, column: usize },
}

impl Token {
    fn new(spelling: &str, offset: usize) -> Self {
        Self {
            spelling: spelling.into(),
            position: Position::Offset(offset),
        }
    }

    #[doc(hidden)]
    pub fn located(spelling: &str, line: usize, column: usize) -> Self {
        Self {
            spelling: spelling.into(),
            position: Position::Located { line, column },
        }
    }

    fn location(&self, xml: &str) -> (usize, usize) {
        match self.position {
            Position::Offset(offset) => {
                let offset = xml.floor_char_boundary(offset.min(xml.len()));
                let prefix = xml[..offset].replace("\r\n", "\n").replace('\r', "\n");
                let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
                let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
                (line, column)
            }
            Position::Located { line, column } => (line, column),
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

#[derive(Clone)]
pub struct Property {
    pub name: ExpandedName,
    pub token: Token,
    pub value: String,
}

impl ConstructionError {
    #[doc(hidden)]
    pub fn in_source(self, source_name: &str, xml: &str) -> SxmlError {
        let (line, column) = self.token.location(xml);
        SxmlError {
            source_name: source_name.into(),
            line,
            column,
            construct: self.token.spelling,
            reason: self.reason,
        }
    }
}

#[doc(hidden)]
#[derive(Clone)]
pub enum DocumentEvent {
    Start(Token, ExpandedName, Vec<Property>),
    Text(Token, String),
    End,
}

#[derive(Default)]
struct TextContent {
    pending: String,
    token: Option<Token>,
}

impl TextContent {
    fn finish(
        &mut self,
        emit: &mut impl FnMut(DocumentEvent) -> Result<(), ConstructionError>,
    ) -> Result<(), ConstructionError> {
        if let Some(token) = self.token.take() {
            emit(DocumentEvent::Text(
                token,
                std::mem::take(&mut self.pending),
            ))?;
        } else {
            self.pending.clear();
        }
        Ok(())
    }
}

#[doc(hidden)]
pub fn parse(
    xml: &str,
    mut emit: impl FnMut(DocumentEvent) -> Result<(), ConstructionError>,
) -> Result<(), ConstructionError> {
    if let Some((at, c)) = xml.char_indices().find(|&(_, c)| !syntax::legal_char(c)) {
        return Err(Token::new(&format!("U+{:04X}", c as u32), at).error("illegal XML character"));
    }
    let mut reader = fast_xml::Reader::from_str(xml);
    reader.trim_text(false).check_comments(true);
    let mut events = Vec::new();
    let mut namespaces = Namespaces::default();
    let mut stack: Vec<(Token, usize, TextContent)> = Vec::new();
    let mut closed_root = false;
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
                if closed_root {
                    return Err(token.error("expected a single document element"));
                }
                if let Some((_, _, text)) = stack.last_mut() {
                    text.finish(&mut emit)?;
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
                emit(DocumentEvent::Start(token.clone(), name, properties))?;
                stack.push((token, mark, TextContent::default()));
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
                if let Some((_, _, frame)) = stack.last_mut() {
                    let value = syntax::decode(raw_text, &token)?;
                    if frame.token.is_none() && !word.is_empty() {
                        frame.token = Some(token);
                    }
                    frame.pending.push_str(&value);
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
                if let Some((token, _, _)) = stack.last() {
                    return Err(eof.error(format!("unclosed {}", token.spelling)));
                }
                return if closed_root {
                    Ok(())
                } else {
                    Err(eof.error("missing document element"))
                };
            }
            event => {
                let kind = match event {
                    Event::Decl(_) => "XML declaration",
                    Event::CData(_) => "CDATA",
                    Event::DocType(_) => "DOCTYPE",
                    Event::PI(_) => "processing instruction",
                    _ => "XML",
                };
                return Err(Token::new(kind, start).error("unsupported or misplaced XML construct"));
            }
        }
        let (_, mark, mut text) = stack
            .pop()
            .ok_or_else(|| Token::new("end tag", start).error("unexpected closing tag"))?;
        namespaces.restore(mark);
        text.finish(&mut emit)?;
        emit(DocumentEvent::End)?;
        closed_root = stack.is_empty();
        events.clear();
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
