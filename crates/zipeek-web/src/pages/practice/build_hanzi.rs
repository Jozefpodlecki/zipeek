use std::{cell::Cell, collections::{HashMap, BTreeSet}, rc::Rc};
use zipeek_core::hanzi_composition::SlotBounds;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::build_hanzi::{Assembly, Puzzle, generate};

use crate::{components::audio::listen_button::ListenButton, hooks::use_word_query_service};
use super::{feedback::{ExerciseReview, ExercisePrimaryAction, FeedbackVerdict}, instruction::InstructionIcon, surface::ExerciseSurface, vocabulary_exercises::load_words};

#[derive(Properties, PartialEq)]
pub(crate) struct BuildHanziExerciseProps {
    pub vocabulary: HashMap<String, String>,
    pub seed: u64,
    pub on_assessed: Callback<bool>,
}

#[function_component(BuildHanziExercise)]
pub(crate) fn build_hanzi_exercise(props: &BuildHanziExerciseProps) -> Html {
    let queries = use_word_query_service();
    let loaded = use_state(|| None::<Result<Option<Puzzle>, String>>);
    let retry = use_state(|| 0u64);
    {
        let loaded = loaded.clone();
        use_effect_with((props.vocabulary.clone(), props.seed, *retry), move |(query, seed, _)| {
            let active = Rc::new(Cell::new(true));
            let live = active.clone();
            let query = query.clone();
            let seed = *seed;
            loaded.set(None);
            spawn_local(async move {
                let result = async {
                    let words = load_words(&queries, &query, false).await?;
                    let characters: BTreeSet<_> = words.iter().flat_map(|word| word.simplified.chars()).collect();
                    let (layouts, distractors) = queries.build_hanzi_catalogue(&characters).await.map_err(|error| error.to_string())?;
                    Ok(generate(&words, &layouts, &distractors, seed))
                }.await;
                if live.get() {
                    loaded.set(Some(result));
                }
            });
            move || active.set(false)
        });
    }
    let on_retry = Callback::from(move |_: MouseEvent| retry.set((*retry).wrapping_add(1)));
    match &*loaded {
        None => html! { <p role="status">{"Loading Hanzi components..."}</p> },
        Some(Err(error)) => html! {
            <div role="alert" class="space-y-3"><p>{error}</p>
                <button type="button" onclick={on_retry} class="min-h-11 rounded-lg border border-line px-4">{"Retry loading vocabulary"}</button>
            </div>
        },
        Some(Ok(None)) => html! { <p role="status">{"No words with supported Hanzi decompositions in this vocabulary source. Skip this exercise or choose another source."}</p> },
        Some(Ok(Some(puzzle))) => html! {
            <AssemblyBoard puzzle={puzzle.clone()} on_assessed={props.on_assessed.clone()} />
        },
    }
}

#[derive(Properties, PartialEq)]
struct AssemblyBoardProps {
    puzzle: Puzzle,
    on_assessed: Callback<bool>,
}

fn slot_style(bounds: SlotBounds) -> String {
    let [x, y, width, height] = bounds.values().map(|value| f32::from(value) / 10.0);
    format!("left:{x}%;top:{y}%;width:{width}%;height:{height}%;font-size:{}cqw", width.min(height) * 0.72)
}

