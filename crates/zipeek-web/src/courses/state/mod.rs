mod acquisition;
mod catalogue;
mod inventory;

pub use acquisition::{AcquisitionRequest, SetAcquisition};
pub use catalogue::{CatalogueRequest, CatalogueState, SET_PAGE_SIZE};
pub use inventory::WorldInventory;

use super::error::CoursesFailure;
use acquisition::AcquisitionRequests;
use catalogue::CataloguePage;
use std::{collections::BTreeSet, rc::Rc};
use yew::Reducible;
use zipeek_core::material::{MaterialSet, MaterialSetId, Revision, WorldFeatureId};

#[derive(Clone, Default, PartialEq)]
pub enum LoadState<T> {
    #[default]
    Idle,
    Loading(Revision),
    Ready(T),
    Failed(CoursesFailure),
}

impl<T> LoadState<T> {
    pub fn request(&self) -> Option<Revision> {
        match self {
            Self::Loading(revision) => Some(*revision),
            _ => None,
        }
    }

    pub const fn label(&self) -> &'static str {
        match self {
            Self::Idle | Self::Loading(_) => "loading",
            Self::Ready(_) => "ready",
            Self::Failed(_) => "failed",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct WorldState {
    revision: Revision,
    pub inventory: LoadState<Rc<WorldInventory>>,
    pub catalogue: CatalogueState,
    pub ownership: LoadState<BTreeSet<MaterialSetId>>,
    acquisitions: AcquisitionRequests,
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            revision: Revision::INITIAL,
            inventory: LoadState::Idle,
            catalogue: CatalogueState::Closed,
            ownership: LoadState::Idle,
            acquisitions: AcquisitionRequests::default(),
        }
    }
}

pub enum WorldAction {
    Initialize,
    RetryInventory,
    RetryOwnership,
    Inventory(Revision, Result<WorldInventory, CoursesFailure>),
    Ownership(Revision, Result<BTreeSet<MaterialSetId>, CoursesFailure>),
    Select(Option<WorldFeatureId>),
    Navigate(u32),
    RetryCatalogue,
    Catalogue(CatalogueRequest, Result<Vec<MaterialSet>, CoursesFailure>),
    Acquire(MaterialSetId),
    Acquired(
        AcquisitionRequest,
        Result<BTreeSet<MaterialSetId>, CoursesFailure>,
    ),
}

impl WorldState {
    pub fn acquisition(&self, id: &MaterialSetId) -> SetAcquisition {
        self.acquisitions.status(id, &self.ownership)
    }

    pub fn pending_acquisitions(&self) -> Vec<AcquisitionRequest> {
        self.acquisitions.requests()
    }

    fn next_revision(&mut self) -> Option<Revision> {
        if let Some(revision) = self.revision.next() {
            self.revision = revision;
            Some(revision)
        } else {
            self.inventory = LoadState::Failed(CoursesFailure::revision_exhausted());
            self.catalogue = CatalogueState::Closed;
            self.ownership = LoadState::Idle;
            self.acquisitions = AcquisitionRequests::default();
            None
        }
    }

    fn request_catalogue(&mut self, feature: WorldFeatureId, index: u32) -> bool {
        let LoadState::Ready(inventory) = &self.inventory else {
            return false;
        };
        let Some(feature_data) = inventory.feature(&feature) else {
            return false;
        };
        let Some(page) = CataloguePage::new(index, feature_data.set_count) else {
            return false;
        };
        if self
            .catalogue
            .pending()
            .is_some_and(|request| request.feature == feature && request.page == page)
        {
            return false;
        }
        if let Some(revision) = self.next_revision() {
            self.catalogue = CatalogueState::Loading(CatalogueRequest {
                revision,
                feature,
                page,
            });
        }
        true
    }
}

impl Reducible for WorldState {
    type Action = WorldAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            WorldAction::Initialize => {
                if let Some(revision) = next.next_revision() {
                    next.inventory = LoadState::Loading(revision);
                    next.ownership = LoadState::Loading(revision);
                    next.catalogue = CatalogueState::Closed;
                    next.acquisitions = AcquisitionRequests::default();
                }
            }
            WorldAction::RetryInventory if matches!(self.inventory, LoadState::Failed(_)) => {
                if let Some(revision) = next.next_revision() {
                    next.inventory = LoadState::Loading(revision);
                    next.catalogue = CatalogueState::Closed;
                    if matches!(self.ownership, LoadState::Failed(_) | LoadState::Idle) {
                        next.ownership = LoadState::Loading(revision);
                    }
                }
            }
            WorldAction::RetryOwnership if matches!(self.ownership, LoadState::Failed(_)) => {
                if let Some(revision) = next.next_revision() {
                    next.ownership = LoadState::Loading(revision);
                }
            }
            WorldAction::Inventory(revision, result)
                if self.inventory.request() == Some(revision) =>
            {
                next.inventory = match result {
                    Ok(inventory) => LoadState::Ready(Rc::new(inventory)),
                    Err(error) => LoadState::Failed(error),
                };
            }
            WorldAction::Ownership(revision, result)
                if self.ownership.request() == Some(revision) =>
            {
                next.ownership = match result {
                    Ok(owned) => LoadState::Ready(owned),
                    Err(error) => LoadState::Failed(error),
                };
            }
            WorldAction::Select(None) => {
                next.catalogue = CatalogueState::Closed;
            }
            WorldAction::Select(Some(feature)) => {
                if !next.request_catalogue(feature, 0) {
                    return self;
                }
            }
            WorldAction::Navigate(page) => {
                let Some(request) = self.catalogue.selection() else {
                    return self;
                };
                if !next.request_catalogue(request.feature.clone(), page) {
                    return self;
                }
            }
            WorldAction::RetryCatalogue => {
                let CatalogueState::Failed(request, _) = &self.catalogue else {
                    return self;
                };
                if !next.request_catalogue(request.feature.clone(), request.page.index()) {
                    return self;
                }
            }
            WorldAction::Catalogue(request, result)
                if self.catalogue.pending() == Some(&request) =>
            {
                next.catalogue = match result {
                    Ok(sets) => CatalogueState::Ready(request, sets.into()),
                    Err(error) => CatalogueState::Failed(request, error),
                };
            }
            WorldAction::Acquire(id) => {
                let CatalogueState::Ready(_, sets) = &self.catalogue else {
                    return self;
                };
                if !sets.iter().any(|set| set.id == id) || !self.acquisition(&id).actionable() {
                    return self;
                }
                if let Some(revision) = next.next_revision() {
                    next.acquisitions
                        .begin(AcquisitionRequest { revision, set: id });
                }
            }
            WorldAction::Acquired(request, result) => {
                if !next
                    .acquisitions
                    .complete(request, result, &mut next.ownership)
                {
                    return self;
                }
            }
            _ => return self,
        }
        Rc::new(next)
    }
}
