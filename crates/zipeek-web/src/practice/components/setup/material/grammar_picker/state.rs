use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Default, PartialEq)]
pub struct PickerState {
    pub query: String,
    pub open: bool,
    highlighted: Option<u16>,
}

pub enum PickerAction {
    Search(String),
    Toggle,
    Close,
    Highlight(u16),
    Navigate {
        ids: Rc<Vec<u16>>,
        navigation: Navigation,
        page_size: usize,
    },
}

#[derive(Clone, Copy)]
pub enum Navigation {
    Next,
    Previous,
    NextPage,
    PreviousPage,
}

impl PickerState {
    pub fn position(&self, ids: &[u16]) -> usize {
        self.highlighted
            .and_then(|id| ids.iter().position(|candidate| *candidate == id))
            .unwrap_or(0)
    }
}

impl Reducible for PickerState {
    type Action = PickerAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut state = (*self).clone();
        match action {
            PickerAction::Search(query) => {
                state.query = query;
                state.open = true;
                state.highlighted = None;
            }
            PickerAction::Toggle => state.open = !state.open,
            PickerAction::Close => state.open = false,
            PickerAction::Highlight(id) => state.highlighted = Some(id),
            PickerAction::Navigate {
                ids,
                navigation,
                page_size,
            } => {
                let position = state.position(&ids);
                let page_start = position / page_size * page_size;
                let last = ids.len().saturating_sub(1);
                let target = if !state.open {
                    position
                } else {
                    match navigation {
                        Navigation::Next => position.saturating_add(1).min(last),
                        Navigation::Previous => position.saturating_sub(1),
                        Navigation::NextPage => {
                            if page_start + page_size <= last {
                                page_start + page_size
                            } else {
                                position
                            }
                        }
                        Navigation::PreviousPage => page_start.saturating_sub(page_size),
                    }
                };
                state.open = true;
                state.highlighted = ids.get(target).copied();
            }
        }
        Rc::new(state)
    }
}
