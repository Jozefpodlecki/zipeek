use crate::shared::notifications::use_notification_bus;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::BrowseController;
use crate::dictionary::BrowseAction;
use crate::dictionary::BrowseInput;
use crate::word_sets::state::WordSetsAction;
use crate::word_sets::state::WordSetsFeedback;
use crate::word_sets::state::WordSetsState;
use crate::word_sets::model as word_sets;

#[derive(Clone)]
pub(crate) enum WordSetsCommand {
    Create(String),
    CreateFromCourse {
        name: String,
        word_ids: Vec<i32>,
        source: word_sets::CourseWordSetSource,
    },
    Rename(String),
    Delete,
    Toggle(i32),
    Import(String),
}

#[derive(Clone, PartialEq)]
pub(super) struct WordSetsContext {
    pub state: UseReducerHandle<WordSetsState>,
    pub execute: Callback<WordSetsCommand>,
    pub select: Callback<Option<word_sets::WordSetId>>,
    pub reload: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub(crate) struct WordSetsProviderProps {
    pub children: Children,
}

#[function_component(WordSetsProvider)]
pub(crate) fn word_sets_provider(props: &WordSetsProviderProps) -> Html {
    let cap_notifications = use_notification_bus();
    let cap_word_sets = use_word_set_repository();
    let initial_storage = cap_word_sets.clone();
    let state = use_reducer_eq(move || WordSetsState::loading(initial_storage.active_dictionary_set()));
    let busy = use_mut_ref(|| false);
    let revision = use_mut_ref(|| 0_u64);
    let mounted = use_mut_ref(|| true);
    let browse = use_context::<BrowseController>();
    let latest_browse = use_mut_ref(|| browse.clone());
    *latest_browse.borrow_mut() = browse.clone();

    let execute = {
        let state = state.clone();
        let browse = browse.clone();
        let storage = cap_word_sets.clone();
        let busy = busy.clone();
        let revision = revision.clone();
        let mounted = mounted.clone();
        Callback::from(move |command: WordSetsCommand| {
            if *busy.borrow() { return; }
            let Ok(existing) = &state.sets else {
                state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(
                    "Word Sets unavailable; retry loading".into(),
                )));
                return;
            };
            let course_source = match &command {
                WordSetsCommand::CreateFromCourse { source, .. } => Some(source.clone()),
                _ => None,
            };
            let mut next = existing.clone();
            let mutation = match command {
                WordSetsCommand::Create(name) => word_sets::create(&mut next, &name)
                    .map(|_| ("Word Set created".to_owned(), false, None)),
                WordSetsCommand::CreateFromCourse {
                    name,
                    word_ids,
                    source,
                } => word_sets::create_from_course(&mut next, &name, &word_ids, source)
                    .map(|_| ("Course Word Set created".to_owned(), false, None)),
                WordSetsCommand::Rename(name) => state
                    .target
                    .as_ref()
                    .ok_or_else(|| "Choose a personal Word Set".to_owned())
                    .and_then(|id| word_sets::rename(&mut next, id, &name))
                    .map(|_| ("Word Set renamed".to_owned(), false, None)),
                WordSetsCommand::Delete => state
                    .target
                    .as_ref()
                    .ok_or_else(|| "Choose a personal Word Set".to_owned())
                    .and_then(|id| word_sets::delete(&mut next, id))
                    .map(|_| ("Word Set deleted".to_owned(), true, None)),
                WordSetsCommand::Toggle(word_id) => state
                    .target
                    .as_ref()
                    .ok_or_else(|| "Choose a personal Word Set".to_owned())
                    .and_then(|set_id| {
                        word_sets::toggle_word(&mut next, set_id, word_id)?;
                        Ok(("Word Set updated".to_owned(), false, Some(set_id.clone())))
                    }),
                WordSetsCommand::Import(raw) => {
                    word_sets::merge_import(&mut next, &raw).map(|added| {
                        (
                            format!(
                                "Word Sets imported: {added} new set(s); matching names merged"
                            ),
                            false,
                            state.target.clone(),
                        )
                    })
                }
            };
            let expected = existing.clone();
            let (message, invalidate, changed_id) = match mutation {
                Ok(result) => result,
                Err(error) => {
                    if let Some(source) = course_source {
                        state.dispatch(WordSetsAction::CourseFeedback(source, WordSetsFeedback::Error(error)));
                    } else {
                        state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)));
                    }
                    return;
                }
            };
            *busy.borrow_mut() = true;
            { let mut revision = revision.borrow_mut(); *revision = revision.wrapping_add(1); }
            let state = state.clone();
            let storage = storage.clone();
            let browse = browse.clone();
            let busy = busy.clone();
            let mounted = mounted.clone();
            spawn_local(async move {
            let result = storage.write(expected, next.clone()).await;
            if !*mounted.borrow() { *busy.borrow_mut() = false; return; }
            match result.map(|()| (message, invalidate, changed_id)) {
                Ok((message, invalidate, changed_id)) => {
                    if invalidate {
                        let _ = storage.set_active_dictionary_set(None);
                        if let Some(browse) = &browse {
                            browse
                                .dispatch(BrowseAction::Input(BrowseInput::WordSet(String::new())));
                        }
                        state.dispatch(WordSetsAction::Removed(next, message));
                    } else {
                        if let Some(id) = changed_id {
                            if let Some(browse) = &browse
                                && browse.word_set == format!("saved:{id}")
                                && browse.request.saved_word_ids.is_some()
                                && let Some(set) = word_sets::find(&next, &id)
                            {
                                browse.dispatch(BrowseAction::SetChanged(set.word_ids.clone()));
                            }
                        }
                        state.dispatch(WordSetsAction::Committed(next, message.clone()));
                        if let Some(source) = course_source {
                            state.dispatch(WordSetsAction::CourseFeedback(
                                source,
                                WordSetsFeedback::Success(message),
                            ));
                        }
                    }
                }
                Err(error) => {
                    let refreshed = storage.read().await;
                    if !*mounted.borrow() { *busy.borrow_mut() = false; return; }
                    state.dispatch(WordSetsAction::Loaded(refreshed));
                    if let Some(source) = course_source {
                        state.dispatch(WordSetsAction::CourseFeedback(
                            source,
                            WordSetsFeedback::Error(error),
                        ));
                    } else {
                        state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)));
                    }
                }
            }
            *busy.borrow_mut() = false;
            });
        })
    };

    let select = {
        let state = state.clone();
        let storage = cap_word_sets.clone();
        Callback::from(move |id: Option<word_sets::WordSetId>| {
            if let Some(selected) = id.as_ref() {
                if !state
                    .sets
                    .as_ref()
                    .is_ok_and(|sets| word_sets::find(sets, selected).is_some())
                {
                    return;
                }
            }
            match storage.set_active_dictionary_set(id.as_ref()) {
                Ok(()) => state.dispatch(WordSetsAction::Select(id)),
                Err(error) => {
                    state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)))
                }
            }
        })
    };

    let reload = {
        let state = state.clone();
        let storage = cap_word_sets.clone();
        let busy = busy.clone();
        let revision = revision.clone();
        let mounted = mounted.clone();
        let browse = latest_browse.clone();
        Callback::from(move |()| {
            if *busy.borrow() { return; }
            let request = { let mut revision = revision.borrow_mut(); *revision = revision.wrapping_add(1); *revision };
            let revision = revision.clone();
            let state = state.clone();
            let storage = storage.clone();
            let mounted = mounted.clone();
            let browse = browse.clone();
            spawn_local(async move {
                let result = storage.read().await;
                if !*mounted.borrow() || *revision.borrow() != request { return; }
                let current_browse = browse.borrow().clone();
                if let (Some(browse), Ok(sets)) = (&current_browse, &result) {
                    if let Some(id) = browse.word_set.strip_prefix("saved:").and_then(|value| value.parse::<word_sets::WordSetId>().ok()) {
                        match word_sets::find(sets, &id) {
                            Some(set) => browse.dispatch(BrowseAction::SetChanged(set.word_ids.clone())),
                            None => browse.dispatch(BrowseAction::Input(BrowseInput::WordSet(String::new()))),
                        }
                    }
                }
                state.dispatch(WordSetsAction::Loaded(result));
            });
        })
    };
    {
        let reload = reload.clone();
        let notifications = cap_notifications.word_sets.clone();
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            reload.emit(());
            let subscription = notifications.subscribe(move || reload.emit(()));
            move || { *mounted.borrow_mut() = false; drop(subscription); }
        });
    }

    let context = WordSetsContext {
        state,
        execute,
        select,
        reload,
    };
    html! {
        <ContextProvider<WordSetsContext> context={context}>
            {props.children.clone()}
        </ContextProvider<WordSetsContext>>
    }
}
