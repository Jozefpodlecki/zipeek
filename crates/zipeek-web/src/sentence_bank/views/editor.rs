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
    input::{FieldStyle, SelectField, SelectOption, TextArea, TextField},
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
    let on_text = {
        let state = props.state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlTextAreaElement = event.target_unchecked_into();
            state.dispatch(Action::Text(input.value()));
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
    let Some(snapshot) = state.snapshot.as_ref() else {
        return Html::default();
    };
    let profile = &snapshot.writing_profile;
    let orthographies = profile
        .orthographies
        .iter()
        .map(|item| SelectOption::new(&item.code, &item.label))
        .collect::<Vec<_>>();
    let on_orthography = {
        let state = props.state.clone();
        Callback::from(move |value: AttrValue| {
            if let Ok(code) = value.parse() {
                state.dispatch(Action::Orthography(code));
            }
        })
    };
    let on_alternate_orthography = {
        let state = props.state.clone();
        Callback::from(move |value: AttrValue| {
            if let Ok(code) = value.parse() {
                state.dispatch(Action::AlternateOrthography(code));
            }
        })
    };
    let on_alternate_text = {
        let state = props.state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlTextAreaElement = event.target_unchecked_into();
            state.dispatch(Action::AlternateText(input.value()));
        })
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
            <p class={Typography::BodyMuted.class()}>{&profile.name}</p>
            <SelectField
                label="Primary orthography"
                options={orthographies.clone()}
                value={state.orthography.as_ref().map(|code| AttrValue::from(code.to_string()))}
                on_change={on_orthography}
                disabled={busy}
            />
            <label for="sentence-bank-text" class="text-sm">{"Sentence"}</label>
            <TextArea
                id="sentence-bank-text"
                rows="2"
                maxlength="500"
                disabled={busy}
                value={state.text.clone()}
                on_input={on_text}
                style={FieldStyle::RaisedCompact}
            />
            if profile.orthographies.len() > 1 {
                <SelectField
                    label="Alternative orthography"
                    options={orthographies}
                    value={state.alternate_orthography.as_ref().map(|code| AttrValue::from(code.to_string()))}
                    on_change={on_alternate_orthography}
                    disabled={busy}
                />
                <label for="sentence-bank-alternate-text" class="text-sm">
                    {"Alternative written form (optional)"}
                </label>
                <TextArea
                    id="sentence-bank-alternate-text"
                    rows="2"
                    maxlength="500"
                    disabled={busy}
                    value={state.alternate_text.clone()}
                    on_input={on_alternate_text}
                    style={FieldStyle::RaisedCompact}
                />
            }
            <label for="sentence-bank-context" class="text-sm">
                {"Intended meaning (optional)"}
            </label>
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
                    {html! { {if profile.language_code.as_str() == "cmn" {"Analyse Mandarin"} else {"Review for saving"}} }}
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
                        draft={content.draft().clone()}
                        assessment={content.mandarin_assessment().cloned()}
                        profile={profile.clone()}
                    />
                },
                Some(Review::Unassessed(content)) => html! {
                    <div class="space-y-2">
                        <p class={Typography::BodyMuted.class()}>
                            {"AI assessment is unavailable for this language. Save these written forms without an assessment."}
                        </p>
                        <SentenceDetails draft={content.draft().clone()} assessment={None} profile={profile.clone()} />
                    </div>
                },
                Some(Review::Assessed(SentenceAssessment::NeedsCorrection { explanation, suggested_revision })) => html! {
                    <div class="space-y-2 border-t border-line pt-3">
                        <p class={Typography::Heading.class()}>
                            {"Revision recommended"}
                        </p>
                        <p class="text-sm">{explanation}</p>
                        <p lang={profile.language_tag.clone()} class="text-lg">
                            {suggested_revision.text()}
                        </p>
                        <Button
                            disabled={busy}
                            on_click={on_revision}
                            variant={ButtonVariant::SmallOutline}
                            data={DataAttributes::default().with("data-sentence-bank-revision", "")}
                        >
                            {"Use revision"}
                        </Button>
                    </div>
                },
                Some(Review::Assessed(SentenceAssessment::NeedsContext { explanation })) | Some(Review::Assessed(SentenceAssessment::Invalid { explanation })) => html! {
                    <p class="text-sm" role="status">{explanation}</p>
                },
                Some(Review::Existing { sentence, .. }) => html! {
                    <div class="space-y-3" data-sentence-bank-existing="">
                        <p class={Typography::BodyMuted.class()}>
                            {if set.members.contains(&sentence.id) {"This sentence is already in the selected set."} else {"This sentence already exists in your bank. Add the existing entry and its saved written forms without another AI request."}}
                        </p>
                        <SentenceDetails
                            draft={sentence.draft.clone()}
                            assessment={sentence.mandarin_assessment.clone()}
                            profile={profile.clone()}
                        />
                    </div>
                },
                None => Html::default(),
            }}
        </section>
    }
}
