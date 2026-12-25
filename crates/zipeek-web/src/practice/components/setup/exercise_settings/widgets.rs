use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::config::*;
pub use zipeek_ui::config::{ConfigLayout, ConfigOptionGroup, ConfigSection};
use zipeek_ui::input::*;

#[derive(Properties, PartialEq)]
pub struct ConfigSwitchProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub marker: SwitchMarker,
    pub checked: bool,
    pub on_change: Callback<bool>,
}

#[function_component(ConfigSwitch)]
pub fn config_switch(props: &ConfigSwitchProps) -> Html {
    let data = DataAttributes::default()
        .with("data-practice-option", props.marker.practice_id())
        .with(
            "data-practice-retry-incorrect",
            (props.marker == SwitchMarker::Retry).then_some(""),
        )
        .with(
            "data-practice-show-audio",
            (props.marker == SwitchMarker::Audio).then_some(""),
        )
        .with(
            "data-practice-pinyin-hint",
            (props.marker == SwitchMarker::Hint).then_some(""),
        )
        .with(
            "data-practice-auto-check",
            (props.marker == SwitchMarker::AutoCheck).then_some(""),
        )
        .with(
            "data-writing-animation-enabled",
            (props.marker == SwitchMarker::WritingAnimation).then_some(""),
        )
        .with("data-writing-prompt-option", props.marker.writing_id());
    html! { <Switch label={props.label.clone()} description={props.description.clone()}
    checked={props.checked} on_change={props.on_change.clone()} {data} /> }
}

