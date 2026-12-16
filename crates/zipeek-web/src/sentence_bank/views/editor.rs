use super::super::{
    bindings::{Command, click},
    controller::Review,
    details::SentenceDetails,
    state::Action,
};
use super::BankViewProps;
use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;
use zipeek_ai_protocol::sentence_assessment::SentenceAssessment;
use zipeek_ui::{
    attributes::DataAttributes,
    button::{Button, ButtonVariant},
    input::{FieldStyle, TextArea, TextField},
    typography::Typography,
};

#[function_component(SentenceEditor)]
pub fn sentence_editor(props: &BankViewProps) -> Html {
    let state = &props.state;
    let command = &props.command;
    let Some(set) = state
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.selected_set())
    else {
        return Html::default();
    };
    let busy = state.busy();
    let on_hanzi = {
        let state = props.state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlTextAreaElement = event.target_unchecked_into();
            state.dispatch(Action::Hanzi(input.value()));
        })
    };
    let on_context = {
        let state = props.state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(Action::Context(input.value()));
        })
    };
    let on_revision = {
        let state = props.state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(Action::UseRevision))
    };
    let analyse = click(command, Command::Assess);
    let save = click(command, Command::Save);
    let save_label = if matches!(&state.review, Some(Review::Existing { .. })) {
        "Add existing sentence"
    } else {
        "Save sentence"
    };
    html! {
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
                <Button
                    disabled={busy || state.draft().is_none() || state.load_error}
                    on_click={analyse}
                    variant={ButtonVariant::CompactOutline}
                    data={DataAttributes::default().with("data-sentence-bank-assess", "")}
                >
                    {"Analyse"}
                </Button>
                <Button
                    disabled={!state.can_save()}
                    on_click={save}
                    variant={ButtonVariant::CompactPrimary}
                    data={DataAttributes::default().with("data-sentence-bank-save", "")}
                >
                    {html! { {save_label} }}
                </Button>
            </div>
            {match &state.review {
                Some(Review::Assessed(SentenceAssessment::Accepted(content))) => html! {
                    <SentenceDetails
                        hanzi={content.draft().hanzi().to_owned()}
                        pinyin={content.pinyin().to_owned()}
                        explanation={content.explanation().to_owned()}
                        analysis={content.analysis().clone()}
                    />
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
                        <SentenceDetails
                            hanzi={sentence.hanzi.clone()}
                            pinyin={sentence.pinyin.clone()}
                            explanation={sentence.explanation.clone()}
                            analysis={sentence.analysis.clone()}
                        />
                    </div>
                },
                None => Html::default(),
            }}
        </section>
    }
}
