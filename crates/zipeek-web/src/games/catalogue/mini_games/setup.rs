use std::rc::Rc;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

use super::vocabulary_picker::VocabularyPicker;
use crate::word_sets::UserWordSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamePhase {
    Setup,
    Playing,
    Results,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameFlowAction {
    Start,
    Finish,
    PlayAgain,
    ChangeSetup,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameFlow {
    pub phase: GamePhase,
}

impl Default for GameFlow {
    fn default() -> Self {
        Self {
            phase: GamePhase::Setup,
        }
    }
}

impl Reducible for GameFlow {
    type Action = GameFlowAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let next = match (self.phase, action) {
            (GamePhase::Setup, GameFlowAction::Start)
            | (GamePhase::Results, GameFlowAction::PlayAgain) => GamePhase::Playing,
            (GamePhase::Playing, GameFlowAction::Finish) => GamePhase::Results,
            (_, GameFlowAction::ChangeSetup) => GamePhase::Setup,
            (phase, _) => phase,
        };
        Rc::new(Self { phase: next })
    }
}

#[derive(Properties, PartialEq)]
pub struct GameSetupProps {
    pub title: &'static str,
    pub description: &'static str,
    pub path: &'static str,
    pub sets: Vec<UserWordSet>,
    pub source: String,
    pub available: usize,
    pub on_start: Callback<MouseEvent>,
}

#[function_component(GameSetup)]
pub fn game_setup(props: &GameSetupProps) -> Html {
    html! {
        <section
            data-game-setup={props.title}
            class="mx-auto flex w-full max-w-3xl flex-col gap-6 rounded-2xl border border-line bg-surface p-5 sm:p-8"
        >
            <header class="space-y-2">
                <p class="text-sm font-semibold text-accent">{"Ready to play?"}</p>
                <h1 class={Typography::PageTitle.class()}>{props.title}</h1>
                <p class="leading-relaxed text-muted">{props.description}</p>
            </header>
            <div class="space-y-3">
                <h2 class={Typography::SectionTitle.class()}>{"Choose vocabulary"}</h2>
                <VocabularyPicker
                    path={props.path}
                    sets={props.sets.clone()}
                />
                <p
                    data-game-source=""
                    class={Typography::BodyMuted.class()}
                >{props.source.clone()}</p>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl bg-raised p-4">
                <span
                    data-game-available=""
                    class={Typography::BodyMuted.class()}
                >{format!("{} available rounds", props.available)}</span>
                <Button
                    class="min-h-12 rounded-xl bg-brand-action px-6 font-semibold text-white disabled:cursor-theme-disabled disabled:opacity-40"
                    disabled={props.available == 0}
                    on_click={props.on_start.clone()}
                    data={DataAttributes::default().with("data-game-start", "")}
                >{"Start game"}</Button>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct SimpleGameSetupProps {
    pub title: &'static str,
    pub description: &'static str,
    pub rounds: usize,
    pub on_start: Callback<MouseEvent>,
}

#[function_component(SimpleGameSetup)]
pub fn simple_game_setup(props: &SimpleGameSetupProps) -> Html {
    html! {
        <section
            data-game-setup={props.title}
            class="mx-auto flex w-full max-w-3xl flex-col gap-5 rounded-2xl border border-line bg-surface p-6 sm:p-8"
        >
            <p class="text-sm font-semibold text-accent">{"Learn through play"}</p>
            <h1 class={Typography::PageTitle.class()}>{props.title}</h1>
            <p class="leading-relaxed text-muted">{props.description}</p>
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-raised p-4">
                <span class={Typography::BodyMuted.class()}>{format!("{} authored rounds", props.rounds)}</span>
                <Button
                    class="min-h-12 rounded-xl bg-brand-action px-6 font-semibold text-white"
                    on_click={props.on_start.clone()}
                    data={DataAttributes::default().with("data-game-start", "")}
                >{"Start game"}</Button>
            </div>
        </section>
    }
}
