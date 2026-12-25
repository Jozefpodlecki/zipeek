use super::results::BrowseWordRelations;
use crate::app::Route;
use crate::dictionary::browse_failure::BrowseFailure;
use crate::dictionary::use_word_query_service;
use crate::dictionary::*;
use zipeek_hanzi_writing_web::HanziStrokePreview;
use crate::shared::ui::ErrorState;
use zipeek_plugin_web::speech::ListenButton;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_core::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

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
        <section
            data-component="browse-detail"
            class="mx-auto flex w-full max-w-6xl flex-col gap-4 p-3"
        >
            <div class="space-y-5 rounded-xl border border-line bg-surface p-4 sm:p-6">
                <Link<Route> to={Route::Browse} classes="grid size-10 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" ><span class="sr-only">{"Back to Browse"}</span><Icon data={IconData::LUCIDE_ARROW_LEFT} width="20px" height="20px" /></Link<Route>>
                {match &*result {
                    Some(Ok(Some(entry))) => html! {
                        <>
                            <EntryContent
                                entry={entry.clone()}
                                id={props.id}
                            />
                        </>
                    },
                    Some(Ok(None)) => html! {
                        <p role="status">
                            {"Entry not found"}
                        </p>
                    },
                    Some(Err(error)) => html! {
                        <ErrorState
                            error={error.presentation()}
                            on_retry={Some(on_retry.clone())}
                        />
                    },
                    None => html! {
                        <div
                            class="min-h-40"
                            aria-busy="true"
                        />
                    },
                }}
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct EntryContentProps {
    entry: DictionaryEntryDetail,
    id: i32,
}