#[derive(Clone, PartialEq)]
pub struct ConfigChoice {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Option<IconData>,
    pub description: &'static str,
    pub selected: bool,
    pub on_select: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub struct ConfigOptionCardsProps {
    pub label: AttrValue,
    pub choices: Vec<ConfigChoice>,
}
#[function_component(ConfigOptionCards)]
pub fn config_option_cards(props: &ConfigOptionCardsProps) -> Html {
    html! { <ConfigSection label={props.label.clone()}>
        <ConfigOptionGroup layout={ConfigLayout::Cards}>
            {for props.choices.iter().map(|choice| html! {
                <ConfigButton
                    key={choice.id}
                    id={choice.id}
                    label={choice.label}
                    description={choice.description}
                    icon={choice.icon}
                    selected={choice.selected}
                    show_check={false}
                    on_select={choice.on_select.clone()}
                />
            })}
        </ConfigOptionGroup>
    </ConfigSection> }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SwitchMarker {
    #[default]
    None,
    Retry,
    Audio,
    Hint,
    AutoCheck,
    BuilderTileAudio,
    BuilderSentenceAudio,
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
            Self::BuilderTileAudio => Some("builder-tile-audio"),
            Self::BuilderSentenceAudio => Some("builder-sentence-audio"),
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
pub enum ButtonMarker {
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

impl ButtonMarker {
    const fn attribute(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::PairCount => Some("data-pair-count"),
            Self::MatchingOrder => Some("data-matching-order"),
            Self::Format => Some("data-setup-choice"),
            Self::ImageGrid => Some("data-image-grid-size"),
            Self::ImageCorrect => Some("data-image-correct-count"),
            Self::HuntDifficulty => Some("data-hunt-difficulty"),
            Self::TranslationDirection => Some("data-translation-direction"),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ConfigButtonProps {
    pub id: AttrValue,
    pub label: AttrValue,
    pub selected: bool,
    #[prop_or_default]
    pub disabled: bool,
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
pub fn config_button(props: &ConfigButtonProps) -> Html {
    let mut data = DataAttributes::default().with("data-config-choice", props.id.clone());
    if let Some(marker) = props.marker.attribute() {
        data = data.with(marker, props.id.clone());
    }
    html! {
        <ChoiceCard
            label={props.label.clone()}
            description={props.description.clone()}
            icon={props.icon}
            disabled={props.disabled}
            selected={props.selected}
            show_check={props.show_check}
            compact={props.compact}
            on_select={props.on_select.clone()}
            {data}
        />
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum RadioMarker {
    #[default]
    None,
    Listening,
    WritingGuidance,
    WritingCharacterPolicy,
    WritingMode,
    WritingPrefill,
    WritingAssistance,
    TypedChoice,
}

/// Adapt feature-domain enum choices into the shared controlled radio group.
/// The option IDs remain stable diagnostic selectors, not domain state.
pub fn config_radio_group<T, I, L, D>(
    name: impl Into<AttrValue>,
    label: impl Into<AttrValue>,
    layout: ConfigLayout,
    marker: RadioMarker,
    choices: impl IntoIterator<Item = (I, T, L, D)>,
    selected: T,
    on_change: Callback<T>,
) -> Html
where
    T: Copy + PartialEq + 'static,
    I: ToString,
    L: ToString,
    D: Into<AttrValue>,
{
    let mut values = Vec::new();
    let mut value = None;
    let options = choices.into_iter().map(|(id, choice, label, description)| {
        let mut option = RadioOption::new(id, label);
        let id = option.option.value.clone();
        let description: AttrValue = description.into();
        if !description.is_empty() {
            option.option.description = Some(description);
        }
        let attribute = match marker {
            RadioMarker::None => None,
            RadioMarker::Listening => Some("data-listening-visibility"),
            RadioMarker::WritingGuidance => Some("data-writing-guidance-option"),
            RadioMarker::WritingCharacterPolicy => Some("data-writing-character-policy"),
            RadioMarker::WritingMode => Some("data-writing-mode"),
            RadioMarker::WritingPrefill => Some("data-writing-prefill"),
            RadioMarker::WritingAssistance => Some("data-writing-assistance-option"),
            RadioMarker::TypedChoice => Some("data-practice-choice"),
        };
        if let Some(attribute) = attribute {
            option.data = option.data.with(attribute, id.clone());
        }
        if selected == choice { value = Some(id.clone()); }
        values.push((id, choice));
        option
    }).collect::<Vec<_>>();
    let on_change = Callback::from(move |id: AttrValue| {
        if let Some((_, choice)) = values.iter().find(|(value, _)| value == &id) {
            on_change.emit(*choice);
        }
    });
    let name: AttrValue = name.into();
    let label: AttrValue = label.into();
    html! { <RadioGroup {name} {label} {layout} {options} {value} {on_change} /> }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum PanelMarker {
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
pub struct ConfigPanelProps {
    #[prop_or_default]
    pub marker: PanelMarker,
    #[prop_or_default]
    pub family: Option<AttrValue>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ConfigPanel)]
pub fn config_panel(props: &ConfigPanelProps) -> Html {
    let marker = |kind| (props.marker == kind).then_some("");
    html! {
        <section
            role="tabpanel"
            class="flex w-full min-w-0 flex-col gap-4 rounded-xl border border-line bg-surface p-4 text-sm"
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
            data-practice-variant-settings={props.family.clone()}
        >
            {for props.children.iter()}
        </section>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum NumberFieldMarker {
    ImageCorrectCount,
    DebugDuration,
}

#[derive(Properties, PartialEq)]
pub struct ConfigNumericInputProps {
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
pub fn config_numeric_input(props: &ConfigNumericInputProps) -> Html {
    let range = IntegerRange::new(u64::from(props.min), u64::from(props.max), u64::from(props.step));
    let on_change = props.on_change.reform(|value: u64| value as u32);
    html! {
        <FormField label={props.label.clone()}>
            <NumberField
                {range}
                value={Some(u64::from(props.value))}
                label={props.label.clone()}
                id={(props.marker == NumberFieldMarker::DebugDuration).then_some("test-exercise-duration")}
                class="block w-full"
                update={NumberUpdate::Commit(on_change)}
                data={DataAttributes::default().with("data-image-correct-count", (props.marker == NumberFieldMarker::ImageCorrectCount).then_some("")).with("data-test-exercise-duration", (props.marker == NumberFieldMarker::DebugDuration).then_some(""))}
            />
        </FormField>
    }
}

#[derive(Properties, PartialEq)]
pub struct ConfigSelectProps {
    pub label: AttrValue,
    pub selected: AttrValue,
    pub options: Vec<SelectOption>,
    pub on_change: Callback<AttrValue>,
    #[prop_or_default]
    pub image_grid: bool,
}

#[function_component(ConfigSelect)]
pub fn config_select(props: &ConfigSelectProps) -> Html {
    html! {
        <FormField label={props.label.clone()}>
            <SelectField
                class={CONFIG_INPUT_CLASS}
                label={props.label.clone()}
                value={props.selected.clone()}
                on_change={props.on_change.clone()}
                options={props.options.clone()}
                data={DataAttributes::default().with("data-image-grid-size", props.image_grid.then_some(""))}
            />
        </FormField>
    }
}

#[derive(Properties, PartialEq)]
pub struct ConfigAutocompleteProps {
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
pub fn config_autocomplete(props: &ConfigAutocompleteProps) -> Html {
    let oninput = props
        .on_input
        .reform(|event: InputEvent| event.target_unchecked_into::<HtmlInputElement>().value());
    html! {
        <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent [&>svg]:shrink-0">
            <Icon
                data={IconData::LUCIDE_SEARCH}
                width="18px"
                height="18px"
            />
            <Combobox class="min-h-9 min-w-0 flex-1 bg-transparent" id={props.id.clone()} label={props.label.clone()}
                active_id={if props.open { props.active_id.clone() } else { None }} expanded={props.open}
                controls={if props.open { Some(props.controls.clone()) } else { None }} autocomplete="off" search=true
                value={props.value.clone()} on_input={oninput} on_keydown={props.on_key.clone()} placeholder={props.placeholder.clone()}  data={DataAttributes::default().with("data-transformation-pattern-search", props.grammar_search.then_some(""))} />
            <IconButton
                label="Toggle search results"
                expanded={props.open.to_string()}
                on_click={props.on_toggle.clone()}
                class="min-h-9 px-2"
                icon={IconData::LUCIDE_CHEVRON_DOWN}
                width="18px"
                height="18px"
            />
        </div>
    }
}

#[derive(Clone, PartialEq)]
pub struct MultiSelectChoice {
    pub id: AttrValue,
    pub label: AttrValue,
    pub selected: bool,
    pub on_toggle: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub struct ConfigMultiSelectProps {
    pub label: AttrValue,
    pub choices: Vec<MultiSelectChoice>,
    #[prop_or_default]
    pub marker: ButtonMarker,
    #[prop_or_default]
    pub icon: Option<IconData>,
}

#[function_component(ConfigMultiSelect)]
pub fn config_multi_select(props: &ConfigMultiSelectProps) -> Html {
    html! {
        <ConfigSection label={props.label.clone()}>
            <ConfigOptionGroup layout={ConfigLayout::Cards}>
                {for props.choices.iter().map(|choice| html! {
                    <ConfigButton
                        key={choice.id.to_string()}
                        id={choice.id.clone()}
                        label={choice.label.clone()}
                        selected={choice.selected}
                        marker={props.marker}
                        icon={props.icon}
                        show_check={false}
                        on_select={choice.on_toggle.clone()}
                    />
                })}
            </ConfigOptionGroup>
        </ConfigSection>
    }
}


pub fn catalogue_integer_choices(
    configuration: &zipeek_db::practice::ExerciseConfigurationRecord,
    parameter: &str,
    label: &str,
    selected: u8,
    on_change: Callback<u8>,
    allowed: impl Fn(u8) -> bool,
) -> Html {
    let description = configuration.bindings.iter().find(|binding| binding.code == parameter)
        .and_then(|binding| binding.description.clone()).unwrap_or_default();
    html! {
        <ConfigSection
            label={label.to_owned()}
            {description}
        >
            <ConfigOptionGroup layout={ConfigLayout::Segments}>
                {for configuration.options_for(parameter).into_iter().filter_map(|option| {
                    let value = u8::try_from(option.integer_value?).ok()?;
                    if !allowed(value) { return None; }
                    Some(html! { <ConfigButton key={option.option_code.clone()} id={value.to_string()}
                        label={option.title.clone()} compact={true} selected={selected == value}
                        on_select={on_change.reform(move |()| value)} /> })
                })}
            </ConfigOptionGroup>
        </ConfigSection>
    }
}
