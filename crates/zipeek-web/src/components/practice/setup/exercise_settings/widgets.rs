pub(in crate::components::practice::setup) use zipeek_ui::config::{ConfigField, ConfigLayout, ConfigOptionGroup, ConfigSection};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use web_sys::HtmlInputElement;
use zipeek_ui::config::{CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, CONFIG_INPUT_CLASS};

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigSwitchProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub marker: SwitchMarker,
    pub checked: bool,
    pub on_change: Callback<bool>,
}

#[function_component(ConfigSwitch)]
pub(in crate::components::practice::setup) fn config_switch(props: &ConfigSwitchProps) -> Html {
    let onchange = props.on_change.reform(|event: Event| event.target_unchecked_into::<HtmlInputElement>().checked());
    html! { <label class="flex min-h-9 cursor-pointer items-center justify-between gap-4 rounded-lg border border-line px-2.5 py-1.5">
        <span class="min-w-0"><span class="block font-medium">{&props.label}</span>
        if !props.description.is_empty() { <span class="block text-xs text-muted">{&props.description}</span> }</span>
        <input type="checkbox" role="switch" checked={props.checked} {onchange} class="relative h-[1.375rem] w-10 shrink-0 cursor-pointer appearance-none rounded-full border border-line bg-raised after:absolute after:left-[.15rem] after:top-[.15rem] after:size-[.95rem] after:rounded-full after:bg-ink after:content-[''] checked:border-accent checked:bg-accent-soft checked:after:left-[1.2rem] checked:after:bg-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            data-practice-option={props.marker.practice_id()}
            data-practice-retry-incorrect={(props.marker == SwitchMarker::Retry).then_some("")}
            data-practice-show-audio={(props.marker == SwitchMarker::Audio).then_some("")}
            data-practice-pinyin-hint={(props.marker == SwitchMarker::Hint).then_some("")}
            data-practice-auto-check={(props.marker == SwitchMarker::AutoCheck).then_some("")}
            data-writing-animation-enabled={(props.marker == SwitchMarker::WritingAnimation).then_some("")}
            data-writing-prompt-option={props.marker.writing_id()} />
    </label> }
}