#[function_component(AssemblyBoard)]
fn assembly_board(props: &AssemblyBoardProps) -> Html {
    let state = use_state(Assembly::default);
    let finished = use_mut_ref(|| false);
    let puzzle = &props.puzzle;
    let verdict = state.verdict();
    let on_reset = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            let mut next = (*state).clone();
            next.reset();
            state.set(next);
        })
    };
    let on_check = {
        let state = state.clone();
        let puzzle = puzzle.clone();
        Callback::from(move |_: MouseEvent| {
            let mut next = (*state).clone();
            next.check(&puzzle);
            state.set(next);
        })
    };
    let on_continue = {
        let finished = finished.clone();
        let on_assessed = props.on_assessed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(correct) = verdict {
                if !*finished.borrow() {
                    *finished.borrow_mut() = true;
                    on_assessed.emit(correct);
                }
            }
        })
    };
    let instruction = format!("Build the Hanzi in \"{}\"", puzzle.word.english.as_deref().unwrap_or_default().split(['|', ';']).next().unwrap_or_default().trim());
    html! {
        <div data-exercise="build-hanzi" class="w-full">
            <ExerciseSurface icon={InstructionIcon::Arrange} {instruction}>
                <div class="flex items-center gap-3">
                    <ListenButton hanzi={puzzle.word.simplified.clone()} compact=true />
                    <div><p class="text-accent font-medium" lang="zh-Latn">{&puzzle.word.pinyin}</p>
                        <p class="text-2xl font-semibold" lang="zh-Hans">{puzzle.masked_word()}</p></div>
                </div>
                <div class="mx-auto grid max-w-xl grid-cols-2 items-center gap-3 sm:gap-8">
                    <div class="relative aspect-square overflow-hidden rounded-2xl border-2 border-line bg-surface" style="container-type:inline-size" aria-label="Character assembly board">
                        {for puzzle.decomposition.slots().iter().enumerate().map(|(index, slot)| {
                            let placed = state.selected().get(index).map(|&tile| puzzle.bank[tile]);
                            let active = verdict.is_none() && index == state.selected().len();
                            let on_remove = {
                                let state = state.clone();
                                Callback::from(move |_: MouseEvent| {
                                    let mut next = (*state).clone();
                                    next.remove(index);
                                    state.set(next);
                                })
                            };
                            html! {
                                <button key={index} type="button" style={slot_style(slot.bounds)}
                                    class={classes!("absolute", "flex", "items-center", "justify-center", "border", "border-line", "text-3xl", "sm:text-5xl", "focus-visible:outline", "focus-visible:outline-accent", if active { "border-dashed border-accent bg-accent-soft" } else { "bg-transparent" })}
                                    aria-label={placed.map(|part| format!("Remove component {part} from slot {}", index + 1)).unwrap_or_else(|| format!("Empty slot {}", index + 1))}
                                    disabled={placed.is_none() || verdict.is_some()} onclick={on_remove}>
                                    <span lang="zh-Hans">{placed.map(|part| part.to_string()).unwrap_or_default()}</span>
                                </button>
                            }
                        })}
                    </div>
                    <div class="grid grid-cols-2 gap-2 sm:gap-3" aria-label="Available components">
                        {for puzzle.bank.iter().enumerate().map(|(index, part)| {
                            let used = state.selected().contains(&index);
                            let on_select = {
                                let state = state.clone();
                                let puzzle = puzzle.clone();
                                Callback::from(move |_: MouseEvent| {
                                    let mut next = (*state).clone();
                                    next.select(&puzzle, index);
                                    state.set(next);
                                })
                            };
                            html! {
                                <button key={index} type="button" data-build-hanzi-tile="" class={classes!("aspect-square", "min-h-11", "rounded-xl", "border-2", "border-line", "text-3xl", "sm:text-4xl", "focus-visible:outline", "focus-visible:outline-accent", if used { "bg-raised" } else { "bg-surface hover:bg-accent-soft" })}
                                    aria-label={format!("Component {part}, tile {}", index + 1)} disabled={used || verdict.is_some() || state.ready(puzzle)} onclick={on_select}>
                                    <span lang="zh-Hans">{if used { String::new() } else { part.to_string() }}</span>
                                </button>
                            }
                        })}
                    </div>
                </div>
                if let Some(correct) = verdict {
                    <ExerciseReview verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue}>
                        <p lang="zh-Hans" class="text-2xl">{format!("{} = {}", puzzle.decomposition.parts().map(|part| part.to_string()).collect::<Vec<_>>().join(" + "), puzzle.decomposition.character())}</p>
                        <p>{&puzzle.word.simplified}</p>
                    </ExerciseReview>
                } else {
                    <div class="flex items-center justify-between gap-3">
                        <button type="button" class="min-h-11 rounded-lg border border-line px-4 font-semibold disabled:opacity-40" disabled={state.selected().is_empty()} onclick={on_reset}>{"Reset"}</button>
                        <ExercisePrimaryAction label="Check" disabled={!state.ready(puzzle)} on_activate={on_check} />
                    </div>
                }
            </ExerciseSurface>
        </div>
    }
}
