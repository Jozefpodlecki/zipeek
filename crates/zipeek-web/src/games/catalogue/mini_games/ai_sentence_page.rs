use crate::games::recording::use_game_recording;
use crate::platform::ai::use_ai_runtime;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::mini_games::generated_sentence::*;
use zipeek_pedagogy::learning::recorded_games::RecordedGameDetails;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

use super::{ai_content, setup::GameSetup, vocabulary::*};

#[derive(Clone, Debug, PartialEq)]
struct GameController(GeneratedSentenceState);

impl Reducible for GameController {
    type Action = GeneratedSentenceAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut game = self.0.clone();
        game.apply(action);
        Rc::new(Self(game))
    }
}

#[derive(Clone, Debug, PartialEq)]
enum SentenceView {
    Setup,
    Generating,
    Failed(String),
    Playing(GeneratedSentenceState),
}

#[derive(Properties, PartialEq)]
struct SentencePlayProps {
    initial: GeneratedSentenceState,
    on_setup: Callback<MouseEvent>,
}

#[function_component(SentencePlay)]
fn sentence_play(props: &SentencePlayProps) -> Html {
    let initial = props.initial.clone();
    let state = use_reducer(move || GameController(initial));
    let recording = use_game_recording(
        true,
        state
            .0
            .complete()
            .then(|| RecordedGameDetails::SentenceRelay {
                sentences: state
                    .0
                    .rounds
                    .iter()
                    .map(|round| {
                        round
                            .order
                            .iter()
                            .map(|index| round.tokens[*index].as_str())
                            .collect::<String>()
                    })
                    .collect(),
                mistakes: state.0.mistakes,
            }),
    );
    let on_action = {
        let state = state.clone();
        Callback::from(move |action: GeneratedSentenceAction| state.dispatch(action))
    };
    let on_undo = on_action.reform(|_: MouseEvent| GeneratedSentenceAction::Undo);
    let on_clear = on_action.reform(|_: MouseEvent| GeneratedSentenceAction::Clear);
    let on_check = on_action.reform(|_: MouseEvent| GeneratedSentenceAction::Check);
    let on_restart = on_action.reform(|_: MouseEvent| GeneratedSentenceAction::Restart);
    html! {
        <section
            data-ai-sentence-game=""
            class="mx-auto flex w-full max-w-3xl flex-col gap-5 rounded-2xl border border-line bg-surface p-5 sm:p-8"
        >
            {recording}
            <PageHeader title="Sentence Relay">
                <Button
                    variant={ButtonVariant::PaddedCompactOutline}
                    on_click={props.on_setup.clone()}
                >{"Change setup"}</Button>
            </PageHeader>
            <p
                role="status"
                data-game-progress=""
                class={Typography::BodyMuted.class()}
            >{format!("{} / {} sentences | {} mistakes", state.0.step, state.0.rounds.len(), state.0.mistakes)}</p>
            <progress
                class="w-full accent-blue-500"
                value={state.0.step.to_string()}
                max={state.0.rounds.len().to_string()}
            />
            if state.0.complete() {
                <div
                    data-game-complete=""
                    class="space-y-4 text-center"
                >
                    <h2 class="text-xl font-bold">{"Session complete"}</h2>
                    <Button
                        class="rounded-lg bg-brand-action px-5 py-3 text-white"
                        on_click={on_restart}
                    >{"Play again"}</Button>
                </div>
            } else if let Some(question) = state.0.current() {
                <p class={Typography::BodyMuted.class()}>{"Arrange the Chinese words to match:"}</p>
                <h2 class={Typography::Subheading.class()}>{question.english.clone()}</h2>
                <div
                    class="flex min-h-16 flex-wrap gap-2 rounded-lg border border-line bg-raised p-3"
                    aria-label="Your sentence"
                >
                    {for state.0.selected.iter().map(|&index| {
                        let on_remove = on_action.reform(move |_: MouseEvent| GeneratedSentenceAction::Remove(index));
                        html! {
                            <Button
                                key={index}
                                on_click={on_remove}
                                class="rounded-lg bg-brand-action px-4 py-2 text-white"
                            >
                                <>
                                    {question.tokens[index].clone()}
                                </>
                            </Button>
                        }
                    })}
                </div>
                <div
                    class={FlowStyle::WrappingRow.class()}
                    aria-label="Available words"
                >
                    {for question.tokens.iter().enumerate().map(|(index, token)| {
                        let onclick = on_action.reform(move |_: MouseEvent| GeneratedSentenceAction::Select(index));
                        html! {
                            <Button
                                key={index}
                                disabled={state.0.selected.contains(&index)}
                                on_click={onclick}
                                class="min-h-12 rounded-lg border border-line bg-raised px-4 text-lg disabled:opacity-30"
                                data={DataAttributes::default().with("data-sentence-tile", index.to_string())}
                            >
                                <>
                                    {token.clone()}
                                </>
                            </Button>
                        }
                    })}
                </div>
                if state.0.rejected { <p role="status" class="text-sm text-amber-400">{"Not quite. Edit your sentence and try again."}</p> }
                <div class={FlowStyle::WrappingRow.class()}>
                    <Button
                        variant={ButtonVariant::PaddedOutline}
                        on_click={on_undo}
                    >{"Undo"}</Button>
                    <Button
                        variant={ButtonVariant::PaddedOutline}
                        on_click={on_clear}
                    >{"Clear"}</Button>
                    <Button
                        class="rounded-lg bg-brand-action px-4 py-3 text-white disabled:opacity-40"
                        disabled={state.0.selected.len() != question.tokens.len() || state.0.rejected}
                        on_click={on_check}
                        data={DataAttributes::default().with("data-sentence-check", "")}
                    >{"Check sentence"}</Button>
                </div>
            }
        </section>
    }
}

