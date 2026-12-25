use zipeek_plugin_web::practice::review_slot::*;
use zipeek_plugin_web::contexts::preferences::use_preferences_store;
use zipeek_plugin_web::practice::typography::ExerciseTypography;
use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_core::hanzi_composition::SlotBounds;
use zipeek_exercises::build_hanzi::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use zipeek_plugin_web::practice::{feedback::*, instruction::InstructionIcon, surface::ExerciseSurface};
use zipeek_plugin_web::contexts::hanzi::use_hanzi_repository;
use zipeek_services::hanzi::HanziCatalogue;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use zipeek_plugin_web::speech::ListenButton;

#[derive(Properties, PartialEq)]
pub struct BuildHanziExerciseProps {
    pub options: BuildHanziOptions,
    pub vocabulary: HashMap<String, String>,
    pub seed: u64,
    pub on_assessed: Callback<bool>,
}

#[function_component(BuildHanziExercise)]
pub fn build_hanzi_exercise(props: &BuildHanziExerciseProps) -> Html {
    let queries = use_practice_repository();
    let hanzi = use_hanzi_repository();
    let loaded = use_state(|| None::<Result<Option<Puzzle>, String>>);
    let retry = use_state(|| 0u64);
    {
        let loaded = loaded.clone();
        use_effect_with(
            (props.vocabulary.clone(), props.seed, *retry, props.options),
            move |(query, seed, _, options)| {
                let active = Rc::new(Cell::new(true));
                let live = active.clone();
                let query = query.clone();
                let seed = *seed;
                let options = *options;
                loaded.set(None);
                spawn_local(async move {
                    let result = async {
                        let words = queries.load_words(&query, false, Some(seed)).await.map_err(|error| error.to_string())?;
                        let characters: BTreeSet<_> = words
                            .iter()
                            .flat_map(|word| word.simplified.chars())
                            .collect();
                        let catalogue: HanziCatalogue = hanzi
                            .build_hanzi_catalogue(&characters)
                            .await
                            .map_err(|error| error.to_string())?;
                        Ok(generate_configured(
                            &words,
                            &catalogue.layouts,
                            &catalogue.distractors,
                            seed,
                            options,
                        ))
                    }
                    .await;
                    if live.get() {
                        loaded.set(Some(result));
                    }
                });
                move || active.set(false)
            },
        );
    }
    let on_retry = Callback::from(move |_: MouseEvent| retry.set((*retry).wrapping_add(1)));
    match &*loaded {
        None => html! {
            <p role="status">
                {"Loading Hanzi components..."}
            </p>
        },
        Some(Err(error)) => html! {
            <div
                role="alert"
                class="space-y-3"
            ><p>{error}</p>
                <Button
                    on_click={on_retry}
                    class="min-h-11 rounded-lg border border-line px-4"
                >{"Retry loading vocabulary"}</Button>
            </div>
        },
        Some(Ok(None)) => {
            html! {
                <p role="status">
                    {"No words with supported Hanzi decompositions in this vocabulary source. Skip this exercise or choose another source."}
                </p>
            }
        }
        Some(Ok(Some(puzzle))) => html! {
            <AssemblyBoard
                options={props.options}
                puzzle={puzzle.clone()}
                on_assessed={props.on_assessed.clone()}
            />
        },
    }
}

#[derive(Properties, PartialEq)]
struct AssemblyBoardProps {
    options: BuildHanziOptions,
    puzzle: Puzzle,
    on_assessed: Callback<bool>,
}

fn slot_style(bounds: SlotBounds) -> String {
    let [x, y, width, height] = bounds.values().map(|value| f32::from(value) / 10.0);
    format!(
        "left:{x}%;top:{y}%;width:{width}%;height:{height}%;font-size:{}cqw",
        width.min(height) * 0.72
    )
}

