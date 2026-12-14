use std::{cell::Cell, collections::BTreeSet, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::Word;

use crate::dictionary::{WordLookupError, WordQueryService};

struct LoadedMembers {
    source: WordQueryService,
    requested: Vec<i32>,
    revision: u64,
    words: Rc<Vec<Word>>,
    error: Option<WordLookupError>,
}

pub struct MemberRows {
    pub words: Rc<Vec<Word>>,
    pub loading: bool,
    pub error: Option<String>,
    pub retry: Callback<MouseEvent>,
}

#[hook]
pub fn use_member_rows(source: WordQueryService, ids: Vec<i32>) -> MemberRows {
    let loaded = use_state(|| None::<LoadedMembers>);
    let revision = use_state_eq(|| 0_u64);
    {
        let loaded = loaded.clone();
        use_effect_with((source.clone(), ids.clone(), *revision), move |(source, ids, revision)| {
            let active = Rc::new(Cell::new(true));
            let previous = loaded.as_ref().filter(|previous| previous.source == *source);
            let mut words: Vec<_> = previous.into_iter().flat_map(|previous| previous.words.iter())
                .filter(|word| ids.binary_search(&word.id.as_i32()).is_ok()).cloned().collect();
            let known: BTreeSet<_> = words.iter().map(|word| word.id.as_i32()).collect();
            let missing: Vec<_> = ids.iter().copied().filter(|id| !known.contains(id)).collect();
            let source = source.clone();
            let requested = ids.clone();
            let revision = *revision;
            if missing.is_empty() {
                loaded.set(Some(LoadedMembers { source, requested, revision, words: Rc::new(words), error: None }));
            } else {
                let pending = active.clone();
                spawn_local(async move {
                    let error = match source.by_ids(missing).await {
                        Ok(new_words) => {
                            words.extend(new_words);
                            words.sort_by_key(|word| word.id);
                            None
                        }
                        Err(error) => Some(error),
                    };
                    if pending.get() {
                        loaded.set(Some(LoadedMembers { source, requested, revision, words: Rc::new(words), error }));
                    }
                });
            }
            move || active.set(false)
        });
    }
    let current = loaded.as_ref().filter(|previous| previous.source == source);
    let words = current.map_or_else(|| Rc::new(Vec::new()), |previous| {
        if previous.requested == ids {
            previous.words.clone()
        } else {
            Rc::new(previous.words.iter().filter(|word| ids.binary_search(&word.id.as_i32()).is_ok()).cloned().collect())
        }
    });
    let settled = current.filter(|previous| previous.requested == ids && previous.revision == *revision);
    let loading = !ids.is_empty() && settled.is_none();
    let error = settled.and_then(|previous| previous.error.as_ref()).map(ToString::to_string);
    let retry = Callback::from(move |_| revision.set(revision.wrapping_add(1)));
    MemberRows { words, loading, error, retry }
}