#[function_component(SentenceRelayPage)]
pub fn sentence_page() -> Html {
    let (vocabulary, sets) = use_game_vocabulary();
    let view = use_state(|| SentenceView::Setup);
    let request = use_mut_ref(|| 0_u64);
    let source = vocabulary.label();
    let source_key = match &vocabulary {
        GameVocabulary::Ready(data) => format!("{:?}", data.source),
        _ => source.clone(),
    };
    let words = match &vocabulary {
        GameVocabulary::Starter => Some(Vec::new()),
        GameVocabulary::Ready(data) => data.result.as_ref().ok().map(|entries| {
            entries
                .iter()
                .map(|word| word.simplified.clone())
                .collect::<Vec<_>>()
        }),
        _ => None,
    };
    {
        let request = request.clone();
        let view = view.clone();
        use_effect_with(source_key, move |_| {
            {
                let mut ticket = request.borrow_mut();
                *ticket = ticket.wrapping_add(1);
            }
            view.set(SentenceView::Setup);
            move || {
                let mut ticket = request.borrow_mut();
                *ticket = ticket.wrapping_add(1);
            }
        });
    }
    let on_start = {
        let ai_client = use_ai_runtime();
        let view = view.clone();
        let request = request.clone();
        let source = source.clone();
        let words = words.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(words) = words.clone() else { return };
            *request.borrow_mut() += 1;
            let ticket = *request.borrow();
            view.set(SentenceView::Generating);
            let view = view.clone();
            let request = request.clone();
            let source = source.clone();
            let ai_client = ai_client.clone();
            spawn_local(async move {
                let result = ai_content::generate_sentences(&ai_client, &source, &words)
                    .await
                    .and_then(|rounds: Vec<GeneratedSentence>| {
                        GeneratedSentenceState::new(rounds).map_err(str::to_owned)
                    });
                if *request.borrow() == ticket {
                    view.set(match result {
                        Ok(game) => SentenceView::Playing(game),
                        Err(error) => SentenceView::Failed(error),
                    });
                }
            });
        })
    };
    let on_setup = {
        let view = view.clone();
        let request = request.clone();
        Callback::from(move |_: MouseEvent| {
            *request.borrow_mut() += 1;
            view.set(SentenceView::Setup);
        })
    };
    html! {
        <div class="mx-auto w-full max-w-3xl px-4 py-8">
            if let SentenceView::Playing(game) = &*view {
                <SentencePlay
                    key={source.clone()}
                    initial={game.clone()}
                    on_setup={on_setup}
                />
            } else {
                <GameSetup
                    title="Sentence Relay"
                    description="Generate new Chinese sentences with your configured AI model. Arrange each sentence in the correct order."
                    path="/games/sentence-relay"
                    sets={sets}
                    source={source}
                    available={if words.is_some() && !matches!(&*view, SentenceView::Generating) {4} else {0}}
                    on_start={on_start}
                />
                if let SentenceView::Generating = &*view { <p role="status" class="mt-4 text-center">{"Generating four Mandarin sentences..."}</p> }
                if let SentenceView::Failed(error) = &*view { <p role="alert" class="mt-4 rounded-lg border border-red-500 p-4">{error.clone()}</p> }
                <VocabularyFallback state={vocabulary} />
            }
        </div>
    }
}