#[function_component(AssemblyBoard)]
fn assembly_board(props: &AssemblyBoardProps) -> Html {
    let typography = ExerciseTypography::from(&use_preferences_store().read());
    let state = use_state(|| Assembly::for_puzzle(&props.puzzle));
    let finished = use_mut_ref(|| false);
    let puzzle = &props.puzzle;
    let verdict = state.verdict();
    let on_reset = {
        let state = state.clone();
        let puzzle = props.puzzle.clone();
        Callback::from(move |_: MouseEvent| {
            let mut next = (*state).clone();
            next.reset_puzzle(&puzzle);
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
    let instruction = if !props.options.show_meaning {
        "Build the missing Hanzi".to_owned()
    } else {
        format!(
            "Build the Hanzi in \"{}\"",
            puzzle
                .word
                .english
                .as_deref()
                .unwrap_or_default()
                .split(['|', ';'])
                .next()
                .unwrap_or_default()
                .trim()
        )
    };
    html! {
        <div
            data-exercise="build-hanzi"
            data-exercise-owner="hanzi"
            class="w-full"
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("build-hanzi")}
                {instruction}
            >
                <div class="space-y-1">
                    <div class="flex flex-wrap items-center gap-3">
                        <p
                            class={classes!("font-semibold", typography.prompt())}
                            lang="zh-Hans"
                        >{puzzle.masked_word()}</p>
                        if props.options.audio { <ListenButton hanzi={puzzle.word.simplified.clone()} compact=true /> }
                    </div>
                    if props.options.show_pinyin { <p class="text-accent font-medium" lang="zh-Latn">{&puzzle.word.pinyin}</p> }
                </div>
                <div class="mx-auto grid max-w-xl grid-cols-2 items-center gap-3 sm:gap-8">
                    <div
                        class="relative aspect-square overflow-hidden rounded-2xl border-2 border-line bg-surface"
                        style="container-type:inline-size"
                        aria-label="Character assembly board"
                    >
                        {for puzzle.decomposition.slots().iter().enumerate().map(|(index, slot)| {
                            let placed = state.tile_at(index).map(|tile| puzzle.bank[tile]);
                            let active = verdict.is_none() && state.active_slot(puzzle) == Some(index);
                            let on_activate_slot = {
                                let state = state.clone();
                                let puzzle = puzzle.clone();
                                Callback::from(move |_: MouseEvent| {
                                    let mut next = (*state).clone();
                                    next.activate(&puzzle, index);
                                    state.set(next);
                                })
                            };
                            html! {
                                <button
                                    key={index}
                                    type="button"
                                    style={slot_style(slot.bounds)}
                                    class={classes!("absolute", "flex", "items-center", "justify-center", "border", "border-line", "text-3xl", "sm:text-5xl", "focus-visible:outline", "focus-visible:outline-accent", if active { "border-dashed border-accent bg-accent-soft" } else { "bg-transparent" })}
                                    aria-label={placed.map(|part| format!("Remove component {part} from slot {}", index + 1)).unwrap_or_else(|| format!("Select empty slot {}", index + 1))}
                                    aria-pressed={active.to_string()}
                                    disabled={verdict.is_some() || puzzle.provided[index].is_some()}
                                    onclick={on_activate_slot}
                                >
                                    <span lang="zh-Hans">{placed.map(|part| part.to_string()).unwrap_or_default()}</span>
                                </button>
                            }
                        })}
                    </div>
                    <div
                        class="grid grid-cols-2 gap-2 sm:gap-3"
                        aria-label="Available components"
                    >
                        {for puzzle.bank.iter().enumerate().filter(|(index, _)| !puzzle.provided.contains(&Some(*index))).map(|(index, part)| {
                            let used = state.selected().contains(&Some(index));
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
                                <Button
                                    key={index}
                                    class={classes!("aspect-square", "min-h-11", "rounded-xl", "border-2", "border-line", "text-3xl", "sm:text-4xl", "focus-visible:outline", "focus-visible:outline-accent", if used { "bg-raised" } else { "bg-surface hover:bg-accent-soft" })}
                                    label={format!("Component {part}, tile {}", index + 1)}
                                    disabled={used || verdict.is_some() || state.ready(puzzle)}
                                    on_click={on_select}
                                    data={DataAttributes::default().with("data-build-hanzi-tile", "")}
                                >
                                    <span lang="zh-Hans">{if used { String::new() } else { part.to_string() }}</span>
                                </Button>
                            }
                        })}
                    </div>
                </div>
                <ExerciseReviewSlot
                    phase={ReviewPhase::from_reviewed(verdict.is_some())}
                    actions={if verdict.is_some() { Html::default() } else { html! { <div class="flex items-center justify-between gap-3">
                        <IconButton
                            title="Reset assembly"
                            label="Reset assembly"
                            class="inline-flex size-11 items-center justify-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                            disabled={state.selected() == puzzle.provided.as_slice()}
                            on_click={on_reset}
                            icon={IconData::LUCIDE_ROTATE_CCW}
                            width="20"
                            height="20"
                        />
                        <IconButton
                            title="Check answer"
                            label="Check answer"
                            class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                            disabled={!state.ready(puzzle)}
                            on_click={on_check}
                            data={DataAttributes::default().with("data-practice-primary-action", "")}
                            icon={IconData::LUCIDE_CHECK}
                            width="20"
                            height="20"
                        />
                    </div> } } }
                >
                if let Some(correct) = verdict {
                    <ExerciseReview reserved=true theme_neutral=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue}>
                        <div class="flex flex-wrap items-center gap-4">
                            <div
                                class="relative size-24 shrink-0 overflow-hidden rounded-lg border border-line bg-surface"
                                style="container-type:inline-size"
                                aria-label="Correct component arrangement"
                            >
                                {for puzzle.decomposition.slots().iter().enumerate().map(|(index, slot)| html! {
                                    <span
                                        key={index}
                                        lang="zh-Hans"
                                        class="absolute flex items-center justify-center border border-line"
                                        style={slot_style(slot.bounds)}
                                    >{slot.glyph.to_string()}</span>
                                })}
                            </div>
                            <div class="min-w-0 space-y-1">
                                <p class={Typography::Caption.class()}>{if correct { "Completed character" } else { "Correct character" }}</p>
                                <p
                                    lang="zh-Hans"
                                    class={classes!("font-semibold", typography.prompt())}
                                >{puzzle.decomposition.character().to_string()}</p>
                                <p
                                    class={typography.tile()}
                                    lang="zh-Hans"
                                >{&puzzle.word.simplified}</p>
                                <p
                                    class={Typography::BodyMuted.class()}
                                    lang="zh-Latn"
                                >{&puzzle.word.pinyin}</p>
                            </div>
                        </div>
                    </ExerciseReview>
                }
                </ExerciseReviewSlot>
            </ExerciseSurface>
        </div>
    }
}

pub fn render(request: &zipeek_plugin_web::practice::ExerciseRenderRequest<'_>) -> Html {
    let zipeek_application::practice::ExerciseConfiguration::BuildHanzi(options) = request.configuration else {
        return html! {
            <p role="alert">
                {"Build Hanzi configuration missing"}
            </p>
        };
    };
    html! {
        <BuildHanziExercise
            key={request.step_id.to_owned()}
            options={*options}
            vocabulary={request.vocabulary.clone()}
            seed={request.seed}
            on_assessed={request.binary_score_callback()}
        />
    }
}
