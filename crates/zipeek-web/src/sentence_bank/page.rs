use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;
use zipeek_ai_protocol::sentence_assessment::SentenceAssessment;
use zipeek_core::material::SentenceOrigin;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{Button, ButtonVariant};
use zipeek_ui::input::{FieldStyle, TextArea, TextField};
use zipeek_ui::typography::Typography;

use super::bindings::{Command, click, use_bank_commands};
use super::controller::{PAGE_SIZE, Review};
use super::details::SentenceDetails;
use super::state::{Action, BankState, Operation};

#[function_component(SentenceSetsPage)]
pub fn sentence_sets_page() -> Html {
    html! { <SentenceBankWorkspace origin={SentenceOrigin::Manual} /> }
}

#[derive(Properties, PartialEq)]
pub struct WorkspaceProps {
    pub origin: SentenceOrigin,
    #[prop_or_default]
    pub initial_hanzi: String,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub on_saved: Callback<String>,
}

#[function_component(SentenceBankWorkspace)]
pub fn sentence_bank_workspace(props: &WorkspaceProps) -> Html {
    let initial_hanzi = props.initial_hanzi.clone();
    let state = use_reducer_eq(move || BankState {
        hanzi: initial_hanzi,
        ..BankState::default()
    });
    let command = use_bank_commands(state.clone(), props.origin, props.on_saved.clone());
    let on_name = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(Action::SetName(input.value()));
        })
    };
    let on_hanzi = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlTextAreaElement = event.target_unchecked_into();
            state.dispatch(Action::Hanzi(input.value()));
        })
    };
    let on_context = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(Action::Context(input.value()));
        })
    };
    let on_revision = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(Action::UseRevision))
    };
    let snapshot = state.snapshot.as_ref();
    let selected = snapshot.and_then(|snapshot| snapshot.selected_set());
    let refresh = click(
        &command,
        Command::Load(
            snapshot.and_then(|snapshot| snapshot.selected.clone()),
            snapshot.map_or(0, |snapshot| snapshot.offset),
        ),
    );
    let busy = state.busy();
    html! {
        <section data-component="sentence-sets" class="space-y-4">
            <div class="flex flex-wrap items-center justify-between gap-2">
                if !props.compact {
                    <h2 class={Typography::SectionTitle.class()}>{"Sentence Sets"}</h2>
                }
                <Button disabled={busy} on_click={refresh} variant={ButtonVariant::CompactOutline}>{"Refresh"}</Button>
            </div>
            <div class={classes!("grid", "gap-4", if !props.compact {"lg:grid-cols-[minmax(12rem,1fr)_minmax(0,2fr)]"} else {"grid-cols-1"})}>
                <aside class="min-w-0 space-y-3 rounded-xl border border-line bg-surface p-3">
                    <label for="sentence-set-name" class="text-sm font-semibold">{"New set"}</label>
                    <div class="flex gap-2">
                        <TextField
                            id="sentence-set-name"
                            value={state.set_name.clone()}
                            on_input={on_name}
                            maxlength="64"
                            disabled={busy}
                            class="min-w-0 flex-1 rounded-lg border border-line bg-raised p-2"
                        />
                        <Button disabled={busy || state.set_name.trim().is_empty()} on_click={click(&command, Command::Create)} variant={ButtonVariant::CompactPrimary} data={DataAttributes::default().with("data-sentence-bank-create", "")}>{"Add"}</Button>
                    </div>
                    if let Some(snapshot) = snapshot {
                        if snapshot.sets.is_empty() {
                            <p class={Typography::BodyMuted.class()}>{"Create a set to save sentences."}</p>
                        }
                        {for snapshot.sets.iter().map(|set| {
                            let active = snapshot.selected.as_ref() == Some(&set.id);
                            let class = classes!("flex", "w-full", "items-center", "justify-between", "gap-2", "rounded-lg", "border", "p-2", "text-left", if active {"border-brand-action"} else {"border-line"});
                            html! {
                                <Button key={set.id.clone()} class={class} pressed={active.to_string()} disabled={busy} on_click={click(&command, Command::Load(Some(set.id.clone()), 0))} data={DataAttributes::default().with("data-sentence-bank-set", set.id.clone()).with("data-sentence-bank-set-name", set.name.clone())}>
                                    <span class="min-w-0 break-words">{&set.name}</span>
                                    <span class={Typography::Caption.class()}>{set.members.len()}</span>
                                </Button>
                            }
                        })}
                    }
                </aside>
                <div class="min-w-0 space-y-4">
                    if let Some(set) = selected {
                        <section class="space-y-3 rounded-xl border border-line bg-surface p-3">
                            <h3 class={Typography::Heading.class()}>{&set.name}</h3>
                            <label for="sentence-bank-hanzi" class="text-sm">{"Chinese sentence"}</label>
                            <TextArea
                                id="sentence-bank-hanzi"
                                rows="2"
                                maxlength="500"
                                disabled={busy}
                                value={state.hanzi.clone()}
                                on_input={on_hanzi}
                                style={FieldStyle::RaisedCompact}
                            />
                            <label for="sentence-bank-context" class="text-sm">{"Intended meaning (optional)"}</label>
                            <TextField
                                id="sentence-bank-context"
                                maxlength="1000"
                                disabled={busy}
                                value={state.context.clone()}
                                on_input={on_context}
                                style={FieldStyle::RaisedCompact}
                            />
                            <div class="flex flex-wrap justify-end gap-2">
                                <Button disabled={busy || state.draft().is_none() || state.load_error} on_click={click(&command, Command::Assess)} variant={ButtonVariant::CompactOutline} data={DataAttributes::default().with("data-sentence-bank-assess", "")}>{"Analyse"}</Button>
                                <Button disabled={!state.can_save()} on_click={click(&command, Command::Save)} variant={ButtonVariant::CompactPrimary} data={DataAttributes::default().with("data-sentence-bank-save", "")}><>{if matches!(&state.review, Some(Review::Existing { .. })) {"Add existing sentence"} else {"Save sentence"}}</></Button>
                            </div>
                            {match &state.review {
                                Some(Review::Assessed(SentenceAssessment::Accepted(content))) => html! {
                                    <SentenceDetails hanzi={content.draft().hanzi().to_owned()} pinyin={content.pinyin().to_owned()} explanation={content.explanation().to_owned()} analysis={content.analysis().clone()} />
                                },
                                Some(Review::Assessed(SentenceAssessment::NeedsCorrection { explanation, suggested_revision })) => html! {
                                    <div class="space-y-2 border-t border-line pt-3">
                                        <p class={Typography::Heading.class()}>{"Revision recommended"}</p>
                                        <p class="text-sm">{explanation}</p>
                                        <p lang="zh-Hans" class="text-lg">{suggested_revision.hanzi()}</p>
                                        <Button disabled={busy} on_click={on_revision} variant={ButtonVariant::SmallOutline} data={DataAttributes::default().with("data-sentence-bank-revision", "")}>{"Use revision"}</Button>
                                    </div>
                                },
                                Some(Review::Assessed(SentenceAssessment::NeedsContext { explanation })) | Some(Review::Assessed(SentenceAssessment::Invalid { explanation })) => html! {
                                    <p class="text-sm" role="status">{explanation}</p>
                                },
                                Some(Review::Existing { sentence, .. }) => html! {
                                    <div class="space-y-3" data-sentence-bank-existing="">
                                        <p class={Typography::BodyMuted.class()}>{if set.members.contains(&sentence.id) {"This sentence is already in the selected set."} else {"This sentence already exists in your bank. Add the existing assessed entry without another AI request."}}</p>
                                        if let Some(context) = &sentence.intended_meaning {
                                            <p class={Typography::BodyMuted.class()}>{format!("Saved intended meaning: {context}")}</p>
                                        }
                                        <SentenceDetails hanzi={sentence.hanzi.clone()} pinyin={sentence.pinyin.clone()} explanation={sentence.explanation.clone()} analysis={sentence.analysis.clone()} />
                                    </div>
                                },
                                None => Html::default(),
                            }}
                        </section>
                        if !props.compact {
                        if let Some(snapshot) = snapshot {
                            <section class="grid gap-3 xl:grid-cols-2" data-sentence-bank-collection="">
                                <div class="min-w-0 space-y-2">
                                    {for snapshot.sentences.iter().map(|sentence| {
                                        let state = state.clone();
                                        let id = sentence.id.clone();
                                        let active = state.inspected.as_ref() == Some(&id);
                                        let on_click = Callback::from(move |_: MouseEvent| state.dispatch(Action::Inspect(id.clone())));
                                        let class = classes!("block", "w-full", "rounded-lg", "border", "bg-surface", "p-3", "text-left", if active {"border-brand-action"} else {"border-line"});
                                        html! {
                                            <Button key={sentence.id.clone()} pressed={active.to_string()} disabled={busy} on_click={on_click} class={class} data={DataAttributes::default().with("data-sentence-bank-entry", sentence.id.clone())}>
                                                <p lang="zh-Hans" class="break-words font-semibold">{&sentence.hanzi}</p>
                                                <p class={Typography::BodyMuted.class()}>{&sentence.analysis.translation}</p>
                                            </Button>
                                        }
                                    })}
                                    if set.members.is_empty() {
                                        <p class={Typography::BodyMuted.class()}>{"No saved sentences yet."}</p>
                                    }
                                    if set.members.len() > PAGE_SIZE as usize {
                                        <div class="flex items-center justify-between gap-2 text-sm">
                                            <Button disabled={busy || snapshot.offset == 0} on_click={click(&command, Command::Load(Some(set.id.clone()), snapshot.offset.saturating_sub(PAGE_SIZE)))} class="rounded-lg border border-line p-2 disabled:opacity-50">{"Previous"}</Button>
                                            <span class="text-muted">{format!("{} / {}", snapshot.offset / PAGE_SIZE + 1, set.members.len().div_ceil(PAGE_SIZE as usize))}</span>
                                            <Button disabled={busy || (snapshot.offset + PAGE_SIZE) as usize >= set.members.len()} on_click={click(&command, Command::Load(Some(set.id.clone()), snapshot.offset + PAGE_SIZE))} class="rounded-lg border border-line p-2 disabled:opacity-50">{"Next"}</Button>
                                        </div>
                                    }
                                </div>
                                <aside class="min-w-0 rounded-xl border border-line bg-surface p-3">
                                    if let Some(sentence) = state.inspected_sentence() {
                                        <SentenceDetails hanzi={sentence.hanzi.clone()} pinyin={sentence.pinyin.clone()} explanation={sentence.explanation.clone()} analysis={sentence.analysis.clone()} />
                                    } else {
                                        <p class={Typography::BodyMuted.class()}>{"Select a saved sentence."}</p>
                                    }
                                </aside>
                            </section>
                        }
                        }
                    }
                    if let Some(operation) = state.operation {
                        <p role="status" class={Typography::BodyMuted.class()}>{match operation {
                            Operation::Loading => "Loading sentences…",
                            Operation::Creating => "Creating set…",
                            Operation::Assessing => "Analysing sentence…",
                            Operation::Saving => "Saving sentence…",
                        }}</p>
                    } else if state.load_error {
                        <p class={Typography::BodyMuted.class()}>{"Unable to load Sentence Sets. Refresh to try again."}</p>
                    }
                </div>
            </div>
        </section>
    }
}
