use super::results::BrowseWordRelations;
use crate::app::Route;
use crate::dictionary::browse_failure::BrowseFailure;
use crate::dictionary::use_word_query_service;
use crate::dictionary::{DictionaryEntryDetail, SenseItemKind};
use crate::shared::ui::ErrorState;
use crate::speech::ListenButton;
use js_sys::encode_uri_component;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;
use zipeek_core::WordId;
use zipeek_pedagogy::grammar::curriculum::authored_grammar_slug;

#[derive(Properties, PartialEq)]
pub struct BrowseDetailProps {
    pub id: i32,
}

#[function_component(BrowseDetail)]
pub fn browse_detail(props: &BrowseDetailProps) -> Html {
    let service = use_word_query_service();
    let result = use_state(|| None::<Result<Option<DictionaryEntryDetail>, BrowseFailure>>);
    let revision = use_state(|| 0_u64);
    {
        let result = result.clone();
        use_effect_with(
            (props.id, *revision, service.clone()),
            move |(id, _, service)| {
                let active = Rc::new(Cell::new(true));
                let pending = active.clone();
                let id = WordId::try_from(i64::from(*id));
                result.set(None);
                let service = service.clone();
                spawn_local(async move {
                    let response = match id {
                        Ok(id) => service.entry_detail(id).await.map_err(BrowseFailure::from),
                        Err(error) => Err(BrowseFailure::InvalidRequest(error.to_string())),
                    };
                    if pending.get() {
                        result.set(Some(response));
                    }
                });
                move || active.set(false)
            },
        );
    }
    let on_retry = {
        let revision = revision.clone();
        Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)))
    };
    html! {
        <section data-component="browse-detail" class="mx-auto flex w-full max-w-6xl flex-col gap-4 p-3">
            <Link<Route> to={Route::Browse} classes="grid size-10 place-items-center rounded-lg border border-line bg-surface" ><span class="sr-only">{"Back to Browse"}</span><Icon data={IconData::LUCIDE_ARROW_LEFT} width="20px" height="20px" /></Link<Route>>
            <div class="rounded-xl border border-line bg-surface p-5">
                {match &*result {
                    Some(Ok(Some(entry))) => html! {
                        <>
                            <EntryContent entry={entry.clone()} />
                        </>
                    },
                    Some(Ok(None)) => html! { <p role="status">{"Entry not found"}</p> },
                    Some(Err(error)) => html! {
                        <ErrorState error={error.presentation()} on_retry={Some(on_retry.clone())} />
                    },
                    None => html! { <div class="min-h-40" aria-busy="true" /> },
                }}
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct EntryContentProps {
    entry: DictionaryEntryDetail,
}

#[function_component(EntryContent)]
fn entry_content(props: &EntryContentProps) -> Html {
    let entry = &props.entry;
    let head = &entry.header;
    html! {
        <article class="flex min-w-0 flex-col gap-4">
            <header class="flex items-start justify-between gap-3">
                <div class="min-w-0 space-y-1">
                    <h1 class="break-words text-2xl font-semibold" lang="zh-Hans">{&head.simplified}</h1>
                    if head.traditional != head.simplified && !head.traditional.is_empty() {
                        <p class="text-sm text-muted">{"Traditional: "}<span lang="zh-Hant">{&head.traditional}</span></p>
                    }
                    <p class="break-words text-muted">{&head.pinyin}</p>
                    <p class="text-sm capitalize text-muted">{head.kind.replace('_', " ")}{head.expression_subtype.as_deref().map(|value| format!(" · {}", value.replace('_', " "))).unwrap_or_default()}</p>
                </div>
                <ListenButton hanzi={head.simplified.clone()} pinyin={Some(AttrValue::from(head.pinyin_numeric.clone()))} compact={true} />
            </header>
            <section data-browse-sense-panel="" class="space-y-3 border-t border-line pt-4">
                <h2 class="font-semibold">{"Meanings"}</h2>
                if entry.senses.is_empty() {
                    <p class="text-sm text-muted">{"No recorded meanings"}</p>
                }
                {for entry.senses.iter().map(|sense| {
                    let items = entry.items.iter().filter(|item| item.sense_order == sense.sense_order);
                    let glosses: Vec<_> = items.clone().filter(|item| item.kind == SenseItemKind::Gloss).collect();
                    let meaning = sense.definition.as_deref().or_else(|| glosses.first().map(|item| item.label.as_str()));
                    html! {
                        <section data-dictionary-sense="" id={format!("sense-{}", sense.sense_order)} class="flex gap-3 border-b border-line pb-3 last:border-b-0">
                            <span class="text-sm tabular-nums text-muted">{sense.sense_order}</span>
                            <div class="min-w-0 flex-1 space-y-2">
                                <div class="flex flex-wrap gap-2 text-xs text-muted">
                                    {for items.clone().filter(|item| item.kind != SenseItemKind::Gloss && item.kind != SenseItemKind::Classifier).map(|item| html!{<span>{&item.label}</span>})}
                                </div>
                                if let Some(definition) = &sense.definition { <p>{definition}</p> }
                                if let Some(definition) = &sense.definition_zh { <p lang="zh-Hans">{definition}</p> }
                                if !glosses.is_empty() {
                                    <ul class="list-disc space-y-1 pl-5">
                                        {for glosses.iter().map(|item| html!{<li>{&item.label}</li>})}
                                    </ul>
                                }
                                if let Some(note) = &sense.usage_note { <p class="text-sm text-muted">{"Usage: "}{note}</p> }
                                {for items.filter(|item| item.kind == SenseItemKind::Classifier).map(|item| html!{<p class="text-sm">{"Classifier: "}<span lang="zh-Hans">{&item.label}</span></p>})}
                                {for entry.examples.iter().filter(|example| example.sense_order == sense.sense_order).map(|example| html! {
                                    <div class="border-l-2 border-line pl-3">
                                        <p lang="zh-Hans">{&example.chinese}</p>
                                        if let Some(pinyin) = &example.pinyin { <p class="text-xs text-muted">{pinyin}</p> }
                                        if let Some(english) = &example.english { <p class="text-sm">{english}</p> }
                                    </div>
                                })}
                                {for entry.grammar.iter().filter(|link| link.sense_order == sense.sense_order).map(|link| html! {
                                    <div data-dictionary-grammar="" class="text-sm">
                                        <Link<Route> to={authored_grammar_slug(link.region).map_or(Route::GrammarExpanded { region: link.region }, |slug| Route::GrammarLesson { slug: slug.to_owned() })} classes="text-accent underline">{&link.label}</Link<Route>>
                                        <span class="text-muted">{format!(" \u{00b7} {}", link.role)}</span>
                                        if let Some(note) = &link.note { <p class="text-muted">{note}</p> }
                                    </div>
                                })}
                                <BrowseWordRelations relations={entry.relations.iter().filter(|relation| relation.sense_order == Some(sense.sense_order)).cloned().collect::<Vec<_>>()} />
                                if let Some(meaning) = meaning {
                                    <a class="inline-flex items-center gap-2 text-sm text-accent" href={format!("#/sentences?mode=generate&word={}&pinyin={}&meaning={}", encode_uri_component(&head.simplified), encode_uri_component(&head.pinyin), encode_uri_component(meaning))}>
                                        <Icon data={IconData::LUCIDE_WAND_2} width="16px" />{"Generate sentences"}
                                    </a>
                                }
                            </div>
                        </section>
                    }
                })}
            </section>
            {for [("Literal meaning", &head.literal_gloss), ("Origin", &head.origin), ("Story", &head.story)].into_iter().filter_map(|(label, value)| value.as_ref().filter(|value| !value.trim().is_empty()).map(|value| html! {
                <section class="space-y-1 border-t border-line pt-3"><h2 class="font-semibold">{label}</h2><p>{value}</p></section>
            }))}
            <BrowseWordRelations relations={entry.relations.iter().filter(|relation| relation.sense_order.is_none()).cloned().collect::<Vec<_>>()} />
            if !entry.forms.is_empty() {
                <section class="space-y-2 border-t border-line pt-3">
                    <h2 class="font-semibold">{"Alternative forms"}</h2>
                    {for entry.forms.iter().map(|form| html!{<p><span lang="zh-Hans">{&form.simplified}</span>{" "}<span class="text-sm text-muted">{&form.pinyin}</span></p>})}
                </section>
            }
        </article>
    }
}
