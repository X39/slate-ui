use super::parser::{ExpandedName, Property, Token};
use slate_ui_sxml::DocumentEvent;

/// A build-time SXML document produced by `slate_ui_sxml::compile`.
///
/// Pass it to a [SlateContext](super::parser::SlateContext) to construct
/// components using the same factories as runtime SXML.
#[derive(Clone, Copy)]
pub struct CompiledDocument {
    pub(super) source_name: &'static str,
    pub(super) instructions: &'static [Instruction],
}

impl CompiledDocument {
    #[doc(hidden)]
    pub const fn new(source_name: &'static str, instructions: &'static [Instruction]) -> Self {
        Self {
            source_name,
            instructions,
        }
    }
}

type Location = (&'static str, usize, usize);

pub enum Instruction {
    Start(Location, &'static str, &'static str, &'static [Attribute]),
    Text(Location, &'static str),
    End,
}

pub struct Attribute(
    pub Location,
    pub &'static str,
    pub &'static str,
    pub &'static str,
);

fn token((spelling, line, column): Location) -> Token {
    Token::located(spelling, line, column)
}

fn name(namespace: &str, local: &str) -> ExpandedName {
    ExpandedName {
        namespace: namespace.into(),
        local: local.into(),
    }
}

impl Instruction {
    pub(super) fn construction_event(&self) -> DocumentEvent {
        match *self {
            Self::Start(location, namespace, local, properties) => DocumentEvent::Start(
                token(location),
                name(namespace, local),
                properties
                    .iter()
                    .map(|&Attribute(location, namespace, local, value)| Property {
                        token: token(location),
                        name: name(namespace, local),
                        value: value.into(),
                    })
                    .collect(),
            ),
            Self::Text(location, value) => DocumentEvent::Text(token(location), value.into()),
            Self::End => DocumentEvent::End,
        }
    }
}
