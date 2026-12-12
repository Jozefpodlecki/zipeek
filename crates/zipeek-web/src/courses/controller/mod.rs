mod hooks;

pub use hooks::use_courses_world;

use super::state::{
    CatalogueState, LoadState, SetAcquisition, WorldAction, WorldInventory, WorldState,
};
use std::{collections::BTreeSet, rc::Rc};
use yew::UseReducerHandle;
use zipeek_core::material::{MaterialSetId, WorldFeatureId};

#[derive(Clone, PartialEq)]
pub struct CoursesWorld(UseReducerHandle<WorldState>);

impl CoursesWorld {
    pub fn inventory(&self) -> &LoadState<Rc<WorldInventory>> {
        &self.0.inventory
    }

    pub fn catalogue(&self) -> &CatalogueState {
        &self.0.catalogue
    }

    pub fn ownership(&self) -> &LoadState<BTreeSet<MaterialSetId>> {
        &self.0.ownership
    }

    pub fn acquisition(&self, id: &MaterialSetId) -> SetAcquisition {
        self.0.acquisition(id)
    }

    pub fn select(&self, feature: Option<WorldFeatureId>) {
        self.0.dispatch(WorldAction::Select(feature));
    }

    pub fn navigate(&self, page: u32) {
        self.0.dispatch(WorldAction::Navigate(page));
    }

    pub fn acquire(&self, id: MaterialSetId) {
        self.0.dispatch(WorldAction::Acquire(id));
    }

    pub fn retry_inventory(&self) {
        self.0.dispatch(WorldAction::RetryInventory);
    }

    pub fn retry_ownership(&self) {
        self.0.dispatch(WorldAction::RetryOwnership);
    }

    pub fn retry_catalogue(&self) {
        self.0.dispatch(WorldAction::RetryCatalogue);
    }
}
