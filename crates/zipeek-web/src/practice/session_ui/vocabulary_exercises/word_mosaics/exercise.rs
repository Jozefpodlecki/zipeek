use zipeek_plugin_web::practice::feedback::ContinueExercise;
use super::inspector::MosaicInspector;
use super::tile::MosaicBoard;
use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_core::Word;

use zipeek_plugin_web::practice::{instruction::InstructionIcon, surface::ExerciseSurface};

use zipeek_exercises::vocabulary_round::VocabularyRoundResult;
use zipeek_exercises::word_mosaics::*;

use super::state::MosaicState;

#[derive(Properties, PartialEq)]
pub struct WordMosaicsProps {
    pub words: Vec<Word>,
    pub show_pinyin: bool,
    pub seed: u64,
    pub on_completed: Callback<VocabularyRoundResult>,
}

#[function_component(WordMosaics)]
pub fn word_mosaics(props: &WordMosaicsProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let game = use_reducer_eq(MosaicState::default);
    {
        let game = game.clone();
        use_effect_with((props.seed, props.words.clone()), move |_| {
            game.dispatch(MosaicAction::Reset);
        });
    }
    let tiles = mosaic_tiles(&props.words, props.seed);
    let complete = mosaic_complete(&game.matched, &tiles);
    let on_select = {
        let game = game.clone();
        let tiles = tiles.clone();
        Callback::from(move |index| {
            game.dispatch(MosaicAction::Select {
                index,
                tiles: tiles.clone(),
            })
        })
    };
    let inspected = game.inspected.and_then(|index| tiles.get(index));
    let on_continue = {
        let on_completed = props.on_completed.clone();
        let game = game.clone();
        let words = props.words.clone();
        Callback::from(move |_| {
            if let Some(result) = game.round_result(&words) {
                on_completed.emit(result);
            }
        })
    };

    html! {
        <div
            class="w-full"
            data-exercise="word-mosaics"
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("word-mosaics")}
                instruction="Match each Chinese word with its meaning."
            >
                <p
                    class="sr-only"
                    role="status"
                    aria-live="polite"
                    data-mosaic-progress=""
                    data-matched-count={game.matched.len().to_string()}
                >
                    {format!("{} of {} pairs matched", game.matched.len(), tiles.len() / 2)}
                </p>
                <div class="grid min-w-0 gap-3 md:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                    <MosaicBoard
                        tiles={tiles.clone()}
                        words={props.words.clone()}
                        selected={game.selected}
                        matched={game.matched.clone()}
                        incorrect={game.incorrect.clone()}
                        show_pinyin={props.show_pinyin}
                        hanzi_class={typography.tile()}
                        on_select={on_select}
                    />
                    <MosaicInspector
                        entry={inspected.cloned()}
                        word={inspected.filter(|entry| game.matched.contains(&entry.pair))
                            .and_then(|entry| props.words.get(entry.pair)).cloned()}
                    />
                </div>
                <div
                    class="sr-only"
                    data-mosaic-feedback=""
                    role="status"
                    aria-live="polite"
                >
                    if !game.incorrect.is_empty() {
                        <span class="sr-only">{"Not a match. Try again."}</span>
                    } else if complete {
                        <span>{"All pairs matched."}</span>
                    }
                </div>
                if complete {
                    <ContinueExercise
                        on_continue={on_continue}
                        kind={ContinueExerciseKind::WordMosaics}
                    />
                }
            </ExerciseSurface>
        </div>
    }
}
