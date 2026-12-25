use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::HskSystem;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

use super::super::config::*;
use super::super::coverage::*;

#[derive(Properties, PartialEq)]
pub struct SetupPanelProps {
    pub config: GameConfig,
    pub catalogue: CatalogueStatus,
    pub coverage: Coverage,
    pub generation_failed: bool,
    pub on_config: Callback<ConfigAction>,
    pub on_start: Callback<MouseEvent>,
    pub on_exit: Callback<MouseEvent>,
    pub on_retry: Callback<MouseEvent>,
}

fn choice_class(selected: bool) -> Classes {
    classes!(format!(
        "grid min-h-10 min-w-10 place-items-center rounded-lg border px-3 text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40 {}",
        if selected {
            "border-accent bg-accent-soft text-ink"
        } else {
            "border-line hover:bg-raised"
        }
    ))
}

#[function_component(SetupPanel)]
pub fn setup_panel(props: &SetupPanelProps) -> Html {
    let config = props.config;
    let ready = matches!(&props.catalogue, CatalogueStatus::Ready(_));
    let can_start = ready && props.coverage.allows(config.source, config.pairs);
    let hsk = match config.source {
        Source::Curated => None,
        Source::Hsk(level) => Some(level),
    };
    let default_level = props.coverage.first_level(HskSystem::Hsk3, config.pairs);
    let sources = [
        (Source::Curated, "All mapped words", IconData::LUCIDE_GRID),
        (
            Source::Hsk(hsk.unwrap_or(default_level)),
            "HSK",
            IconData::LUCIDE_GRADUATION_CAP,
        ),
    ];
    let source_buttons = sources.into_iter().map(|(source, label, icon)| {
        let selected = matches!((source, config.source), (Source::Curated, Source::Curated) | (Source::Hsk(_), Source::Hsk(_)));
        let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Source(source));
        html! {
            <Segment
                class={choice_class(selected)}
                selected={selected}
                on_select={onclick}
            >
                <span class="flex items-center gap-2"><Icon data={icon} width="20px" height="20px" /><>{label}</></span>
            </Segment>
        }
    }).collect::<Html>();
    let hsk_controls = hsk.map(|level| {
        let standards = HskSystem::ALL.into_iter().map(|system| {
            let first = props.coverage.first_level(system, config.pairs);
            let selected = level.system() == system;
            let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Source(Source::Hsk(first)));
            html! {
                <Segment
                    class={choice_class(selected)}
                    selected={selected}
                    on_select={onclick}
                ><>{system.label()}</></Segment>
            }
        }).collect::<Html>();
        let levels = level.system().levels().iter().copied().map(|value| {
            let maximum = props.coverage.maximum(Source::Hsk(value));
            let enabled = ready && maximum >= config.pairs.count();
            let label = value.badge_label();
            let title = if enabled { label.clone() } else if maximum >= 4 {
                format!("{label}: choose a smaller board (up to {maximum} pairs)")
            } else {
                format!("{label}: fewer than four compatible attested pairs")
            };
            let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Source(Source::Hsk(value)));
            html! {
                <Button
                    class={choice_class(value == level)}
                    label={label}
                    title={title}
                    disabled={!enabled}
                    pressed={(value == level).to_string()}
                    on_click={onclick}
                >
                    <>{value.band_label()}</>
                </Button>
            }
        }).collect::<Html>();
        html! {
            <div class="space-y-2">
                <div
                    class="grid grid-cols-2 gap-2"
                    role="group"
                    aria-label="HSK standard"
                >{standards}</div>
                <div
                    class="flex flex-wrap justify-center gap-1"
                    role="group"
                    aria-label="HSK level"
                >{levels}</div>
            </div>
        }
    });
    let pair_buttons = PairCount::ALL.into_iter().map(|value| {
        let count = value.count();
        let available = props.coverage.allows(config.source, value);
        let title = format!("{count} pairs per round");
        let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Pairs(value));
        html! {
            <Button
                class={choice_class(config.pairs == value)}
                label={title.clone()}
                title={title}
                pressed={(config.pairs == value).to_string()}
                disabled={!ready || !available}
                on_click={onclick}
            >
                <>{count}</>
            </Button>
        }
    }).collect::<Html>();
    let round_buttons = RoundLimit::ALL.into_iter().map(|value| {
        let label = value.limit().map_or_else(|| "Endless rounds".to_owned(), |count| format!("{count} rounds"));
        let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Rounds(value));
        html! {
            <Button
                class={choice_class(config.rounds == value)}
                label={label.clone()}
                title={label}
                pressed={(config.rounds == value).to_string()}
                on_click={onclick}
            >
                {match value.limit() {
                    Some(count) => html! { {count} },
                    None => html! {
                        <Icon
                            data={IconData::LUCIDE_INFINITY}
                            width="20px"
                            height="20px"
                        />
                    },
                }}
            </Button>
        }
    }).collect::<Html>();
    let font_buttons = FontSize::ALL.into_iter().map(|value| {
        let title = match value { FontSize::Small => "Small Hanzi", FontSize::Medium => "Medium Hanzi", FontSize::Large => "Large Hanzi" };
        let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Font(value));
        html! {
            <Button
                class={choice_class(config.font == value)}
                label={title}
                title={title}
                pressed={(config.font == value).to_string()}
                on_click={onclick}
            ><>{value.label()}</></Button>
        }
    }).collect::<Html>();
    let toggle_pinyin = props
        .on_config
        .reform(|_: MouseEvent| ConfigAction::TogglePinyin);
    let toggle_audio = props
        .on_config
        .reform(|_: MouseEvent| ConfigAction::ToggleAudio);
    let problem = if props.generation_failed {
        Some("Unable to generate a complete board. Choose another configuration.")
    } else if ready && !can_start {
        Some(
            "Not enough compatible pairs for this configuration. Choose a smaller board or another HSK level.",
        )
    } else {
        None
    };
    html! {
        <section
            class="m-auto w-full max-w-xl space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-6"
            aria-label="Icon Pairs setup"
        >
            <header class="flex items-center gap-3">
                <Icon
                    data={IconData::LUCIDE_GRID}
                    width="24px"
                    height="24px"
                    class="text-accent"
                />
                <h1 class="flex-1 text-xl font-bold">{"Icon Pairs"}</h1>
                <IconButton
                    title="Exit"
                    label="Exit"
                    class={choice_class(false)}
                    on_click={props.on_exit.clone()}
                    icon={IconData::LUCIDE_LOG_OUT}
                    width="20px"
                    height="20px"
                />
            </header>
            <div
                class="grid grid-cols-2 gap-2"
                role="group"
                aria-label="Vocabulary source"
            >{source_buttons}</div>
            {hsk_controls.unwrap_or_default()}
            <div class="space-y-3 border-t border-line pt-3">
                <div
                    class="flex items-center gap-3"
                    role="group"
                    aria-label="Pairs per round"
                >
                    <span
                        class="text-accent"
                        title="Pairs per round"
                    ><Icon data={IconData::LUCIDE_GRID} width="22px" height="22px" /></span>
                    <span class="min-w-20 flex-1 text-sm text-muted">{"Pairs"}</span>
                    <div class="flex flex-wrap justify-end gap-1">{pair_buttons}</div>
                </div>
                <div
                    class="flex items-center gap-3"
                    role="group"
                    aria-label="Rounds"
                >
                    <span
                        class="text-accent"
                        title="Rounds"
                    ><Icon data={IconData::LUCIDE_REPEAT} width="22px" height="22px" /></span>
                    <span class="min-w-20 flex-1 text-sm text-muted">{"Rounds"}</span>
                    <div class="flex flex-wrap justify-end gap-1">{round_buttons}</div>
                </div>
                <div
                    class="flex items-center gap-3"
                    role="group"
                    aria-label="Hanzi size"
                >
                    <span
                        class="text-accent"
                        title="Hanzi size"
                    ><Icon data={IconData::LUCIDE_LANGUAGES} width="22px" height="22px" /></span>
                    <span class="min-w-20 flex-1 text-sm text-muted">{"Hanzi size"}</span>
                    <div class="flex flex-wrap justify-end gap-1">{font_buttons}</div>
                </div>
            </div>
            <div class="space-y-2 border-t border-line pt-3">
                <div
                    class={FlowStyle::ActionRow.class()}
                    role="group"
                    aria-label="Mistake limit"
                >
                    <span class="flex-1 text-sm text-muted">{"Mistakes per pair"}</span>
                    {for MistakeLimit::ALL.into_iter().map(|value| {
                        let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::MistakeLimit(value));
                        let label = value.count().map_or_else(|| "Unlimited".to_owned(), |count| count.to_string());
                        html! {
                            <Button
                                class={choice_class(config.mistake_limit == value)}
                                pressed={(config.mistake_limit == value).to_string()}
                                on_click={onclick}
                            >
                                <>
                                    {label}
                                </>
                            </Button>
                        }
                    })}
                </div>
                <div
                    class={FlowStyle::ActionRow.class()}
                    role="group"
                    aria-label="Mistake behaviour"
                >
                    {for [(Assistance::Hint, "Hint"), (Assistance::Fail, "Fail"), (Assistance::HintThenFail, "Hint then fail")].into_iter().map(|(value, label)| {
                        let onclick = props.on_config.reform(move |_: MouseEvent| ConfigAction::Assistance(value));
                        html! {
                            <Button
                                class={choice_class(config.assistance == value)}
                                pressed={(config.assistance == value).to_string()}
                                disabled={config.mistake_limit == MistakeLimit::Unlimited}
                                on_click={onclick}
                            >
                                <>
                                    {label}
                                </>
                            </Button>
                        }
                    })}
                </div>
            </div>
            <div
                class="flex flex-wrap gap-2 border-t border-line pt-3"
                role="group"
                aria-label="Learning review"
            >
                {for [
                    (config.reveal_failed, ConfigAction::ToggleRevealFailed, "Reveal failed answer", IconData::LUCIDE_BOOK_OPEN),
                    (config.review_failed, ConfigAction::ToggleReviewFailed, "Review failed pairs", IconData::LUCIDE_X),
                    (config.review_assisted, ConfigAction::ToggleReviewAssisted, "Review assisted pairs", IconData::LUCIDE_LIGHTBULB),
                ].into_iter().map(|(enabled, action, label, icon)| {
                    let onclick = props.on_config.reform(move |_: MouseEvent| action);
                    html! {
                        <IconButton
                            class={choice_class(enabled)}
                            label={label}
                            title={label}
                            pressed={enabled.to_string()}
                            on_click={onclick}
                            icon={icon}
                            width="20px"
                            height="20px"
                        />
                    }
                })}
            </div>
            if let CatalogueStatus::Failed(error) = &props.catalogue {
                <div
                    role="alert"
                    class="flex items-center gap-2 rounded-lg border border-line p-2 text-sm text-danger"
                >
                    <span class="flex-1">{error}</span>
                    <IconButton
                        label="Retry dictionary lookup"
                        title="Retry dictionary lookup"
                        class={choice_class(false)}
                        on_click={props.on_retry.clone()}
                        icon={IconData::LUCIDE_REFRESH_CW}
                        width="20px"
                        height="20px"
                    />
                </div>
            } else if let Some(message) = problem {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{message}</p>
            }
            <div class="flex flex-wrap items-center gap-2 border-t border-line pt-3">
                <Button
                    class={choice_class(config.pinyin)}
                    label="Show Pinyin"
                    title="Show Pinyin"
                    pressed={config.pinyin.to_string()}
                    on_click={toggle_pinyin}
                    data={DataAttributes::default().with("data-icon-pairs-pinyin-toggle", "")}
                >{"Show Pinyin"}</Button>
                <Button
                    class={choice_class(config.audio)}
                    label="Play pronunciation on Hanzi click"
                    title="Play pronunciation on Hanzi click"
                    pressed={config.audio.to_string()}
                    on_click={toggle_audio}
                    data={DataAttributes::default().with("data-icon-pairs-audio-toggle", "")}
                >
                    <span class="flex items-center gap-2"><Icon data={IconData::LUCIDE_VOLUME_2} width="20px" height="20px" />{"Audio on click"}</span>
                </Button>
                <IconButton
                    label="Start matching"
                    title="Start matching"
                    class="ml-auto grid h-10 w-14 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40"
                    disabled={!can_start}
                    on_click={props.on_start.clone()}
                    data={DataAttributes::default().with("data-icon-pairs-start", "")}
                    icon={if ready {IconData::LUCIDE_PLAY} else if matches!(&props.catalogue, CatalogueStatus::Loading) {IconData::LUCIDE_REFRESH_CW} else {IconData::LUCIDE_PLAY}}
                    width="22px"
                    height="22px"
                    icon_class={if matches!(&props.catalogue, CatalogueStatus::Loading) {"animate-spin motion-reduce:animate-none"} else {""}}
                />
            </div>
        </section>
    }
}
