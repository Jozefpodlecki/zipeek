use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_exercises::province_quest::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

use crate::app::Route;

#[derive(Properties, PartialEq)]
pub struct ProvinceSetupProps {
    pub config: GameConfig,
    pub on_difficulty: Callback<Difficulty>,
    pub on_support: Callback<LearningSupport>,
    pub on_rounds: Callback<RoundLimit>,
    pub on_mistakes: Callback<MistakeAllowance>,
    pub on_start: Callback<MouseEvent>,
    pub error: Option<String>,
    pub loading: bool,
}

fn choice_classes(selected: bool) -> String {
    format!(
        "flex flex-col items-center gap-1 rounded-xl border p-3 text-center transition-colors focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50 {}",
        if selected {
            "border-accent bg-raised"
        } else {
            "border-line hover:border-accent"
        }
    )
}

fn limit_classes(selected: bool) -> String {
    format!(
        "grid size-10 place-items-center rounded-lg border text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50 {}",
        if selected {
            "border-accent bg-raised text-accent"
        } else {
            "border-line hover:border-accent"
        }
    )
}

fn limit_content(count: Option<usize>) -> Html {
    match count {
        Some(value) => html! { {value} },
        None => html! { <Icon data={IconData::LUCIDE_INFINITY} width="19px" height="19px" /> },
    }
}

#[function_component(ProvinceSetup)]
pub fn province_setup(props: &ProvinceSetupProps) -> Html {
    let difficulty_buttons = [
        (Difficulty::Easy, "Easy", "Provinces", IconData::LUCIDE_MAP),
        (Difficulty::Medium, "Medium", "Capitals & outlines", IconData::LUCIDE_MAP_PIN),
        (Difficulty::Hard, "Hard", "Prefectures", IconData::LUCIDE_LAYERS),
    ].into_iter().map(|(difficulty, title, description, icon)| {
        let selected = props.config.difficulty == difficulty;
        let onclick = props.on_difficulty.reform(move |_: MouseEvent| difficulty);
        html! {<Segment key={title} class={classes!(choice_classes(selected))} selected={selected} disabled={props.loading} on_select={onclick}>
            <Icon
                data={icon}
                width="24px"
                height="24px"
                class="text-accent"
            />
            <strong class="text-sm">{title}</strong><span class={Typography::Caption.class()}>{description}</span>
        </Segment>}
    }).collect::<Html>();
    let support_buttons = [
        (LearningSupport::Guided, "Guided", "汉字 · Pīnyīn · EN", IconData::LUCIDE_GRADUATION_CAP),
        (LearningSupport::Reading, "Reading", "Pinyin on demand", IconData::LUCIDE_BOOK_OPEN),
        (LearningSupport::Challenge, "Challenge", "汉字", IconData::LUCIDE_EYE_OFF),
    ].into_iter().map(|(support, title, description, icon)| {
        let selected = props.config.support == support;
        let onclick = props.on_support.reform(move |_: MouseEvent| support);
        html! {<Segment key={title} class={classes!(choice_classes(selected))} selected={selected} disabled={props.loading} on_select={onclick}>
            <Icon
                data={icon}
                width="24px"
                height="24px"
                class="text-accent"
            />
            <strong class="text-sm">{title}</strong><span class={Typography::Caption.class()}>{description}</span>
        </Segment>}
    }).collect::<Html>();
    html! {
        <section
            class="m-auto w-full max-w-3xl space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-6"
            data-game-setup="China Map Challenge"
        >
            <header class="flex items-center gap-3">
                <Icon
                    data={IconData::LUCIDE_MAP}
                    width="26px"
                    height="26px"
                    class="text-accent"
                />
                <h1 class="flex-1 text-xl font-bold sm:text-2xl">{"China Map Challenge"}</h1>
                <Link<Route> to={Route::Games} classes="grid size-10 shrink-0 place-items-center rounded-lg border border-line text-ink focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon
                        data={IconData::LUCIDE_LOG_OUT}
                        width="19px"
                        height="19px"
                    />
                    <span class="sr-only">{"Exit"}</span>
                </Link<Route>>
            </header>
            <fieldset
                class="space-y-2 border-t border-line pt-2"
                data-province-difficulty=""
            >
                <legend class="text-sm text-muted">{"Difficulty"}</legend>
                <div class="grid grid-cols-3 gap-2">{difficulty_buttons}</div>
            </fieldset>
            <fieldset
                class="space-y-2"
                data-province-support=""
            >
                <legend class="text-sm text-muted">{"Learning support"}</legend>
                <div class="grid grid-cols-3 gap-2">{support_buttons}</div>
            </fieldset>
            if let Some(error) = &props.error {
                <p
                    role="alert"
                    class="rounded-lg border border-line p-3 text-sm text-danger"
                >{error}</p>
            }
            <div class="flex flex-wrap items-center gap-3 border-t border-line pt-3">
                <div
                    class="flex flex-wrap items-center gap-1"
                    role="group"
                    aria-label="Number of locations"
                    data-province-rounds=""
                >
                    <span
                        title="Number of locations"
                        class="mr-1 text-muted"
                    ><Icon data={IconData::LUCIDE_TARGET} width="22px" height="22px" /></span>
                    {for [RoundLimit::Five, RoundLimit::Ten, RoundLimit::Twenty, RoundLimit::Endless].into_iter().map(|limit| {
                        let label = limit.count().map_or_else(|| "Endless locations".into(), |count| format!("{count} locations"));
                        html! {
                            <Button
                                label={label.clone()}
                                title={label}
                                pressed={(props.config.rounds == limit).to_string()}
                                class={classes!(limit_classes(props.config.rounds == limit))}
                                disabled={props.loading}
                                on_click={props.on_rounds.reform(move |_: MouseEvent| limit)}
                            >
                                {limit_content(limit.count())}
                            </Button>
                        }
                    })}
                </div>
                <div
                    class="flex flex-wrap items-center gap-1"
                    role="group"
                    aria-label="Allowed mistakes"
                    data-province-mistakes=""
                >
                    <span
                        title="Allowed mistakes"
                        class="mr-1 text-muted"
                    ><Icon data={IconData::LUCIDE_X} width="22px" height="22px" /></span>
                    {for [MistakeAllowance::Zero, MistakeAllowance::One, MistakeAllowance::Two, MistakeAllowance::Unlimited].into_iter().map(|limit| {
                        let label = limit.count().map_or_else(|| "Unlimited mistakes".into(), |count| format!("{count} allowed mistakes"));
                        html! {
                            <Button
                                label={label.clone()}
                                title={label}
                                pressed={(props.config.mistakes == limit).to_string()}
                                class={classes!(limit_classes(props.config.mistakes == limit))}
                                disabled={props.loading}
                                on_click={props.on_mistakes.reform(move |_: MouseEvent| limit)}
                            >
                                {limit_content(limit.count())}
                            </Button>
                        }
                    })}
                </div>
                <IconButton
                    label={if props.loading {"Loading geographic data"} else {"Start"}}
                    title="Start"
                    class="ml-auto grid h-10 w-14 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                    disabled={props.loading}
                    on_click={props.on_start.clone()}
                    data={DataAttributes::default().with("data-province-start", "")}
                    icon={if props.loading {IconData::LUCIDE_REFRESH_CW} else {IconData::LUCIDE_PLAY}}
                    width="21px"
                    height="21px"
                    icon_class={if props.loading {"animate-spin motion-reduce:animate-none"} else {""}}
                />
            </div>
        </section>
    }
}
