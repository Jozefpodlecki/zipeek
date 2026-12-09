mod error;
mod loader;
mod validation;

pub use error::ArtworkError;
pub use loader::WorldArtworkLoader;

use web_sys::Element;

#[derive(Clone, Debug, PartialEq)]
pub struct WorldArtwork(Element);

pub struct ArtworkAttachment {
    host: Element,
    artwork: Element,
}

impl WorldArtwork {
    pub fn attach(&self, host: &Element) -> Result<ArtworkAttachment, ArtworkError> {
        if self.0.parent_element().is_some() || host.first_child().is_some() {
            return Err(ArtworkError::Structure("Artwork host is already occupied"));
        }
        host.append_child(&self.0)
            .map_err(|error| ArtworkError::browser("attach world artwork", error))?;
        Ok(ArtworkAttachment {
            host: host.clone(),
            artwork: self.0.clone(),
        })
    }
}

impl Drop for ArtworkAttachment {
    fn drop(&mut self) {
        if self.artwork.parent_element().as_ref() == Some(&self.host) {
            let _ = self.host.remove_child(&self.artwork);
        }
    }
}
