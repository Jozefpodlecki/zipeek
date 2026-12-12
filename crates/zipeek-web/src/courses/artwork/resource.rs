use super::state::{ArtworkAction, ArtworkLifecycle, ArtworkState, FeatureIdentities};
use crate::platform::browser::use_static_assets;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::http::{CachePolicy, RequestCancellation};
use zipeek_browser::world_artwork::{ArtworkError, WorldArtworkLoader};
use zipeek_core::material::Revision;

#[derive(Clone)]
pub struct ArtworkResource {
    lifecycle: UseReducerHandle<ArtworkLifecycle>,
    identities: FeatureIdentities,
}

impl ArtworkResource {
    pub fn state(&self) -> &ArtworkState {
        if self.lifecycle.matches_inventory(&self.identities) {
            self.lifecycle.state()
        } else {
            &ArtworkState::Loading
        }
    }

    pub fn retry(&self) {
        if matches!(self.state(), ArtworkState::Failed(_)) {
            self.lifecycle
                .dispatch(ArtworkAction::Retry(self.lifecycle.revision()));
        }
    }

    pub fn attachment_failed(&self, error: ArtworkError) {
        if matches!(self.state(), ArtworkState::Ready(_)) {
            self.lifecycle.dispatch(ArtworkAction::AttachmentFailed(
                self.lifecycle.revision(),
                error,
            ));
        }
    }
}

#[hook]
pub fn use_world_artwork(identities: &FeatureIdentities) -> ArtworkResource {
    let loader = WorldArtworkLoader::new(use_static_assets());
    let lifecycle = {
        let identities = identities.clone();
        use_reducer_eq(move || ArtworkLifecycle::new(identities))
    };
    {
        let lifecycle = lifecycle.clone();
        use_effect_with(identities.clone(), move |identities| {
            lifecycle.dispatch(ArtworkAction::Inventory(identities.clone()));
            || ()
        });
    }
    {
        let lifecycle = lifecycle.clone();
        let request = if lifecycle.matches_inventory(identities) {
            lifecycle.request()
        } else {
            None
        };
        use_effect_with((loader, request), move |(loader, request)| {
            let cancellation = request.as_ref().and_then(|request| {
                let revision = request.revision;
                let cancellation = match RequestCancellation::new() {
                    Ok(cancellation) => cancellation,
                    Err(error) => {
                        lifecycle.dispatch(ArtworkAction::Loaded(
                            revision,
                            Err(ArtworkError::Transport(error)),
                        ));
                        return None;
                    }
                };
                let task = cancellation.clone();
                let loader = loader.clone();
                let identities = request.identities.clone();
                let lifecycle = lifecycle.clone();
                let cache = if revision == Revision::INITIAL {
                    CachePolicy::Browser
                } else {
                    CachePolicy::Revalidate
                };
                spawn_local(async move {
                    let result = loader.load(&identities, cache, &task).await;
                    if !task.cancelled() {
                        lifecycle.dispatch(ArtworkAction::Loaded(revision, result));
                    }
                });
                Some(cancellation)
            });
            move || {
                if let Some(cancellation) = cancellation {
                    cancellation.cancel();
                }
            }
        });
    }
    ArtworkResource {
        lifecycle,
        identities: identities.clone(),
    }
}
