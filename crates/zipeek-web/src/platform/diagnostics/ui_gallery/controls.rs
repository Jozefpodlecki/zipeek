use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::{BusyButton, Button, ButtonVariant, IconButton};
use zipeek_ui::config::{
    ChoiceCard, ConfigLayout, ConfigOptionGroup, NumberPicker, RadioCard, Switch,
};
use zipeek_ui::input::{Checkbox, FieldStyle, FormField, SelectField, TextArea, TextField};
use zipeek_ui::layout::{ActionToolbar, Panel, PanelStyle};
use zipeek_ui::typography::Typography;

#[function_component(ControlExamples)]
pub fn control_examples() -> Html {
    let enabled = use_state(|| true);
    let busy = use_state(|| false);
    let text = use_state(String::new);
    let choice = use_state(|| 2u8);
    let count = use_state(|| 0u32);
    let notes = use_state(String::new);
    let selected = use_state(|| "basic".to_owned());
    let toggle_busy = {
        let busy = busy.clone();
        Callback::from(move |_: MouseEvent| busy.set(!*busy))
    };
    let on_click = {
        let count = count.clone();
        Callback::from(move |_: MouseEvent| count.set((*count).saturating_add(1)))
    };
    let on_input = {
        let text = text.clone();
        Callback::from(move |event: InputEvent| {
            text.set(event.target_unchecked_into::<HtmlInputElement>().value())
        })
    };
    let on_change = {
        let enabled = enabled.clone();
        Callback::from(move |event: Event| {
            enabled.set(event.target_unchecked_into::<HtmlInputElement>().checked())
        })
    };
    let on_number = {
        let choice = choice.clone();
        Callback::from(move |number: u8| choice.set(number))
    };
    let on_switch = {
        let enabled = enabled.clone();
        Callback::from(move |checked: bool| enabled.set(checked))
    };
    let on_notes = {
        let notes = notes.clone();
        Callback::from(move |event: InputEvent| {
            notes.set(event.target_unchecked_into::<HtmlTextAreaElement>().value())
        })
    };
    let on_select = {
        let selected = selected.clone();
        Callback::from(move |event: Event| {
            selected.set(event.target_unchecked_into::<HtmlSelectElement>().value())
        })
    };
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>{"Buttons and form controls"}</h4>
            <ActionToolbar>
                <Button variant={ButtonVariant::CompactPrimary} on_click={on_click.clone()}>{"Primary"}</Button>
                <Button variant={ButtonVariant::CompactSecondary} on_click={on_click.clone()}>{"Secondary"}</Button>
                <Button variant={ButtonVariant::CompactSecondary} disabled=true>{"Disabled"}</Button>
                <IconButton icon={IconData::LUCIDE_PLUS} label="Increment example counter" variant={ButtonVariant::CompactIconOutline} on_click={on_click} />
                <BusyButton pending={*busy} on_click={toggle_busy.clone()} class="min-h-9 rounded-lg border border-line px-3" label="Toggle example busy state">{"Start busy example"}</BusyButton>
                if *busy { <Button variant={ButtonVariant::CompactSecondary} on_click={toggle_busy}>{"Reset busy example"}</Button> }
                <span class={Typography::BodyMuted.class()} role="status">{format!("Actions: {}", *count)}</span>
            </ActionToolbar>
            <FormField label="Example text" description="Local gallery input" error={if text.len() > 24 { "Use 24 characters or fewer" } else { "" }}>
                <TextField style={FieldStyle::RaisedBlockInk} value={(*text).clone()} {on_input} invalid={(text.len() > 24).then_some("true")} />
            </FormField>
            <label class="flex items-center gap-2 text-sm"><Checkbox checked={*enabled} {on_change} />{"Enable example"}</label>
            <Switch label="Example switch" checked={*enabled} on_change={on_switch} />
            <FormField label="Example notes">
                <TextArea value={(*notes).clone()} on_input={on_notes} rows="2" style={FieldStyle::RaisedBlock} />
            </FormField>
            <FormField label="Example selection">
                <SelectField value={(*selected).clone()} on_change={on_select} style={FieldStyle::RaisedBlock}>
                    <option value="basic">{"Basic"}</option><option value="advanced">{"Advanced"}</option>
                </SelectField>
            </FormField>
            <ConfigOptionGroup layout={ConfigLayout::Cards}>
                {for [1u8, 2, 3].into_iter().map(|number| {
                    let on_select = on_number.reform(move |()| number);
                    html! { <RadioCard key={number} name="gallery-radio" id={number.to_string()} label={format!("Radio {number}")}
                        icon={IconData::LUCIDE_SERVER} title="Icon-led native radio choice" show_check=true
                        checked={*choice == number} {on_select} /> }
                })}
            </ConfigOptionGroup>
            <ConfigOptionGroup layout={ConfigLayout::Cards}>
                {for [1u8, 2, 3].into_iter().map(|number| {
                    let on_select = on_number.reform(move |()| number);
                    html! { <ChoiceCard key={number} label={format!("Option {number}")} selected={*choice == number} show_check=true {on_select} /> }
                })}
            </ConfigOptionGroup>
            <NumberPicker label="Bounded choice" min={1u8} max={3u8} selected={*choice} on_change={on_number} />
        </Panel>
    }
}
