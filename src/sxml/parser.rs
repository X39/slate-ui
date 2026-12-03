use crate::abstraction::ContextRegisterable;
use crate::abstraction::{Component, DeclarativeComponent};
use crate::components::ScrollBar;
use slate_ui_sxml::DocumentEvent;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

mod template;
use template::{Definition, TemplateOwner};

use super::CompiledDocument;
pub use slate_ui_sxml::{ConstructionError, ExpandedName, Property, SxmlError, Token};

#[cfg(test)]
thread_local! { pub(crate) static PARSES: std::cell::Cell<usize> = const {std::cell::Cell::new(0)}; }

pub const SLATE_NAMESPACE: &str = "http://slate-ui.dev/schema";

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
    button_template: Option<ButtonTemplate>,
}

pub(crate) struct ButtonTemplate {
    pub root: Box<dyn Component>,
    pub pressed: Rc<Cell<bool>>,
}

impl Element {
    pub(crate) fn take_button_template(&mut self) -> Option<ButtonTemplate> {
        self.button_template.take()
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
        if self.button_template.is_some() {
            return Err(self
                .token
                .error("this Button factory does not accept a Template"));
        }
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
    template_owner: Option<TemplateOwner>,
}

impl Bindings<'_> {
    pub(crate) fn template_text(&self, attribute: &Property) -> Result<&str, ConstructionError> {
        self.template_owner
            .as_ref()
            .map(|owner| owner.text.as_str())
            .ok_or_else(|| {
                attribute
                    .token
                    .error("{TemplateBinding Text} requires a Button template")
            })
    }

    pub(crate) fn template_pressed(
        &self,
        attribute: &Property,
    ) -> Result<Rc<Cell<bool>>, ConstructionError> {
        self.template_owner
            .as_ref()
            .map(|owner| owner.pressed.clone())
            .ok_or_else(|| {
                attribute
                    .token
                    .error("PressedBorderBrush requires a Button template")
            })
    }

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
        crate::components::border::register(&mut registry);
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

    /// Construct a generated SXML document using this registry.
    pub fn load_compiled(
        &self,
        document: CompiledDocument,
    ) -> Result<Box<dyn Component>, SxmlError> {
        self.assemble_compiled(document, None).map(|view| view.root)
    }

    /// Construct a generated SXML document and resolve its model bindings.
    pub fn load_compiled_bound(
        &self,
        document: CompiledDocument,
        model: &dyn crate::ViewModel,
    ) -> Result<BoundView, SxmlError> {
        self.assemble_compiled(document, Some(model))
    }

    fn load_document(
        &self,
        source_name: &str,
        xml: &str,
        model: Option<&dyn crate::ViewModel>,
    ) -> Result<BoundView, SxmlError> {
        #[cfg(test)]
        PARSES.set(PARSES.get() + 1);
        let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
        let mut assembly = Assembly::new(self, model);
        slate_ui_sxml::parse(xml, |event| assembly.accept(event))
            .and_then(|()| assembly.finish())
            .map_err(|error| error.in_source(source_name, xml))
    }

    fn assemble_compiled(
        &self,
        document: CompiledDocument,
        model: Option<&dyn crate::ViewModel>,
    ) -> Result<BoundView, SxmlError> {
        let mut assembly = Assembly::new(self, model);
        document
            .instructions
            .iter()
            .try_for_each(|instruction| assembly.accept(instruction.construction_event()))
            .and_then(|()| assembly.finish())
            .map_err(|error| error.in_source(document.source_name, ""))
    }
}

struct Assembly<'a> {
    registry: &'a SlateContext,
    bindings: Bindings<'a>,
    stack: Vec<Element>,
    root: Option<Box<dyn Component>>,
    definitions: BTreeMap<String, Vec<DocumentEvent>>,
    definition: Option<Definition>,
}

impl<'a> Assembly<'a> {
    fn new(registry: &'a SlateContext, model: Option<&'a dyn crate::ViewModel>) -> Self {
        Self {
            registry,
            bindings: Bindings {
                model,
                properties: Vec::new(),
                template_owner: None,
            },
            stack: Vec::new(),
            root: None,
            definitions: BTreeMap::new(),
            definition: None,
        }
    }

