use std::rc::Rc;

use yew::Reducible;

use crate::services::database::{CatalogTable, TableSort};

use super::catalog::{InspectorMode, InspectorResult};

#[derive(Clone, PartialEq)]
pub(super) enum CatalogStatus {
    Loading,
    Ready(Vec<CatalogTable>),
    Failed(String),
}

#[derive(Clone, PartialEq)]
pub(super) struct InspectorState {
    pub(super) catalog: CatalogStatus,
    pub(super) selected: Option<String>,
    pub(super) mode: InspectorMode,
    pub(super) page: usize,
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
            sort: None,
            refresh: 0,
            result: InspectorResult::Loading,
            loading: true,
            displayed_page: 0,
            displayed_sort: None,
        }
    }
}

pub(super) enum InspectorAction {
    CatalogLoaded(Result<Vec<CatalogTable>, String>),
    Select(String),
    Mode(InspectorMode),
    Page(usize),
    Sort(String),
    Refresh,
    Loading,
    Loaded(InspectorResult),
}

impl Reducible for InspectorState {
    type Action = InspectorAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            InspectorAction::CatalogLoaded(Ok(tables)) => {
                if !next.selected.as_ref().is_some_and(|name| {
                    tables.iter().any(|table| &table.name == name)
                }) {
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
                next.page = 0;
            }
            InspectorAction::Page(page) => next.page = page,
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
            }
            InspectorAction::Refresh => {
                next.refresh = next.refresh.saturating_add(1);
                next.catalog = CatalogStatus::Loading;
                next.result = InspectorResult::Loading;
                next.loading = true;
            }
            InspectorAction::Loading => {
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
            InspectorAction::Loaded(result) => {
                next.displayed_page = next.page;
                next.displayed_sort = next.sort.clone();
                next.result = result;
                next.loading = false;
            },
        }
        Rc::new(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(name: &str) -> CatalogTable {
        CatalogTable {
            name: name.into(),
            kind: "BASE TABLE".into(),
        }
    }

    #[test]
    fn table_change_resets_sort_and_page() {
        let mut state = Rc::new(InspectorState::default());
        state = state.reduce(InspectorAction::CatalogLoaded(Ok(vec![table("words"), table("characters")])));
        state = state.reduce(InspectorAction::Sort("name".into()));
        state = state.reduce(InspectorAction::Page(3));
        state = state.reduce(InspectorAction::Select("characters".into()));
        assert_eq!(state.selected.as_deref(), Some("characters"));
        assert_eq!(state.page, 0);
        assert!(state.sort.is_none());
        assert_eq!(state.mode, InspectorMode::Data);
    }

    #[test]
    fn catalog_refresh_preserves_valid_selection_and_reconciles_removed_tables() {
        let mut state = Rc::new(InspectorState::default());
        state = state.reduce(InspectorAction::CatalogLoaded(Ok(vec![table("words"), table("characters")])));
        state = state.reduce(InspectorAction::Select("characters".into()));
        state = state.reduce(InspectorAction::CatalogLoaded(Ok(vec![table("characters")])));
        assert_eq!(state.selected.as_deref(), Some("characters"));
        state = state.reduce(InspectorAction::CatalogLoaded(Ok(vec![table("words")])));
        assert_eq!(state.selected.as_deref(), Some("words"));
    }

    #[test]
    fn loading_preserves_compatible_preview_on_sort_and_page_changes() {
        use crate::services::database::TablePreview;

        let mut state = Rc::new(InspectorState::default());
        state = state.reduce(InspectorAction::CatalogLoaded(Ok(vec![table("words")])));
        state = state.reduce(InspectorAction::Loaded(InspectorResult::Preview(TablePreview {
            columns: Vec::new(),
            rows: Vec::new(),
            has_more: false,
            total_rows: 0,
        })));
        state = state.reduce(InspectorAction::Sort("name".into()));
        state = state.reduce(InspectorAction::Loading);
        assert!(state.loading);
        assert!(matches!(state.result, InspectorResult::Preview(_)));
        assert!(state.displayed_sort.is_none());
        state = state.reduce(InspectorAction::Select("other".into()));
        assert!(matches!(state.result, InspectorResult::Loading));
    }

    #[test]
    fn sorting_toggles_direction_and_resets_page() {
        let mut state = Rc::new(InspectorState::default());
        state = state.reduce(InspectorAction::Sort("character".into()));
        assert_eq!(state.sort.as_ref().map(|s| s.descending), Some(false));
        state = state.reduce(InspectorAction::Page(2));
        state = state.reduce(InspectorAction::Sort("character".into()));
        assert_eq!(state.sort.as_ref().map(|s| s.descending), Some(true));
        assert_eq!(state.page, 0);
    }
}
