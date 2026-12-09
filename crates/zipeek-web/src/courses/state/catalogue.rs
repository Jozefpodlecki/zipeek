use super::super::error::CoursesFailure;
use std::rc::Rc;
use zipeek_core::material::{MaterialSet, Revision, WorldFeatureId};

pub const SET_PAGE_SIZE: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CataloguePage(u32);

impl CataloguePage {
    pub fn new(index: u32, set_count: u32) -> Option<Self> {
        (index < set_count.div_ceil(SET_PAGE_SIZE).max(1)).then_some(Self(index))
    }

    pub const fn index(self) -> u32 {
        self.0
    }

    pub fn offset(self) -> u32 {
        self.0 * SET_PAGE_SIZE
    }
}

#[derive(Clone, PartialEq)]
pub struct CatalogueRequest {
    pub revision: Revision,
    pub feature: WorldFeatureId,
    pub page: CataloguePage,
}

#[derive(Clone, Default, PartialEq)]
pub enum CatalogueState {
    #[default]
    Closed,
    Loading(CatalogueRequest),
    Ready(CatalogueRequest, Rc<[MaterialSet]>),
    Failed(CatalogueRequest, CoursesFailure),
}

impl CatalogueState {
    pub fn selection(&self) -> Option<&CatalogueRequest> {
        match self {
            Self::Closed => None,
            Self::Loading(request) | Self::Ready(request, _) | Self::Failed(request, _) => {
                Some(request)
            }
        }
    }

    pub fn pending(&self) -> Option<&CatalogueRequest> {
        match self {
            Self::Loading(request) => Some(request),
            _ => None,
        }
    }
}
