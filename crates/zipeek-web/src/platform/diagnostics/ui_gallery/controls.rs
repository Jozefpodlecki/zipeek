use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::config::*;
use zipeek_ui::input::*;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

#[function_component(ControlExamples)]
pub fn control_examples() -> Html {
    let enabled = use_state(|| true);
    let mixed = use_state_eq(|| CheckState::Indeterminate);
    let on_mixed = {
        let mixed = mixed.clone();
        Callback::from(move |checked: bool| mixed.set(CheckState::from(checked)))
    };
    let reject_toggle = Callback::from(|_: bool| ());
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
        Callback::from(move |checked: bool| enabled.set(checked))
    };
    let on_number = {
        let choice = choice.clone();
        Callback::from(move |number: u8| choice.set(number))
    };
    let on_switch = {
        let enabled = enabled.clone();
        Callback::from(move |checked: bool| enabled.set(checked))
    };
    let on_query_keydown = Callback::from(|_: KeyboardEvent| ());
    let on_notes = {
        let notes = notes.clone();
        Callback::from(move |event: InputEvent| {
            notes.set(event.target_unchecked_into::<HtmlTextAreaElement>().value())
        })
    };
    let on_select = {
        let selected = selected.clone();
        Callback::from(move |value: AttrValue| selected.set(value.to_string()))
    };
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>{"Buttons and form controls"}</h4>
            <ActionToolbar>
                <Button
                    variant={ButtonVariant::CompactPrimary}
                    on_click={on_click.clone()}
                >{"Primary"}</Button>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    on_click={on_click.clone()}
                >{"Secondary"}</Button>
                <Button variant={ButtonVariant::CompactSecondary} disabled=true>{"Disabled"}</Button>
                <IconButton
                    icon={IconData::LUCIDE_PLUS}
                    label="Increment example counter"
                    variant={ButtonVariant::CompactIconOutline}
                    on_click={on_click}
                />
                <BusyButton
                    pending={*busy}
                    on_click={toggle_busy.clone()}
                    class="min-h-9 rounded-lg border border-line px-3"
                    label="Toggle example busy state"
                >{"Start busy example"}</BusyButton>
                if *busy { <Button variant={ButtonVariant::CompactSecondary} on_click={toggle_busy}>{"Reset busy example"}</Button> }
                <span
                    class={Typography::BodyMuted.class()}
                    role="status"
                >{format!("Actions: {}", *count)}</span>
            </ActionToolbar>
            <FormField
                label="Example text"
                description="Local gallery input"
                error={if text.len() > 24 { "Use 24 characters or fewer" } else { "" }}
            >
                <TextField
                    style={FieldStyle::RaisedBlockInk}
                    value={(*text).clone()}
                    {on_input}
                    invalid={(text.len() > 24).then_some("true")}
                />
            </FormField>
            <div
                data-gallery-toggle-examples=""
                class="grid min-w-0 gap-2"
            >
                <label class="flex items-center gap-2 text-sm"><Checkbox state={CheckState::from(*enabled)} {on_change}
                    data={DataAttributes::default().with("data-gallery-checkbox", "standard")} />{"Enable example"}</label>
                <label class="flex items-center gap-2 text-sm"><Checkbox state={*mixed} on_change={on_mixed}
                    data={DataAttributes::default().with("data-gallery-checkbox", "mixed")} />{"Partially selected example"}</label>
                <label class="flex items-center gap-2 text-sm"><Checkbox state={CheckState::Checked} disabled=true on_change={reject_toggle.clone()}
                    data={DataAttributes::default().with("data-gallery-checkbox", "disabled")} />{"Disabled checked option"}</label>
                <label class="flex items-center gap-2 text-sm"><Checkbox state={CheckState::Checked} on_change={reject_toggle.clone()}
                    data={DataAttributes::default().with("data-gallery-checkbox", "rejected")} />{"Owner declines change (controlled example)"}</label>
                <Switch
                    label="Example switch"
                    checked={*enabled}
                    on_change={on_switch}
                    data={DataAttributes::default().with("data-gallery-switch", "standard")}
                />
                <Switch label="Disabled switch" checked=false disabled=true on_change={reject_toggle}
                    data={DataAttributes::default().with("data-gallery-switch", "disabled")} />
            </div>
            <FormField label="Wrapping query editor">
                  <Combobox
                      multiline=true
                      value={(*notes).clone()}
                      on_input={on_notes.clone()}
                      on_keydown={on_query_keydown}
                      expanded=false
                      label="Gallery wrapping query"
                      class="w-full rounded-lg border border-line bg-raised px-3 py-2"
                      placeholder="contains:water history:mistakes exercise:matching since:7d"
                  />
              </FormField>
              <FormField label="Example notes">
                <TextArea
                    value={(*notes).clone()}
                    on_input={on_notes}
                    rows="2"
                    style={FieldStyle::RaisedBlock}
                />
            </FormField>
            <FormField label="Example selection">
                <SelectField
                    value={(*selected).clone()}
                    label="Example selection"
                    on_change={on_select}
                    style={FieldStyle::RaisedBlock}
                    options={vec![SelectOption::new("basic", "Basic"), SelectOption::new("advanced", "Advanced")]}
                />
            </FormField>
            <RadioGroup name="gallery-radio" label="Example radio group" layout={ConfigLayout::Cards} show_check=true
                value={Some(AttrValue::from((*choice).to_string()))}
                options={[1u8, 2, 3, 4].into_iter().map(|number| {
                    let mut option = RadioOption::new(number, format!("Radio {number}"));
                    option.option.icon = Some(IconData::LUCIDE_SERVER);
                    option.option.disabled = number == 4;
                    option.title = Some("Icon-led radio choice".into());
                    option.data = option.data.with("data-gallery-radio", number.to_string());
                    option
                }).collect::<Vec<_>>()}
                on_change={{ let choice = choice.clone(); Callback::from(move |value: AttrValue| {
                    if let Ok(value) = value.parse::<u8>() { choice.set(value); }
                }) }} />
            <RadioGroup name="gallery-radio" label="Disabled radio group" layout={ConfigLayout::Segments} disabled=true
                value={Some(AttrValue::from("1"))}
                options={[1u8, 2].into_iter().map(|number| {
                    let mut option = RadioOption::new(number, format!("Disabled {number}"));
                    option.data = option.data.with("data-gallery-radio-disabled-group", number.to_string());
                    option
                }).collect::<Vec<_>>()}
                on_change={Callback::from(|_: AttrValue| ())} />
            <ConfigOptionGroup layout={ConfigLayout::Cards}>
                {for [1u8, 2, 3].into_iter().map(|number| {
                    let on_select = on_number.reform(move |()| number);
                    html! {
                        <ChoiceCard
                            key={number}
                            label={format!("Option {number}")}
                            selected={*choice == number}
                            show_check=true
                            {on_select}
                        />
                    }
                })}
            </ConfigOptionGroup>
            <NumberPicker
                label="Bounded choice"
                min={1u8}
                max={3u8}
                selected={*choice}
                on_change={on_number}
            />
        </Panel>
    }
}