    fn accept(&mut self, event: DocumentEvent) -> Result<(), ConstructionError> {
        if let Some(mut definition) = self.definition.take() {
            if definition.accept(event)? {
                self.definitions.insert(definition.key, definition.events);
            } else {
                self.definition = Some(definition);
            }
            return Ok(());
        }
        match event {
            DocumentEvent::Start(token, name, properties) => {
                if self.root.is_some() {
                    return Err(token.error("expected a single document element"));
                }
                if name.namespace == SLATE_NAMESPACE && name.local == "ControlTemplate" {
                    if self.stack.len() != 1 || self.bindings.template_owner.is_some() {
                        return Err(token.error(
                            "ControlTemplate must be a direct child of the document element",
                        ));
                    }
                    let definition = Definition::new(token, properties)?;
                    if self.definitions.contains_key(&definition.key) {
                        return Err(definition.token.error(format!(
                            "duplicate ControlTemplate key '{}'",
                            definition.key
                        )));
                    }
                    self.definition = Some(definition);
                    return Ok(());
                }
                if !self.registry.components.contains_key(&name) {
                    let why = if self
                        .registry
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
                self.stack.push(Element {
                    token,
                    name,
                    properties,
                    content: Vec::new(),
                    button_template: None,
                });
            }
            DocumentEvent::Text(token, value) => {
                let element = self
                    .stack
                    .last_mut()
                    .ok_or_else(|| token.error("text outside document element"))?;
                element.content.push(Content::Text(token, value));
            }
            DocumentEvent::End => {
                let mut element = self.stack.pop().ok_or_else(|| {
                    Token::located("end tag", 1, 1).error("unexpected closing tag")
                })?;
                if element.name.namespace == SLATE_NAMESPACE && element.name.local == "Button" {
                    self.attach_template(&mut element)?;
                }
                let built =
                    self.registry.components[&element.name](&mut element, &mut self.bindings)?;
                element.finish()?;
                if let Some(parent) = self.stack.last_mut() {
                    parent.content.push(Content::Child(Child {
                        token: element.token,
                        name: element.name,
                        built,
                    }));
                } else {
                    self.root = Some(built.into_component());
                }
            }
        }
        Ok(())
    }

    fn attach_template(&mut self, element: &mut Element) -> Result<(), ConstructionError> {
        let Some(reference) = element.take_property("", "Template") else {
            return Ok(());
        };
        if self.bindings.template_owner.is_some() {
            return Err(reference
                .token
                .error("Button.Template cannot be used inside a ControlTemplate"));
        }
        let events = self.definitions.get(&reference.value).ok_or_else(|| {
            reference.token.error(format!(
                "unknown ControlTemplate '{}'. Declare it before this Button.",
                reference.value
            ))
        })?;
        let label = element
            .properties
            .iter()
            .find(|property| property.name.namespace.is_empty() && property.name.local == "Text")
            .ok_or_else(|| element.token.error("Button requires a Text label"))?;
        let pressed = Rc::new(Cell::new(false));
        let mut visual = Assembly::new(self.registry, self.bindings.model);
        visual.bindings.template_owner = Some(TemplateOwner {
            text: label.value.clone(),
            pressed: pressed.clone(),
        });
        for event in events.iter().cloned() {
            visual.accept(event)?;
        }
        let view = visual.finish()?;
        self.bindings.properties.extend(view.properties);
        element.button_template = Some(ButtonTemplate {
            root: view.root,
            pressed,
        });
        Ok(())
    }

    fn finish(self) -> Result<BoundView, ConstructionError> {
        if let Some(definition) = &self.definition {
            return Err(definition.token.error("unclosed ControlTemplate"));
        }
        if let Some(element) = self.stack.last() {
            return Err(element.token.error("unclosed element"));
        }
        let root = self
            .root
            .ok_or_else(|| Token::located("EOF", 1, 1).error("missing document element"))?;
        Ok(BoundView {
            root,
            properties: self.bindings.properties,
        })
    }
}

#[cfg(test)]
mod tests;
