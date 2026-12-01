use crate::abstraction::DeclarativeComponent;
use fast_xml::events::Event;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::error::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct ComponentContextKey {
    namespace: String,
    name: String,
}

#[derive(Default)]
pub struct SlateContext {
    components: BTreeMap<ComponentContextKey, Box<dyn Fn() -> Box<dyn DeclarativeComponent>>>,
}

impl SlateContext {
    pub(crate) fn new() -> SlateContext {
        SlateContext {
            components: BTreeMap::new(),
        }
    }
    pub fn register_component<T>(&mut self, namespace: &str, name: &str)
    where
        T: DeclarativeComponent + Sized,
    {
        let key = ComponentContextKey {
            namespace: String::from(namespace),
            name: String::from(name),
        };
        self.components
            .insert(key, Box::new(|| T::create_new_boxed()));
    }
    pub(crate) fn create(
        &self,
        component_name: Cow<str>,
        attributes: Vec<(Cow<str>, Cow<[u8]>)>,
    ) -> Box<dyn DeclarativeComponent> {
        todo!("Somehow register components first and create them here")
    }
}

pub(crate) struct SlateXmlParser {
    slate_context: SlateContext,
}

impl SlateXmlParser {
    pub fn new(slate_context: SlateContext) -> Self {
        SlateXmlParser { slate_context }
    }

    // ToDo: Integrate somewhere
    pub fn parse(&self, xml: &str) -> Result<Box<dyn DeclarativeComponent>, Box<&dyn Error>> {
        let mut reader = fast_xml::Reader::from_str(xml);
        let mut buf = Vec::new();
        self.parse_element(&mut reader, &mut buf)
    }

    fn parse_element(
        &self,
        reader: &mut fast_xml::Reader<&[u8]>,
        buf: &mut Vec<u8>,
    ) -> Result<Box<dyn DeclarativeComponent>, Box<&dyn std::error::Error>> {
        let mut component_stack: Vec<Box<dyn DeclarativeComponent>> = Vec::new();
        loop {
            match reader.read_event(buf) {
                Ok(Event::Start(ref e)) => {
                    let attributes = e.attributes();
                    let attributes = attributes
                        .map(|attribute| match attribute {
                            Ok(attribute) => {
                                (String::from_utf8_lossy(attribute.key), attribute.value)
                            }
                            Err(err) => panic!("{:?}", err),
                        })
                        .collect::<Vec<_>>();
                    let component = String::from_utf8_lossy(e.name());
                    let component = self.slate_context.create(component, attributes);
                    component_stack.push(component);
                }
                Ok(Event::End(ref e)) => {
                    let old_top = component_stack.pop();
                    if let Some(old_top) = old_top {
                        let top_component = component_stack.last_mut();
                        if let Some(top_component) = top_component {
                            if !top_component.can_add_child() {
                                panic!("top component can not add child");
                            }
                            if let Err(err) = top_component.add_child(old_top) {
                                panic!("{:?}", err);
                            }
                        } else {
                            return Ok(old_top);
                        }
                    } else {
                        panic!("top component is null");
                    }
                }
                Ok(Event::Empty(ref e)) => {}
                Ok(Event::Text(ref e)) => {
                    let top_component = component_stack.last_mut();
                    if let Some(top_component) = top_component {
                        if !top_component.can_set_text() {
                            panic!("top component can not set text");
                        }
                        let str = e.unescape_and_decode(&reader).unwrap();
                        if let Err(err) = top_component.set_text(str) {
                            panic!("{:?}", err);
                        }
                    } else {
                        panic!("top component is null");
                    }
                }
                Ok(Event::Comment(ref e)) => {}
                Ok(Event::CData(ref e)) => {
                    panic!("[[CDATA]] is not supported yet")
                }
                Ok(Event::Decl(ref e)) => {
                    panic!("Decl is not supported yet")
                }
                Ok(Event::PI(ref e)) => {
                    panic!("PI is not supported yet")
                }
                Ok(Event::DocType(ref e)) => {
                    panic!("DocType is not supported yet")
                }
                Ok(Event::Eof) => {
                    panic!("Eof is not supported yet")
                }
                Err(err) => {
                    panic!("{:?}", err);
                }
            }
        }
    }
}