#[derive(Clone, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigChoice {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Option<IconData>,
    pub description: &'static str,
    pub selected: bool,
    pub on_select: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigOptionCardsProps {
    pub label: AttrValue,
    pub choices: Vec<ConfigChoice>,
}
#[function_component(ConfigOptionCards)]
pub(in crate::components::practice::setup) fn config_option_cards(props: &ConfigOptionCardsProps) -> Html {
    html! { <ConfigSection label={props.label.clone()}>
        <ConfigOptionGroup layout={ConfigLayout::Cards}>
            {for props.choices.iter().map(|choice| html! {
                <ConfigButton key={choice.id} id={choice.id} label={choice.label} description={choice.description}
                    icon={choice.icon} selected={choice.selected} show_check={false} on_select={choice.on_select.clone()} />
            })}
        </ConfigOptionGroup>
    </ConfigSection> }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(in crate::components::practice::setup) enum SwitchMarker {
    #[default]
    None,
    Retry,
    Audio,
    Hint,
    AutoCheck,
    WritingAnimation,
    WritingPinyin,
    WritingMeaning,
    WritingAudio,
}

impl SwitchMarker {
    fn practice_id(self) -> Option<&'static str> {
        match self {
            Self::Retry => Some("retry"),
            Self::Audio => Some("audio"),
            Self::Hint => Some("pinyin-hint"),
            Self::AutoCheck => Some("auto-check"),
            _ => None,
        }
    }

    fn writing_id(self) -> Option<&'static str> {
        match self {
            Self::WritingPinyin => Some("pinyin"),
            Self::WritingMeaning => Some("meaning"),
            Self::WritingAudio => Some("audio"),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(in crate::components::practice::setup) enum ButtonMarker {
    #[default]
    None,
    PairCount,
    MatchingOrder,
    Format,
    ImageGrid,
    ImageCorrect,
    HuntDifficulty,
    TranslationDirection,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigButtonProps {
    pub id: AttrValue,
    pub label: AttrValue,
    pub selected: bool,
    pub on_select: Callback<()>,
    #[prop_or_default]
    pub marker: ButtonMarker,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub icon: Option<IconData>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub show_check: bool,
}

#[function_component(ConfigButton)]
pub(in crate::components::practice::setup) fn config_button(props: &ConfigButtonProps) -> Html {
    let onclick = props.on_select.reform(|_: MouseEvent| ());
    let marker = |kind| (props.marker == kind).then(|| props.id.clone());
    html! {
        <button type="button" aria-pressed={props.selected.to_string()} {onclick}
            data-config-choice={props.id.clone()}
            data-pair-count={marker(ButtonMarker::PairCount)}
            data-matching-order={marker(ButtonMarker::MatchingOrder)}
            data-setup-choice={marker(ButtonMarker::Format)}
            data-image-grid-size={marker(ButtonMarker::ImageGrid)}
            data-image-correct-count={marker(ButtonMarker::ImageCorrect)}
            data-hunt-difficulty={marker(ButtonMarker::HuntDifficulty)}
            data-translation-direction={marker(ButtonMarker::TranslationDirection)}
            class={classes!(CONFIG_CHOICE_CLASS, if props.compact { CONFIG_COMPACT_CLASS } else { "text-left" })}>
            <span class="flex items-center gap-2">
                if let Some((left, right)) = props.label.split_once(" → ") {
                    <span>{left}</span><Icon data={IconData::LUCIDE_ARROW_RIGHT} width="16px" height="16px" /><span>{right}</span>
                } else {
                    if let Some(icon) = props.icon { <Icon data={icon} width="16px" height="16px" /> }
                    <span class="flex-1 font-medium">{&props.label}</span>
                }
                if props.selected && props.show_check { <Icon data={IconData::LUCIDE_CHECK} width="16px" height="16px" /> }
            </span>
            if !props.description.is_empty() { <span class="block text-xs text-muted">{&props.description}</span> }
        </button>
    }
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigNumberPickerProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    pub min: u8,
    pub max: u8,
    pub selected: u8,
    pub on_change: Callback<u8>,
    #[prop_or_default]
    pub marker: ButtonMarker,
}

#[function_component(ConfigNumberPicker)]
pub(in crate::components::practice::setup) fn config_number_picker(props: &ConfigNumberPickerProps) -> Html {
    html! {
        <ConfigSection label={props.label.clone()} description={props.description.clone()}>
            <ConfigOptionGroup layout={ConfigLayout::Segments}>
                {for (props.min..=props.max).map(|number| {
                    let on_select = props.on_change.reform(move |()| number);
                    html! { <ConfigButton key={number} id={number.to_string()} label={number.to_string()}
                        selected={props.selected == number} marker={props.marker} compact={true} {on_select} /> }
                })}
            </ConfigOptionGroup>
        </ConfigSection>
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(in crate::components::practice::setup) enum RadioMarker {
    #[default]
    None,
    Listening,
    WritingGuidance,
    WritingAssistance,
    TypedChoice,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigRadioProps {
    pub name: AttrValue,
    pub id: AttrValue,
    pub label: AttrValue,
    pub checked: bool,
    pub on_select: Callback<()>,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub marker: RadioMarker,
    #[prop_or_default]
    pub compact: bool,
}

#[function_component(ConfigRadio)]
pub(in crate::components::practice::setup) fn config_radio(props: &ConfigRadioProps) -> Html {
    let onchange = props.on_select.reform(|_: Event| ());
    let marker = |kind| (props.marker == kind).then(|| props.id.clone());
    html! {
        <label class={classes!("relative", "flex", "min-h-9", "cursor-pointer", "gap-2.5", "rounded-lg", "border", "border-line", "bg-surface", "px-3", "py-1.5", "[overflow-wrap:anywhere]", "has-[:checked]:border-accent", "has-[:checked]:bg-accent-soft", "has-[:focus-visible]:outline-2", "has-[:focus-visible]:outline-offset-2", "has-[:focus-visible]:outline-accent", if props.compact { "min-w-11 flex-auto items-center justify-center text-center" } else { "items-start" })}>
            <input type="radio" class="absolute inset-0 m-0 h-full w-full cursor-pointer opacity-0" name={props.name.clone()} value={props.id.clone()} checked={props.checked} {onchange}
                data-listening-visibility={marker(RadioMarker::Listening)}
                data-writing-guidance-option={marker(RadioMarker::WritingGuidance)}
                data-writing-assistance-option={marker(RadioMarker::WritingAssistance)}
                data-practice-choice={marker(RadioMarker::TypedChoice)} />
            <span class="min-w-0"><span class="block font-medium">{&props.label}</span>
                if !props.description.is_empty() { <span class="block text-xs text-muted">{&props.description}</span> }
            </span>
        </label>
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(in crate::components::practice::setup) enum PanelMarker {
    #[default]
    None,
    Hunt,
    Image,
    Listening,
    Narrative,
    Builder,
    Transformation,
    Translation,
    Typing,
    Writing,
    Speaking,
    Standalone,
    Debug,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigPanelProps {
    #[prop_or_default]
    pub marker: PanelMarker,
    #[prop_or_default]
    pub family: Option<AttrValue>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ConfigPanel)]
pub(in crate::components::practice::setup) fn config_panel(props: &ConfigPanelProps) -> Html {
    let marker = |kind| (props.marker == kind).then_some("");
    html! {
        <section role="tabpanel" class="flex w-full min-w-0 flex-col gap-4 rounded-xl border border-line bg-surface p-4 text-sm"
            data-character-hunt-settings={marker(PanelMarker::Hunt)}
            data-image-vocabulary-settings={marker(PanelMarker::Image)}
            data-listening-settings={marker(PanelMarker::Listening)}
            data-narrative-settings={marker(PanelMarker::Narrative)}
            data-sentence-builder-settings={marker(PanelMarker::Builder)}
            data-transformation-setup={marker(PanelMarker::Transformation)}
            data-translation-setup={marker(PanelMarker::Translation)}
            data-component={(props.marker == PanelMarker::Typing).then_some("practice-type-settings")}
            data-write-hanzi-settings={marker(PanelMarker::Writing)}
            data-speaking-setup={marker(PanelMarker::Speaking)}
            data-standalone-exercise={marker(PanelMarker::Standalone)}
            data-test-exercise-settings={marker(PanelMarker::Debug)}
            data-practice-variant-settings={props.family.clone()}>
            {for props.children.iter()}
        </section>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::components::practice::setup) enum NumberFieldMarker {
    ImageCorrectCount,
    DebugDuration,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigNumericInputProps {
    pub label: AttrValue,
    pub min: u32,
    pub max: u32,
    #[prop_or(1)]
    pub step: u32,
    pub value: u32,
    pub marker: NumberFieldMarker,
    pub on_change: Callback<u32>,
}

#[function_component(ConfigNumericInput)]
pub(in crate::components::practice::setup) fn config_numeric_input(props: &ConfigNumericInputProps) -> Html {
    let onchange = {
        let on_change = props.on_change.clone();
        let (min, max, current) = (props.min, props.max, props.value);
        Callback::from(move |event: Event| {
            let input: HtmlInputElement = event.target_unchecked_into();
            match input.value().parse::<u32>() {
                Ok(value) if (min..=max).contains(&value) => on_change.emit(value),
                _ => input.set_value(&current.to_string()),
            }
        })
    };
    html! {
        <ConfigField label={props.label.clone()}>
            <input type="number" min={props.min.to_string()} max={props.max.to_string()} step={props.step.to_string()} value={props.value.to_string()}
                data-image-correct-count={(props.marker == NumberFieldMarker::ImageCorrectCount).then_some("")}
                data-test-exercise-duration={(props.marker == NumberFieldMarker::DebugDuration).then_some("")}
                id={(props.marker == NumberFieldMarker::DebugDuration).then_some("test-exercise-duration")}
                class={CONFIG_INPUT_CLASS} {onchange} />
        </ConfigField>
    }
}

#[derive(Clone, PartialEq)]
pub(in crate::components::practice::setup) struct SelectOption {
    pub value: AttrValue,
    pub label: AttrValue,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigSelectProps {
    pub label: AttrValue,
    pub selected: AttrValue,
    pub options: Vec<SelectOption>,
    pub on_change: Callback<AttrValue>,
    #[prop_or_default]
    pub image_grid: bool,
}

#[function_component(ConfigSelect)]
pub(in crate::components::practice::setup) fn config_select(props: &ConfigSelectProps) -> Html {
    let onchange = props.on_change.reform(|event: Event| AttrValue::from(event.target_unchecked_into::<web_sys::HtmlSelectElement>().value()));
    html! {
        <ConfigField label={props.label.clone()}>
            <select class={CONFIG_INPUT_CLASS} value={props.selected.clone()} {onchange} data-image-grid-size={props.image_grid.then_some("")}>
                {for props.options.iter().map(|option| html! {
                    <option key={option.value.to_string()} value={option.value.clone()} selected={props.selected == option.value}>{&option.label}</option>
                })}
            </select>
        </ConfigField>
    }
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigAutocompleteProps {
    pub id: AttrValue,
    pub label: AttrValue,
    pub placeholder: AttrValue,
    pub controls: AttrValue,
    pub value: AttrValue,
    pub open: bool,
    #[prop_or_default]
    pub active_id: Option<AttrValue>,
    pub on_input: Callback<String>,
    pub on_key: Callback<KeyboardEvent>,
    pub on_toggle: Callback<MouseEvent>,
    #[prop_or_default]
    pub grammar_search: bool,
}

#[function_component(ConfigAutocomplete)]
pub(in crate::components::practice::setup) fn config_autocomplete(props: &ConfigAutocompleteProps) -> Html {
    let oninput = props.on_input.reform(|event: InputEvent| event.target_unchecked_into::<HtmlInputElement>().value());
    html! {
        <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent [&>svg]:shrink-0">
            <Icon data={IconData::LUCIDE_SEARCH} width="18px" height="18px" />
            <input class="min-h-9 min-w-0 flex-1 bg-transparent" id={props.id.clone()} aria-label={props.label.clone()} role="combobox" aria-autocomplete="list"
                aria-activedescendant={if props.open { props.active_id.clone() } else { None }} aria-expanded={props.open.to_string()}
                aria-controls={if props.open { Some(props.controls.clone()) } else { None }} autocomplete="off" type="search"
                data-transformation-pattern-search={props.grammar_search.then_some("")}
                value={props.value.clone()} {oninput} onkeydown={props.on_key.clone()} placeholder={props.placeholder.clone()} />
            <button type="button" aria-label="Toggle search results" aria-expanded={props.open.to_string()} onclick={props.on_toggle.clone()} class="min-h-9 px-2">
                <Icon data={IconData::LUCIDE_CHEVRON_DOWN} width="18px" height="18px" />
            </button>
        </div>
    }
}

#[derive(Clone, PartialEq)]
pub(in crate::components::practice::setup) struct MultiSelectChoice {
    pub id: &'static str,
    pub label: &'static str,
    pub selected: bool,
    pub on_toggle: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub(in crate::components::practice::setup) struct ConfigMultiSelectProps {
    pub label: AttrValue,
    pub choices: Vec<MultiSelectChoice>,
    #[prop_or_default]
    pub marker: ButtonMarker,
    #[prop_or_default]
    pub icon: Option<IconData>,
}

#[function_component(ConfigMultiSelect)]
pub(in crate::components::practice::setup) fn config_multi_select(props: &ConfigMultiSelectProps) -> Html {
    html! {
        <ConfigSection label={props.label.clone()}>
            <ConfigOptionGroup layout={ConfigLayout::Cards}>
                {for props.choices.iter().map(|choice| html! {
                    <ConfigButton key={choice.id} id={choice.id} label={choice.label} selected={choice.selected}
                        marker={props.marker} icon={props.icon} show_check={false} on_select={choice.on_toggle.clone()} />
                })}
            </ConfigOptionGroup>
        </ConfigSection>
    }
}
