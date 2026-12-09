use std::{collections::BTreeSet, rc::Rc};
use yew::Reducible;
use zipeek_browser::world_artwork::{ArtworkError, WorldArtwork};
use zipeek_core::material::{Revision, WorldFeatureId};

pub type FeatureIdentities = Rc<BTreeSet<WorldFeatureId>>;

#[derive(Clone, Debug, PartialEq)]
pub enum ArtworkState {
    Loading,
    Ready(WorldArtwork),
    Failed(Rc<ArtworkError>),
}

impl ArtworkState {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Ready(_) => "ready",
            Self::Failed(_) => "failed",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct ArtworkLoad {
    pub revision: Revision,
    pub identities: FeatureIdentities,
}

#[derive(Clone, PartialEq)]
pub struct ArtworkLifecycle {
    revision: Revision,
    identities: FeatureIdentities,
    state: ArtworkState,
}

pub enum ArtworkAction {
    Inventory(FeatureIdentities),
    Retry(Revision),
    Loaded(Revision, Result<WorldArtwork, ArtworkError>),
    AttachmentFailed(Revision, ArtworkError),
}

impl ArtworkLifecycle {
    pub fn new(identities: FeatureIdentities) -> Self {
        Self {
            revision: Revision::INITIAL,
            identities,
            state: ArtworkState::Loading,
        }
    }

    pub fn state(&self) -> &ArtworkState {
        &self.state
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn matches_inventory(&self, identities: &FeatureIdentities) -> bool {
        &self.identities == identities
    }

    pub fn request(&self) -> Option<ArtworkLoad> {
        matches!(self.state, ArtworkState::Loading).then(|| ArtworkLoad {
            revision: self.revision,
            identities: self.identities.clone(),
        })
    }

    fn begin(&mut self) {
        if let Some(next) = self.revision.next() {
            self.revision = next;
            self.state = ArtworkState::Loading;
        } else {
            self.state = ArtworkState::Failed(Rc::new(ArtworkError::RetryExhausted));
        }
    }
}

impl Reducible for ArtworkLifecycle {
    type Action = ArtworkAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ArtworkAction::Inventory(identities) if self.identities != identities => {
                next.identities = identities;
                next.begin();
            }
            ArtworkAction::Retry(revision)
                if revision == self.revision && matches!(self.state, ArtworkState::Failed(_)) =>
            {
                next.begin();
            }
            ArtworkAction::Loaded(revision, result)
                if revision == self.revision && matches!(self.state, ArtworkState::Loading) =>
            {
                next.state = match result {
                    Ok(artwork) => ArtworkState::Ready(artwork),
                    Err(error) => ArtworkState::Failed(Rc::new(error)),
                };
            }
            ArtworkAction::AttachmentFailed(revision, error)
                if revision == self.revision && matches!(self.state, ArtworkState::Ready(_)) =>
            {
                next.state = ArtworkState::Failed(Rc::new(error));
            }
            _ => return self,
        }
        Rc::new(next)
    }
}
