use super::super::state::*;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::{button::*, input::*};

#[derive(Properties, PartialEq)]
pub struct WrittenFormsProps {
    pub state: UseReducerHandle<BankState>,
}

#[function_component(WrittenForms)]
pub fn written_forms(props: &WrittenFormsProps) -> Html {
    let state = &props.state;
    let Some(snapshot) = &state.snapshot else {
        return Html::default();
    };
    let busy = state.busy();
    let options = snapshot
        .writing_profile
        .orthographies
        .iter()
        .map(|item| SelectOption::new(&item.code, &item.label))
        .collect::<Vec<_>>();
    let on_add = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(Action::AddForm))
    };
    html! {
        <div class="space-y-3">
            {for state.forms.iter().enumerate().map(|(position, form)| {
                let on_text = {
                    let state = state.clone();
                    Callback::from(move |event: InputEvent| {
                        state.dispatch(Action::FormText(position, event.target_unchecked_into::<HtmlTextAreaElement>().value()));
                    })
                };
                let on_orthography = {
                    let state = state.clone();
                    Callback::from(move |value: AttrValue| {
                        if let Ok(code) = value.parse() { state.dispatch(Action::FormOrthography(position, code)); }
                    })
                };
                let on_remove = {
                    let state = state.clone();
                    Callback::from(move |_: MouseEvent| state.dispatch(Action::RemoveForm(position)))
                };
                let on_up = {
                    let state = state.clone();
                    Callback::from(move |_: MouseEvent| state.dispatch(Action::MoveForm(position, position.saturating_sub(1))))
                };
                let on_down = {
                    let state = state.clone();
                    Callback::from(move |_: MouseEvent| state.dispatch(Action::MoveForm(position, position + 1)))
                };
                let id = match position {
                    0 => "sentence-bank-text".to_owned(),
                    1 => "sentence-bank-alternate-text".to_owned(),
                    _ => format!("sentence-bank-form-{position}"),
                };
                html! {
                    <div
                        key={position}
                        class="space-y-2"
                        data-sentence-bank-form={position.to_string()}
                    >
                        <div class="flex flex-wrap items-end gap-2">
                            <div class="min-w-0 flex-1">
                                <SelectField
                                    label={if position == 0 { "Primary orthography" } else { "Alternative orthography" }}
                                    options={options.clone()}
                                    value={form.orthography.as_ref().map(|code| AttrValue::from(code.to_string()))}
                                    on_change={on_orthography}
                                    disabled={busy}
                                />
                            </div>
                            if state.forms.len() > 1 {
                                <IconButton
                                    icon={IconData::LUCIDE_ARROW_UP}
                                    label="Move written form up"
                                    title="Move written form up"
                                    variant={ButtonVariant::CompactIconOutline}
                                    on_click={on_up}
                                    disabled={busy || position == 0}
                                />
                                <IconButton
                                    icon={IconData::LUCIDE_ARROW_DOWN}
                                    label="Move written form down"
                                    title="Move written form down"
                                    variant={ButtonVariant::CompactIconOutline}
                                    on_click={on_down}
                                    disabled={busy || position + 1 == state.forms.len()}
                                />
                                <IconButton
                                    icon={IconData::LUCIDE_TRASH_2}
                                    label="Remove written form"
                                    title="Remove written form"
                                    variant={ButtonVariant::CompactIconOutline}
                                    on_click={on_remove}
                                    disabled={busy}
                                />
                            }
                        </div>
                        <label
                            for={id.clone()}
                            class="text-sm"
                        >{if position == 0 { "Sentence" } else { "Alternative written form" }}</label>
                        <TextArea
                            id={id}
                            rows="2"
                            maxlength="500"
                            disabled={busy}
                            value={form.text.clone()}
                            on_input={on_text}
                            style={FieldStyle::RaisedCompact}
                        />
                    </div>
                }
            })}
            <Button
                disabled={busy}
                on_click={on_add}
                variant={ButtonVariant::CompactOutline}
            >
                {"Add written form"}
            </Button>
        </div>
    }
}
