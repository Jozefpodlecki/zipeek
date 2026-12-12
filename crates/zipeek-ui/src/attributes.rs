use std::rc::Rc;
use yew::html::IntoPropValue;
use yew::prelude::*;
use yew::virtual_dom::VNode;

#[derive(Clone, Default, PartialEq)]
pub struct DataAttributes(Vec<(&'static str, AttrValue)>);

impl DataAttributes {
    pub fn with(
        mut self,
        name: &'static str,
        value: impl IntoPropValue<Option<AttrValue>>,
    ) -> Self {
        assert!(name.starts_with("data-"));
        if let Some(value) = value.into_prop_value() {
            self.0.push((name, value));
        }
        self
    }

    pub(super) fn apply(&self, mut html: Html) -> Html {
        if let VNode::VTag(tag) = &mut html {
            let tag = Rc::make_mut(tag);
            for (name, value) in &self.0 {
                tag.add_attribute(name, value.clone());
            }
        }
        html
    }
}
