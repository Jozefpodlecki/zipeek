use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::mini_games::market::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::layout::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MarketSetupProps {
    pub difficulty: MarketDifficulty,
    pub support: MarketSupport,
    pub on_support: Callback<MarketSupport>,
    pub on_difficulty: Callback<MarketDifficulty>,
    pub on_start: Callback<MouseEvent>,
    pub error: Option<String>,
}

fn setup_option_classes(selected: bool, tall: bool) -> String {
    let height = if tall { "min-h-24" } else { "min-h-20" };
    let selection = if selected {
        "border-accent bg-raised"
    } else {
        "border-line hover:border-accent"
    };
    format!(
        "{height} rounded-xl border px-4 py-3 text-left transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent {selection}"
    )
}

#[function_component(MarketSetup)]
pub fn market_setup(props: &MarketSetupProps) -> Html {
    html! {
        <section
            data-game-setup="Market Bargain"
            class="space-y-6 rounded-2xl border border-line bg-surface p-5 sm:p-8"
        >
            <header class="space-y-2">
                <p class="text-sm font-semibold text-accent">{"Learn through play"}</p>
                <h1 class={Typography::PageTitle.class()}>{"Market Bargain"}</h1>
                <p class="text-muted">{"Listen to Mandarin prices and choose the matching amount."}</p>
            </header>
            <fieldset class="space-y-3">
                <legend class="text-lg font-semibold">{"Price difficulty"}</legend>
                <ResponsiveGrid style={GridStyle::ThreeColumns}>
                    {for [MarketDifficulty::Easy, MarketDifficulty::Medium, MarketDifficulty::Hard].into_iter().map(|difficulty| {
                        let selected = props.difficulty == difficulty;
                        let onclick = props.on_difficulty.reform(move |_: MouseEvent| difficulty);
                        let button_classes = setup_option_classes(selected, false);
                        let (title, example) = match difficulty {
                            MarketDifficulty::Easy => ("Easy", "¥25.00"),
                            MarketDifficulty::Medium => ("Medium", "¥0.50 / ¥25.30"),
                            MarketDifficulty::Hard => ("Hard", "¥0.25 / ¥25.34"),
                        };
                        html! {
                            <Segment
                                key={title}
                                selected={selected}
                                on_select={onclick}
                                class={classes!(button_classes)}
                                data={DataAttributes::default().with("data-market-difficulty", title.to_lowercase())}
                            >
                                <span class="block font-semibold">{title}</span>
                                <span class="block text-sm text-muted">{example}</span>
                            </Segment>
                        }
                    })}
                </ResponsiveGrid>
            </fieldset>
            <fieldset class="space-y-3">
                <legend class="text-lg font-semibold">{"Learning support"}</legend>
                <p class={Typography::BodyMuted.class()}>{"Choose how much reading help you want. Price difficulty stays independent."}</p>
                <ResponsiveGrid style={GridStyle::ThreeColumns}>
                    {for [MarketSupport::Guided, MarketSupport::Reading, MarketSupport::Listening].into_iter().map(|support| {
                        let selected = props.support == support;
                        let onclick = props.on_support.reform(move |_: MouseEvent| support);
                        let (key, description) = match support {
                            MarketSupport::Guided => ("guided", "Hanzi and Pinyin always visible"),
                            MarketSupport::Reading => ("reading", "Hanzi visible; reveal Pinyin"),
                            MarketSupport::Listening => ("listening", "Audio first; reveal text if needed"),
                        };
                        let support_classes = setup_option_classes(selected, true);
                        html! {
                            <Segment
                                key={key}
                                selected={selected}
                                on_select={onclick}
                                class={classes!(support_classes)}
                                data={DataAttributes::default().with("data-market-support", key)}
                            >
                                <span class="block font-semibold">{support.label()}</span>
                                <span class="mt-1 block text-sm text-muted">{description}</span>
                            </Segment>
                        }
                    })}
                </ResponsiveGrid>
            </fieldset>
            <div class="flex flex-wrap items-center gap-3 rounded-xl border border-line bg-raised px-4 py-3 text-sm">
                <span class={Typography::Heading.class()}>{"Price vocabulary"}</span>
                <span>{"块 kuài · yuan"}</span>
                <span>{"毛 máo · jiao (0.1 yuan)"}</span>
                <span>{"分 fēn · fen (0.01 yuan)"}</span>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl bg-raised p-4">
                <span class={Typography::BodyMuted.class()}>{format!("{ROUND_COUNT} new random prices per game")}</span>
                <Button
                    on_click={props.on_start.clone()}
                    class="min-h-11 rounded-xl bg-brand-action px-6 font-semibold text-white"
                    data={DataAttributes::default().with("data-game-start", "")}
                >
                    {"Start game"}
                </Button>
            </div>
            if let Some(error) = &props.error {
                <p
                    role="alert"
                    class="text-sm text-rose-400"
                >{error}</p>
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct MarketPricePromptProps {
    pub hanzi: String,
    pub pinyin: String,
    pub support: MarketSupport,
    pub revealed: bool,
    pub on_listen: Callback<MouseEvent>,
    pub on_reveal: Callback<MouseEvent>,
}

#[function_component(MarketPricePrompt)]
pub fn market_price_prompt(props: &MarketPricePromptProps) -> Html {
    let show_hanzi = props.support.show_hanzi(props.revealed);
    let show_pinyin = props.support.show_pinyin(props.revealed);
    html! {
        <section
            data-market-price-prompt=""
            class="flex flex-col items-center justify-center gap-4 rounded-xl border border-line bg-raised p-5 sm:flex-row"
        >
            <IconButton
                on_click={props.on_listen.clone()}
                label="Listen to price again"
                title="Listen to price again"
                class="inline-flex size-12 shrink-0 items-center justify-center rounded-xl bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                data={DataAttributes::default().with("data-market-listen", "")}
                icon={IconData::LUCIDE_VOLUME_2}
                width="24"
                height="24"
            />
            <div class="min-w-0 flex-1 space-y-2 text-center sm:text-left">
                if show_hanzi {
                    <p
                        data-market-hanzi=""
                        class="text-2xl font-semibold tracking-wide sm:text-3xl"
                    >{props.hanzi.clone()}</p>
                } else {
                    <p
                        data-market-hidden=""
                        class={Typography::BodyMuted.class()}
                    >{"Listen and choose the amount"}</p>
                }
                if show_pinyin {
                    <p
                        data-market-pinyin=""
                        class="text-base text-muted"
                    >{props.pinyin.clone()}</p>
                }
                if !props.revealed && props.support != MarketSupport::Guided {
                    <Button
                        on_click={props.on_reveal.clone()}
                        class="rounded-lg border border-line px-3 py-2 text-sm text-accent hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-market-reveal", "")}
                    >
                        {"Reveal help"}
                    </Button>
                }
            </div>
        </section>
    }
}
