use super::WorldSetLink;
use std::{collections::BTreeSet, rc::Rc};
use yew::Reducible;
use zipeek_core::material::{
    MaterialSet, MaterialSetId, WorldFeature, WorldFeatureId, WorldRegion,
};
use zipeek_db::learning::material_progress::MaterialProgress;

#[derive(Clone, PartialEq, Default)]
pub struct WorldState {
    pub inventory: Option<Result<WorldInventory, String>>,
    pub selection: Option<WorldFeatureId>,
    pub set_page: u32,
    pub details: Option<Result<Vec<MaterialSet>, String>>,
    pub acquisitions: Option<Result<BTreeSet<MaterialSetId>, String>>,
    pub acquiring: BTreeSet<MaterialSetId>,
    pub progress: Option<Vec<MaterialProgress>>,
    pub progress_error: Option<String>,
    pub acquisition_error: Option<String>,
    epoch: u64,
}

#[derive(Clone, PartialEq)]
pub struct WorldInventory {
    pub regions: Vec<WorldRegion>,
    pub features: Vec<WorldFeature>,
    pub links: Vec<WorldSetLink>,
}

pub enum WorldAction {
    Loading,
    ResetProgress,
    Progress(Result<Vec<MaterialProgress>, String>),
    Inventory(Result<WorldInventory, String>),
    Select(u64, Option<WorldFeatureId>, u32),
    Details(u64, Result<Vec<MaterialSet>, String>),
    Acquisitions(Result<BTreeSet<MaterialSetId>, String>),
    Acquiring(MaterialSetId),
    Acquired(MaterialSetId, Result<BTreeSet<MaterialSetId>, String>),
}

impl Reducible for WorldState {
    type Action = WorldAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            WorldAction::Loading => next.inventory = None,
            WorldAction::ResetProgress => {
                next.progress = None;
                next.progress_error = None;
            }
            WorldAction::Progress(result) => match result {
                Ok(rows) => {
                    next.progress = Some(rows);
                    next.progress_error = None;
                }
                Err(error) => next.progress_error = Some(error),
            },
            WorldAction::Inventory(result) => next.inventory = Some(result),
            WorldAction::Select(epoch, feature, page) => {
                next.epoch = epoch;
                next.selection = feature;
                next.set_page = page;
                next.details = None;
                next.acquisition_error = None;
            }
            WorldAction::Details(epoch, result)
                if epoch == next.epoch && next.selection.is_some() =>
            {
                next.details = Some(result)
            }
            WorldAction::Details(..) => return self,
            WorldAction::Acquisitions(result) => match result {
                Ok(mut ids) => {
                    if let Some(Ok(current)) = &next.acquisitions {
                        ids.extend(current.iter().cloned());
                    }
                    next.acquisitions = Some(Ok(ids));
                }
                Err(error) if next.acquisitions.as_ref().is_some_and(Result::is_ok) => {
                    next.acquisition_error = Some(error)
                }
                Err(error) => next.acquisitions = Some(Err(error)),
            },
            WorldAction::Acquiring(id) => {
                next.acquiring.insert(id);
                next.acquisition_error = None;
            }
            WorldAction::Acquired(id, result) => {
                next.acquiring.remove(&id);
                match result {
                    Ok(ids) => {
                        let mut acquired = next
                            .acquisitions
                            .as_ref()
                            .and_then(|result| result.as_ref().ok())
                            .cloned()
                            .unwrap_or_default();
                        acquired.extend(ids);
                        next.acquisitions = Some(Ok(acquired));
                    }
                    Err(error) => next.acquisition_error = Some(error),
                }
            }
        }
        next.into()
    }
}