#[function_component(EntryContent)]
fn entry_content(props: &EntryContentProps) -> Html {
    let entry = &props.entry;
    let head = &entry.header;
    let traditional = use_state_eq(|| false);
    let has_traditional = !head.traditional.is_empty() && head.traditional != head.simplified;
    let (written, language, alternate, alternate_language) = if *traditional && has_traditional {
        (&head.traditional, "zh-Hant", &head.simplified, "zh-Hans")
    } else {
        (&head.simplified, "zh-Hans", &head.traditional, "zh-Hant")
    };
    let toggle_script = {
        let traditional = traditional.clone();
        Callback::from(move |_| traditional.set(!*traditional))
    };
    let headword_class = classes!(
        "break-words",
        "font-semibold",
        "leading-tight",
        match written.chars().count() {
            0..=4 => "text-6xl sm:text-7xl",
            5..=8 => "text-5xl sm:text-6xl",
            _ => "text-4xl sm:text-5xl",
        }
    );
    let sentences_href = format!("#/sentences?mode=generate&entry_id={}", props.id);
    html! {
        <article class="flex min-w-0 flex-col gap-4">
            <header class="flex items-start justify-between gap-3">
                <div class="min-w-0 space-y-3">
                    <h1
                        class={headword_class}
                        lang={language}
                    >{written}</h1>
                    if has_traditional {
                        <div class="flex flex-wrap items-center gap-3 text-muted">
                            <span
                                lang={alternate_language}
                                class="text-2xl"
                            >{alternate}</span>
                            <IconButton
                                on_click={toggle_script}
                                pressed={traditional.to_string()}
                                label="Show traditional Chinese"
                                title="Switch simplified / traditional"
                                class="grid size-10 place-items-center rounded-lg hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                                data={DataAttributes::default().with("data-browse-script", "")}
                                icon={IconData::LUCIDE_LANGUAGES}
                                width="20"
                                height="20"
                            />
                        </div>
                    }
                    <p class="break-words text-xl text-muted">{&head.pinyin}</p>
                    <p class="text-sm capitalize text-muted">{head.kind.replace('_', " ")}{head.expression_subtype.as_deref().map(|value| format!(" · {}", value.replace('_', " "))).unwrap_or_default()}</p>
                </div>
                <ListenButton
                    hanzi={written.clone()}
                    pinyin={Some(AttrValue::from(head.pinyin_numeric.clone()))}
                    compact={true}
                />
            </header>
            <HanziStrokePreview
                key={written.clone()}
                text={written.clone()}
                namespace={format!("browse-{}", props.id)}
                language={language}
            />
            <section
                data-browse-sense-panel=""
                class="space-y-3 border-t border-line pt-4"
            >
                <h2 class={Typography::Heading.class()}>{"Meanings"}</h2>
                if entry.senses.is_empty() {
                    <p class={Typography::BodyMuted.class()}>{"No recorded meanings"}</p>
                }
                {for entry.senses.iter().map(|sense| {
                    let items = entry.items.iter().filter(|item| item.sense_order == sense.sense_order);
                    let glosses: Vec<_> = items.clone().filter(|item| item.kind == SenseItemKind::Gloss).collect();
                    html! {
                        <section
                            data-dictionary-sense=""
                            id={format!("sense-{}", sense.sense_order)}
                            class="flex gap-3 border-b border-line pb-3 last:border-b-0"
                        >
                            <span class="text-sm tabular-nums text-muted">{sense.sense_order}</span>
                            <div class="min-w-0 flex-1 space-y-2">
                                <div class="flex flex-wrap gap-2 text-xs text-muted">
                                    {for items.clone().filter(|item| item.kind != SenseItemKind::Gloss && item.kind != SenseItemKind::Classifier).map(|item| html!{
                                        <span>
                                            {&item.label}
                                        </span>
                                    })}
                                </div>
                                if let Some(definition) = &sense.definition { <p>{definition}</p> }
                                if let Some(definition) = &sense.definition_zh { <p lang="zh-Hans">{definition}</p> }
                                if !glosses.is_empty() {
                                    <ul class="list-disc space-y-1 pl-5">
                                        {for glosses.iter().map(|item| html!{
                                            <li>
                                                {&item.label}
                                            </li>
                                        })}
                                    </ul>
                                }
                                if let Some(note) = &sense.usage_note { <p class={Typography::BodyMuted.class()}>{"Usage: "}{note}</p> }
                                {for items.filter(|item| item.kind == SenseItemKind::Classifier).map(|item| html!{
                                    <p class="text-sm">
                                        {"Classifier: "}
                                        <span lang="zh-Hans">
                                            {&item.label}
                                        </span>
                                    </p>
                                })}
                                {for entry.grammar.iter().filter(|link| link.sense_order == sense.sense_order).map(|link| html! {
                                    <div
                                        data-dictionary-grammar=""
                                        class="text-sm"
                                    >
                                        <Link<Route> to={Route::Courses} classes="text-accent underline">{&link.label}</Link<Route>>
                                        <span class="text-muted">{format!(" \u{00b7} {}", link.role)}</span>
                                        if let Some(note) = &link.note { <p class="text-muted">{note}</p> }
                                    </div>
                                })}
                                <BrowseWordRelations relations={entry.relations.iter().filter(|relation| relation.sense_order == Some(sense.sense_order)).cloned().collect::<Vec<_>>()} />
                            </div>
                        </section>
                    }
                })}
            </section>
            <section
                data-browse-examples=""
                class="space-y-3 border-t border-line pt-4"
            >
                <h2 class={Typography::Heading.class()}>{"Example sentences"}</h2>
                if entry.examples.is_empty() {
                    <p class={Typography::BodyMuted.class()}>{"No stored examples yet."}</p>
                }
                {for entry.examples.iter().take(3).map(|example| {
                    let (text, lang) = if *traditional {
                        example.traditional.as_ref().map_or((&example.chinese, "zh-Hans"), |text| (text, "zh-Hant"))
                    } else {
                        (&example.chinese, "zh-Hans")
                    };
                    html! {
                    <div
                        key={example.sentence_id}
                        data-browse-example={example.sentence_id.to_string()}
                        class="flex items-start justify-between gap-3 border-l-2 border-line pl-3"
                    >
                        <div class="min-w-0 space-y-1">
                            <p
                                lang={lang}
                                class="text-xl"
                            >{text}</p>
                            if let Some(pinyin) = &example.pinyin { <p lang="zh-Latn-pinyin" class={Typography::BodyMuted.class()}>{display_pinyin(pinyin)}</p> }
                            if let Some(english) = &example.english { <p>{english}</p> }
                            if let Some(context) = &example.sense_context { <p class={Typography::Caption.class()}>{format!("Meaning {context}")}</p> }
                        </div>
                        <ListenButton
                            hanzi={text.clone()}
                            pinyin={example.pinyin.clone().map(AttrValue::from)}
                            compact={true}
                        />
                    </div>
                }})}
                <a
                    data-more-sentences=""
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg px-3 text-sm text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                    href={sentences_href}
                >
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="18"
                        height="18"
                    />{"More sentences"}<Icon data={IconData::LUCIDE_ARROW_RIGHT} width="16" height="16" />
                </a>
            </section>
            {for [("Literal meaning", &head.literal_gloss), ("Origin", &head.origin), ("Story", &head.story)].into_iter().filter_map(|(label, value)| value.as_ref().filter(|value| !value.trim().is_empty()).map(|value| html! {
                <section class="space-y-1 border-t border-line pt-3"><h2 class={Typography::Heading.class()}>{label}</h2><p>{value}</p></section>
            }))}
            <BrowseWordRelations relations={entry.relations.iter().filter(|relation| relation.sense_order.is_none()).cloned().collect::<Vec<_>>()} />
            if !entry.forms.is_empty() {
                <section class="space-y-2 border-t border-line pt-3">
                    <h2 class={Typography::Heading.class()}>{"Alternative forms"}</h2>
                    {for entry.forms.iter().map(|form| html!{
                        <p>
                            <span lang={language}>
                                {if *traditional && !form.traditional.is_empty() { &form.traditional } else { &form.simplified }}
                            </span>
                            {" "}
                            <span
                                lang="zh-Latn-pinyin"
                                class={Typography::BodyMuted.class()}
                            >
                                {display_pinyin(&form.pinyin)}
                            </span>
                        </p>
                    })}
                </section>
            }
        </article>
    }
}
