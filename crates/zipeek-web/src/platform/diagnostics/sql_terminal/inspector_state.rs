use std::rc::Rc;

use yew::Reducible;

use crate::platform::diagnostics::CatalogTable;
use crate::platform::diagnostics::{TablePageSize, TableSort};

use super::catalog::{InspectorMode, InspectorResult};

#[derive(Clone, PartialEq)]
pub enum CatalogStatus {
    Loading,
    Ready(Vec<CatalogTable>),
    Failed(String),
}

#[derive(Clone, PartialEq)]
pub struct InspectorState {
    pub(super) catalog: CatalogStatus,
    pub(super) selected: Option<String>,
    pub(super) mode: InspectorMode,
    pub(super) page: usize,
    pub(super) page_size: TablePageSize,
    pub(super) displayed_page_size: TablePageSize,
    pub(super) sort: Option<TableSort>,
    pub(super) refresh: u64,
    pub(super) result: InspectorResult,
    pub(super) loading: bool,
    pub(super) displayed_page: usize,
    pub(super) displayed_sort: Option<TableSort>,
}

impl Default for InspectorState {
    fn default() -> Self {
        Self {
            catalog: CatalogStatus::Loading,
            selected: None,
            mode: InspectorMode::Data,
            page: 0,
            page_size: TablePageSize::default(),
            displayed_page_size: TablePageSize::default(),
            sort: None,
            refresh: 0,
            result: InspectorResult::Loading,
            loading: true,
            displayed_page: 0,
            displayed_sort: None,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct PreviewRequest {
    pub table: Option<String>,
    pub page: usize,
    pub size: TablePageSize,
    pub mode: InspectorMode,
    pub sort: Option<TableSort>,
    pub refresh: u64,
}

impl InspectorState {
    pub fn request(&self) -> PreviewRequest {
        PreviewRequest {
            table: self.selected.clone(),
            page: self.page,
            size: self.page_size,
            mode: self.mode,
            sort: self.sort.clone(),
            refresh: self.refresh,
        }
    }
}

pub enum InspectorAction {
    CatalogLoaded(Result<Vec<CatalogTable>, String>),
    Select(String),
    Mode(InspectorMode),
    Page(usize),
    PageSize(TablePageSize),
    Sort(String),
    Refresh,
    Loading(PreviewRequest),
    Loaded(PreviewRequest, InspectorResult),
}

impl Reducible for InspectorState {
    type Action = InspectorAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            InspectorAction::CatalogLoaded(Ok(tables)) => {
                if !next
                    .selected
                    .as_ref()
                    .is_some_and(|name| tables.iter().any(|table| &table.name == name))
                {
                    next.selected = tables.first().map(|table| table.name.clone());
                    next.page = 0;
                    next.sort = None;
                    next.result = InspectorResult::Loading;
                    next.loading = true;
                }
                next.catalog = CatalogStatus::Ready(tables);
            }
            InspectorAction::CatalogLoaded(Err(error)) => {
                next.catalog = CatalogStatus::Failed(error);
            }
            InspectorAction::Select(table) => {
                if next.selected.as_deref() != Some(table.as_str()) {
                    next.selected = Some(table);
                    next.page = 0;
                    next.sort = None;
                    next.result = InspectorResult::Loading;
                    next.loading = true;
                }
                next.mode = InspectorMode::Data;
            }
            InspectorAction::Mode(mode) => {
                if next.mode != mode {
                    next.result = InspectorResult::Loading;
                    next.loading = true;
                }
                next.mode = mode;
            }
            InspectorAction::Page(page) => {
                if next.page == page {
                    return self;
                }
                next.page = page;
                next.loading = true;
            }
            InspectorAction::PageSize(size) => {
                if next.page_size == size {
                    return self;
                }
                next.page_size = size;
                next.page = 0;
                next.loading = true;
            }
            InspectorAction::Sort(column) => {
                next.sort = match &next.sort {
                    Some(current) if current.column == column => Some(TableSort {
                        column,
                        descending: !current.descending,
                    }),
                    _ => Some(TableSort {
                        column,
                        descending: false,
                    }),
                };
                next.page = 0;
                next.loading = true;
            }
            InspectorAction::Refresh => {
                next.refresh = next.refresh.saturating_add(1);
                next.catalog = CatalogStatus::Loading;
                next.result = InspectorResult::Loading;
                next.loading = true;
            }
            InspectorAction::Loading(request) => {
                if request != next.request() {
                    return self;
                }
                next.loading = true;
                let compatible = matches!(
                    (&next.mode, &next.result),
                    (InspectorMode::Data, InspectorResult::Preview(_))
                        | (InspectorMode::Structure, InspectorResult::Structure(_))
                );
                if !compatible {
                    next.result = InspectorResult::Loading;
                }
            }
            InspectorAction::Loaded(request, result) => {
                if request != next.request() {
                    return self;
                }
                next.displayed_page = next.page;
                next.displayed_page_size = next.page_size;
                next.displayed_sort = next.sort.clone();
                next.result = result;
                next.loading = false;
            }
        }
        Rc::new(next)
    }
}
