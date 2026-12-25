use std::collections::BTreeSet;
use yew::prelude::*;
use zipeek_core::HskSystem;
use zipeek_exercises::practice_draft::HskBand;
use zipeek_ui::button::Button;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct HskPreferencesSelectorProps {
    pub standard: u8,
    pub bands: BTreeSet<HskBand>,
    pub on_standard: Callback<u8>,
    pub on_toggle: Callback<HskBand>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct HskStandardOption {
    number: u8,
    label: &'static str,
}

const STANDARD_OPTIONS: [HskStandardOption; 3] = [
    HskStandardOption {
        number: 2,
        label: "2.0",
    },
    HskStandardOption {
        number: 3,
        label: "3.0",
    },
    HskStandardOption {
        number: 0,
        label: "Mixed",
    },
];

#[derive(Properties, PartialEq)]
struct HskStandardButtonProps {
    option: HskStandardOption,
    selected: bool,
    on_select: Callback<u8>,
}

#[function_component(HskStandardButton)]
fn hsk_standard_button(props: &HskStandardButtonProps) -> Html {
    let on_click = {
        let on_select = props.on_select.clone();
        let number = props.option.number;
        Callback::from(move |_| on_select.emit(number))
    };
    html! {
        <Button
            pressed={props.selected.to_string()}
            class={classes!(
                "min-h-10", "rounded-lg", "px-4", "text-sm", "font-semibold",
                if props.selected {
                    classes!("bg-brand-action", "text-white")
                } else {
                    classes!("text-muted", "hover:bg-surface", "hover:text-ink")
                }
            )}
            on_click={on_click}
        >
            <>{props.option.label}</>
        </Button>
    }
}

#[derive(Properties, PartialEq)]
struct HskBandButtonProps {
    band: HskBand,
    selected: bool,
    label: String,
    on_toggle: Callback<HskBand>,
}

#[function_component(HskBandButton)]
fn hsk_band_button(props: &HskBandButtonProps) -> Html {
    let on_click = {
        let on_toggle = props.on_toggle.clone();
        let band = props.band;
        Callback::from(move |_| on_toggle.emit(band))
    };
    html! {
        <Button
            pressed={props.selected.to_string()}
            class={classes!(
                "min-h-10", "rounded-lg", "border", "px-4", "text-sm",
                if props.selected {
                    classes!("border-brand-action", "bg-brand-action", "text-white")
                } else {
                    classes!("border-line", "bg-raised", "hover:bg-surface")
                }
            )}
            on_click={on_click}
        >
            <>{&props.label}</>
        </Button>
    }
}

#[derive(Properties, PartialEq)]
struct HskSystemBandsProps {
    system: HskSystem,
    mixed: bool,
    selected_bands: BTreeSet<HskBand>,
    on_toggle: Callback<HskBand>,
}

#[function_component(HskSystemBands)]
fn hsk_system_bands(props: &HskSystemBandsProps) -> Html {
    let bands = props.system.levels().iter().copied().map(|level| {
        let band = HskBand::from_level(level);
        let label = if level.as_i32() == 7 {
            "7–9".to_owned()
        } else {
            level.as_i32().to_string()
        };
        html! {
            <HskBandButton
                key={format!("{}:{}", band.system, band.level)}
                band={band}
                label={label}
                selected={props.selected_bands.contains(&band)}
                on_toggle={props.on_toggle.clone()}
            />
        }
    });
    html! {
        <div class="flex flex-col gap-2">
            if props.mixed {
                <span class={Typography::Caption.class()}>{props.system.label()}</span>
            }
            <div
                role="group"
                aria-label={format!("{} levels", props.system.label())}
                class={FlowStyle::WrappingRow.class()}
            >
                {for bands}
            </div>
        </div>
    }
}

#[function_component(HskPreferencesSelector)]
pub fn hsk_preferences_selector(props: &HskPreferencesSelectorProps) -> Html {
    let mixed = props.standard == 0;
    let visible_systems = HskSystem::ALL
        .into_iter()
        .filter(|system| mixed || system.number() == props.standard);
    html! {
        <div
            data-component="hsk-preferences-selector"
            class="flex flex-col gap-3"
        >
            <div
                role="group"
                aria-label="HSK standard"
                class="inline-flex w-fit flex-wrap gap-1 rounded-xl border border-line bg-raised p-1"
            >
                {for STANDARD_OPTIONS.into_iter().map(|option| html! {
                    <HskStandardButton
                        key={option.number}
                        option={option}
                        selected={props.standard == option.number}
                        on_select={props.on_standard.clone()}
                    />
                })}
            </div>
            {for visible_systems.map(|system| html! {
                <HskSystemBands
                    key={system.number()}
                    system={system}
                    mixed={mixed}
                    selected_bands={props.bands.clone()}
                    on_toggle={props.on_toggle.clone()}
                />
            })}
        </div>
    }
}
