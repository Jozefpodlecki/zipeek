use super::LoadState;
use crate::courses::error::CoursesFailure;
use std::collections::{BTreeMap, BTreeSet};
use zipeek_core::material::{MaterialSetId, Revision};

#[derive(Clone, PartialEq)]
pub struct AcquisitionRequest {
    pub revision: Revision,
    pub set: MaterialSetId,
}

#[derive(Clone, PartialEq)]
pub enum SetAcquisition {
    Unavailable,
    Available,
    Pending,
    Acquired,
    Failed(CoursesFailure),
}

impl SetAcquisition {
    pub fn actionable(&self) -> bool {
        matches!(self, Self::Available | Self::Failed(_))
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct AcquisitionRequests {
    pending: BTreeMap<MaterialSetId, AcquisitionRequest>,
    failures: BTreeMap<MaterialSetId, CoursesFailure>,
}

impl AcquisitionRequests {
    pub fn requests(&self) -> Vec<AcquisitionRequest> {
        self.pending.values().cloned().collect()
    }

    pub fn status(
        &self,
        id: &MaterialSetId,
        ownership: &LoadState<BTreeSet<MaterialSetId>>,
    ) -> SetAcquisition {
        let LoadState::Ready(owned) = ownership else {
            return SetAcquisition::Unavailable;
        };
        if owned.contains(id) {
            SetAcquisition::Acquired
        } else if self.pending.contains_key(id) {
            SetAcquisition::Pending
        } else if let Some(error) = self.failures.get(id) {
            SetAcquisition::Failed(error.clone())
        } else {
            SetAcquisition::Available
        }
    }

    pub fn begin(&mut self, request: AcquisitionRequest) {
        self.failures.remove(&request.set);
        self.pending.insert(request.set.clone(), request);
    }

    pub fn complete(
        &mut self,
        request: AcquisitionRequest,
        result: Result<BTreeSet<MaterialSetId>, CoursesFailure>,
        ownership: &mut LoadState<BTreeSet<MaterialSetId>>,
    ) -> bool {
        if self.pending.get(&request.set) != Some(&request) {
            return false;
        }
        self.pending.remove(&request.set);
        match result {
            Ok(mut ids) => {
                if let LoadState::Ready(current) = ownership {
                    ids.extend(current.iter().cloned());
                }
                self.failures.retain(|id, _| !ids.contains(id));
                *ownership = LoadState::Ready(ids);
            }
            Err(error) => {
                if !matches!(ownership, LoadState::Ready(ids) if ids.contains(&request.set)) {
                    self.failures.insert(request.set, error);
                }
            }
        }
        true
    }
}
