use super::{ConstructionError, Property, Token, SLATE_NAMESPACE};
use slate_ui_sxml::DocumentEvent;
use std::{cell::Cell, rc::Rc};

pub(super) struct TemplateOwner {
    pub text: String,
    pub pressed: Rc<Cell<bool>>,
}

pub(super) struct Definition {
    pub token: Token,
    pub key: String,
    pub events: Vec<DocumentEvent>,
    depth: usize,
}

impl Definition {
    pub fn new(token: Token, properties: Vec<Property>) -> Result<Self, ConstructionError> {
        let mut key = None;
        for property in properties {
            if !property.name.namespace.is_empty() || property.name.local != "Key" {
                return Err(property.token.error("ControlTemplate accepts only Key"));
            }
            if property.value.is_empty() || property.value.chars().any(char::is_whitespace) {
                return Err(property
                    .token
                    .error("ControlTemplate.Key must be a nonempty name without whitespace"));
            }
            key = Some(property.value);
        }
        let key = key.ok_or_else(|| token.error("ControlTemplate requires a Key"))?;
        Ok(Self {
            token,
            key,
            events: Vec::new(),
            depth: 0,
        })
    }

    /// Returns true on the closing tag of the definition itself.
    pub fn accept(&mut self, event: DocumentEvent) -> Result<bool, ConstructionError> {
        match &event {
            DocumentEvent::Start(token, name, _) => {
                if name.namespace == SLATE_NAMESPACE && name.local == "ControlTemplate" {
                    return Err(token.error("ControlTemplate declarations cannot be nested"));
                }
                if self.depth == 0 && !self.events.is_empty() {
                    return Err(token.error("ControlTemplate requires exactly one visual root"));
                }
                self.depth += 1;
            }
            DocumentEvent::End if self.depth == 0 => {
                if self.events.is_empty() {
                    return Err(self.token.error("ControlTemplate requires a visual root"));
                }
                return Ok(true);
            }
            DocumentEvent::End => self.depth -= 1,
            DocumentEvent::Text(token, _) if self.depth == 0 => {
                return Err(token.error("ControlTemplate requires a visual element"));
            }
            DocumentEvent::Text(..) => {}
        }
        self.events.push(event);
        Ok(false)
    }
}
