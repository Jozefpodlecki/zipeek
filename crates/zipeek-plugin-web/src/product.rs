use zipeek_application::dictionary::LexicalEntryDescriptor;
use zipeek_application::preferences::{LexicalFieldSetting, PresentationLayout};

use crate::{ReservedRoute, WebPlugin, WebPluginRegistry, WebRegistrationError};

pub struct ProductComposition {
    pub plugins: &'static [WebPlugin],
    pub drawer_order: &'static [&'static str],
    pub browse_defaults: &'static [LexicalFieldSetting],
    pub browse_layout: PresentationLayout,
    pub browse_example: fn() -> LexicalEntryDescriptor,
}

impl ProductComposition {
    pub fn registry(
        &self,
        reserved: &'static [ReservedRoute],
    ) -> Result<WebPluginRegistry, WebRegistrationError> {
        let mut registry = WebPluginRegistry::new(reserved);
        for plugin in self.plugins {
            registry.register(*plugin)?;
        }
        Ok(registry)
    }
}
