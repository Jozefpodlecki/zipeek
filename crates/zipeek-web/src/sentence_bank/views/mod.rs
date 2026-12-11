mod editor;
mod saved;
mod sidebar;

use yew::prelude::*;
use super::{bindings::Command, state::BankState};

pub(super) use editor::SentenceEditor;
pub(super) use saved::SavedSentences;
pub(super) use sidebar::SentenceSetList;

#[derive(Properties, PartialEq)]
pub struct BankViewProps {
    pub state: UseReducerHandle<BankState>,
    pub command: Callback<Command>,
}
