use super::super::{bindings::*, controller::PAGE_SIZE, details::SentenceDetails, state::*};
use super::BankViewProps;
use yew::prelude::*;
use zipeek_ui::{attributes::DataAttributes, button::*, typography::Typography};

#[function_component(SavedSentences)]
pub fn saved_sentences(props: &BankViewProps) -> Html {
    let state = &props.state;
    let command = &props.command;
    let Some(snapshot) = state.snapshot.as_ref() else {
        return Html::default();
    };
    let Some(set) = snapshot.selected_set() else {
        return Html::default();
    };
    let busy = state.busy();
    html! {
        <section
            class="grid gap-3 xl:grid-cols-2"
            data-sentence-bank-collection=""
        >
            <div class="min-w-0 space-y-2">
                {for snapshot.sentences.iter().map(|sentence| {
                    let state = props.state.clone();
                    let id = sentence.id.clone();
                    let active = state.inspected.as_ref() == Some(&id);
                    let on_click = Callback::from(move |_: MouseEvent| state.dispatch(Action::Inspect(id.clone())));
                    let class = classes!("block", "w-full", "rounded-lg", "border", "bg-surface", "p-3", "text-left", if active {"border-brand-action"} else {"border-line"});
                    html! {
                        <Button
                            key={sentence.id.clone()}
                            pressed={active.to_string()}
                            disabled={busy}
                            on_click={on_click}
                            class={class}
                            data={DataAttributes::default().with("data-sentence-bank-entry", sentence.id.clone())}
                        >
                            <p
                                lang={sentence.draft.primary_form().language_code().to_string()}
                                class="break-words font-semibold"
                            >
                                {sentence.draft.text()}
                            </p>
                            if let Some(assessment) = &sentence.assessment {
                                {for assessment.analysis.translations.iter().take(1).map(|item| html! { <p lang={item.language_code.to_string()} class={Typography::BodyMuted.class()}>{format!("{} / {}: {}", item.language_code, item.kind.code(), item.text)}</p> })}
                            }
                        </Button>
                    }
                })}
                if set.members.is_empty() {
                    <p class={Typography::BodyMuted.class()}>
                        {"No saved sentences yet."}
                    </p>
                }
                if set.members.len() > PAGE_SIZE as usize {
                    <div class="flex items-center justify-between gap-2 text-sm">
                        <Button
                            disabled={busy || snapshot.offset == 0}
                            on_click={click(command, Command::Load(Some(set.id.clone()), snapshot.offset.saturating_sub(PAGE_SIZE)))}
                            class="rounded-lg border border-line p-2 disabled:opacity-50"
                        >
                            {"Previous"}
                        </Button>
                        <span class="text-muted">
                            {format!("{} / {}", snapshot.offset / PAGE_SIZE + 1, set.members.len().div_ceil(PAGE_SIZE as usize))}
                        </span>
                        <Button
                            disabled={busy || (snapshot.offset + PAGE_SIZE) as usize >= set.members.len()}
                            on_click={click(command, Command::Load(Some(set.id.clone()), snapshot.offset + PAGE_SIZE))}
                            class="rounded-lg border border-line p-2 disabled:opacity-50"
                        >
                            {"Next"}
                        </Button>
                    </div>
                }
            </div>
            <aside class="min-w-0 rounded-xl border border-line bg-surface p-3">
                if let Some(sentence) = state.inspected_sentence() {
                    <EditSentenceButton
                        state={props.state.clone()}
                        id={sentence.id.clone()}
                    />
                    <SentenceDetails
                        draft={sentence.draft.clone()}
                        assessment={sentence.assessment.clone()}
                        profile={snapshot.writing_profile.clone()}
                    />
                } else {
                    <p class={Typography::BodyMuted.class()}>
                        {"Select a saved sentence."}
                    </p>
                }
            </aside>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct EditSentenceButtonProps {
    state: UseReducerHandle<BankState>,
    id: String,
}

#[function_component(EditSentenceButton)]
fn edit_sentence_button(props: &EditSentenceButtonProps) -> Html {
    let registered = props.state.snapshot.as_ref().is_some_and(|snapshot| {
        snapshot
            .sentences
            .iter()
            .find(|sentence| sentence.id == props.id)
            .is_some_and(|sentence| {
                snapshot
                    .writing_profile
                    .validate_draft(&sentence.draft)
                    .is_ok()
            })
    });
    let on_edit = {
        let state = props.state.clone();
        let id = props.id.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(Action::Edit(id.clone())))
    };
    html! {
        <Button
            disabled={props.state.busy() || props.state.load_error || !registered}
            on_click={on_edit}
            variant={ButtonVariant::CompactOutline}
            data={DataAttributes::default().with("data-sentence-bank-edit", props.id.clone())}
        >
            {"Edit sentence"}
        </Button>
    }
}
