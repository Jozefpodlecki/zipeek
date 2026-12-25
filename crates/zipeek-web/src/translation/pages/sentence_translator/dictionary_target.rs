use super::{SentenceMode, generation::TargetWord, workspace::SentenceWorkspace};
use crate::dictionary::*;
use crate::practice::GrammarSelection;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::WordId;
use zipeek_ui::button::Button;
use zipeek_ui::layout::PanelStyle;

#[derive(Properties, PartialEq)]
pub struct DictionarySentenceTargetProps {
    pub entry_id: String,
    pub sense_id: Option<String>,
}

#[function_component(DictionarySentenceTarget)]
pub fn dictionary_sentence_target(props: &DictionarySentenceTargetProps) -> Html {
    let service = use_word_query_service();
    let target = use_state(|| None::<Result<TargetWord, String>>);
    let revision = use_state(|| 0_u64);
    {
        let target = target.clone();
        use_effect_with(
            (
                props.entry_id.clone(),
                props.sense_id.clone(),
                service,
                *revision,
            ),
            move |(entry_id, sense_id, service, _)| {
                let alive = Rc::new(Cell::new(true));
                let active = alive.clone();
                let entry_id = entry_id
                    .parse::<i64>()
                    .ok()
                    .and_then(|id| WordId::try_from(id).ok());
                let sense_id = sense_id
                    .as_ref()
                    .map(|id| id.parse::<u32>().ok().filter(|id| *id > 0));
                let service = service.clone();
                target.set(None);
                spawn_local(async move {
                    let result =
                        async {
                            let id = entry_id.ok_or("Invalid dictionary entry ID")?;
                            let sense_id = match sense_id {
                                Some(Some(id)) => Some(id),
                                Some(None) => return Err("Invalid dictionary sense ID".to_owned()),
                                None => None,
                            };
                            let entry = service
                                .entry_detail(id)
                                .await
                                .map_err(|error| error.to_string())?
                                .ok_or("Dictionary entry not found")?;
                            let sense =
                                if let Some(id) = sense_id {
                                    Some(entry.senses.iter().find(|sense| sense.id == id).ok_or(
                                        "The sense does not belong to this dictionary entry",
                                    )?)
                                } else {
                                    entry.senses.first()
                                };
                            let meaning = sense
                                .and_then(|sense| {
                                    sense.definition.as_deref().or_else(|| {
                                        entry
                                            .items
                                            .iter()
                                            .find(|item| {
                                                item.kind == SenseItemKind::Gloss
                                                    && item.sense_order == sense.sense_order
                                            })
                                            .map(|item| item.label.as_str())
                                    })
                                })
                                .unwrap_or_default();
                            let target = TargetWord {
                                hanzi: entry.header.simplified,
                                pinyin: entry.header.pinyin,
                                meaning: meaning.chars().take(1000).collect(),
                            };
                            if target.hanzi.chars().count() > 32
                                || target.pinyin.chars().count() > 128
                                || !target.valid()
                            {
                                return Err(
                                    "This entry cannot be used as a sentence target yet".to_owned()
                                );
                            }
                            Ok(target)
                        }
                        .await;
                    if active.get() {
                        target.set(Some(result));
                    }
                });
                move || alive.set(false)
            },
        );
    }
    let retry = Callback::from(move |_| revision.set((*revision).wrapping_add(1)));
    match &*target {
        None => {
            html! { <p role="status" class="p-4 text-muted">{"Loading dictionary context…"}</p> }
        }
        Some(Err(error)) => html! {
            <section class={PanelStyle::Surface.class()}>
                <p role="alert">{error}</p>
                <Button
                    on_click={retry}
                    class="rounded-lg border border-line px-3 py-2 focus-visible:outline-2 focus-visible:outline-accent"
                >{"Retry"}</Button>
            </section>
        },
        Some(Ok(target)) => html! {
            <SentenceWorkspace
                initial_mode={SentenceMode::Generate}
                initial_target={target.clone()}
                initial_grammar={GrammarSelection::default()}
                initial_source={String::new()}
            />
        },
    }
}
