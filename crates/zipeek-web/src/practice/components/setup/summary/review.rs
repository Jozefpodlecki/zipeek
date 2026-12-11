use zipeek_ui::button::Button;
use crate::practice::components::descriptor::descriptor;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::material::SentenceSource;
use zipeek_exercises::practice_draft::{MatchingColumnOrder, PracticeDraft, VocabularySource};

use super::{exercise_label, format_label, vocabulary_label};

#[derive(Properties, Clone, PartialEq)]
pub struct ReviewProps {
    pub draft: PracticeDraft,
    pub variants: Vec<ExerciseVariant>,
    pub matching_pairs: u8,
    pub selection_counts: zipeek_exercises::local_quiz::SelectionCounts,
    pub sentence_source_label: Option<String>,
    pub on_edit_exercises: Callback<MouseEvent>,
}

#[function_component(PracticeSummaryReview)]
pub fn practice_summary_review(props: &ReviewProps) -> Html {
    let selected_exercises: Vec<String> = if props.draft.playlist_exercises().len() > 1 {
        props
            .draft
            .playlist_exercises()
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        props.draft.exercise_ids.iter().cloned().collect()
    };
    html! {
        <div class="grid gap-3 md:grid-cols-2">
            <section class="min-w-0 rounded-xl border border-line bg-raised p-3 sm:p-4" data-practice-summary-configuration="">
                <div class="mb-3 flex items-center gap-2">
                    <h3 class="flex items-center gap-2 font-semibold">
                        <Icon data={IconData::LUCIDE_LAYOUT_GRID} width="18px" height="18px" />
                        {"Exercises"}
                    </h3>
                </div>
                <ul class="space-y-2">
                    {for selected_exercises.into_iter().map(|id| {
                        let formats: Vec<&'static str> = props.variants.iter()
                            .filter(|variant| if id == "matching" { !variant.is_mcq() } else { id == "multiple-choice" && variant.is_mcq() })
                            .map(|variant| format_label(*variant))
                            .collect();
                        let detail = if formats.is_empty() { None } else { Some(formats.join(" · ")) };
                        let is_matching = id == "matching";
                        let reversed = is_matching && props.draft.matching_column_order == MatchingColumnOrder::Reversed;
                        html! {
                            <li key={id.clone()}>
                                <Button on_click={props.on_edit_exercises.clone()} label={format!("Edit {} settings", exercise_label(&id))} class="group flex w-full items-center gap-3 rounded-lg border border-line/60 bg-surface px-3 py-2.5 text-left transition-colors hover:border-brand-action/60 hover:bg-surface/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
                                    <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-raised text-ink">
                                        <Icon data={exercise_icon(&id)} width="18px" height="18px" />
                                    </span>
                                    <span class="min-w-0 flex-1">
                                        <span class="block text-sm font-semibold text-ink">{exercise_label(&id)}</span>
                                        if let Some(detail) = detail {
                                            <span class="mt-0.5 block text-xs text-muted">{detail}</span>
                                        }
                                        <span class="mt-1 flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted">
                                            if is_matching {
                                                <span>{format!("{} pairs", props.matching_pairs)}</span>
                                            }
                                            if id == "multiple-choice" {
                                                <span>{format!("Text: {} options", props.selection_counts.text.values().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "))}</span>
                                                if props.variants.iter().any(|variant| variant.is_mcq() && variant.modalities().1 == zipeek_core::practice::QuizModality::Image) {
                                                    <span>{format!("Image: {} options", props.selection_counts.image.values().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "))}</span>
                                                }
                                                if props.variants.iter().any(|variant| variant.is_mcq() && variant.modalities().1 == zipeek_core::practice::QuizModality::Audio) {
                                                    <span>{format!("Audio: {} options", props.selection_counts.audio.values().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "))}</span>
                                                }
                                            }
                                            if reversed {
                                                <span>{"Reversed columns"}</span>
                                            }
                                            if id == "character-hunt" {
                                                <span>{format!("{} difficulty", props.draft.hunt_difficulty.label())}</span>
                                            }
                                        </span>
                                    </span>
                                    <span class="shrink-0 text-muted transition-colors group-hover:text-brand-action" aria-hidden="true">
                                        <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
                                    </span>
                                </Button>
                            </li>
                        }
                    })}
                </ul>
            </section>
            <section class="min-w-0 rounded-xl border border-line bg-raised p-3 sm:p-4" data-practice-vocabulary-validation="on-launch">
                <h3 class="flex items-center gap-2 font-semibold">
                    <Icon data={IconData::LUCIDE_BOOK_OPEN} width="18px" height="18px" />
                    {"Learning material"}
                </h3>
                if props.draft.accepts_saved_sentences() {
                    <p class="mt-2 text-sm font-medium text-ink" data-practice-summary-sentence-source="">
                        {match &props.draft.sentence_source {
                            SentenceSource::GeneratedFromVocabulary => "AI generated sentences".to_owned(),
                            SentenceSource::AllSaved => "All saved sentences".to_owned(),
                            SentenceSource::PersonalSet(_) => props.sentence_source_label.clone().unwrap_or_else(|| "Unavailable Sentence Set".to_owned()),
                        }}
                    </p>
                }
                if props.draft.requires_vocabulary() {
                <p class="mt-2 text-sm font-medium text-ink">{vocabulary_label(&props.draft.vocabulary)}</p>
                {match &props.draft.vocabulary {
                    VocabularySource::Dictionary(filters) => html! {
                        <div class="mt-2 flex flex-wrap gap-1.5" aria-label="Vocabulary filters">
                            {for filters.categories.iter().map(|category| html! {
                                <span key={category.clone()} class="rounded-full border border-brand-action/50 bg-brand-action/10 px-2 py-1 text-xs text-ink">{category}</span>
                            })}
                            {for filters.hsk.iter().map(|band| html! {
                                <span key={format!("{}-{}", band.system, band.level)} class="rounded-full border border-line bg-surface px-2 py-1 text-xs text-ink">
                                    {format!("HSK {} · {}", band.system, band.level)}
                                </span>
                            })}
                        </div>
                    },
                    VocabularySource::AcquiredSet(id) => html! { <p class="mt-1 text-xs text-muted">{id.to_string()}</p> },
                    VocabularySource::RecallReview => html! {
                        <p class="mt-1 text-xs text-muted">{"Current vocabulary with unresolved recall mistakes. The pool is checked when the session starts."}</p>
                    },
                    VocabularySource::PersonalSet { reference } => html! {
                        <p class="mt-1 text-xs text-muted">{format!("Saved Word Set: {reference}")}</p>
                    },
                }}
                }
                {(props.draft.has_exercise("fill-blank") || props.draft.has_exercise("audio-dictation") || props.draft.has_exercise("sentence-builder") || props.draft.has_exercise("spot-mistake")).then(|| html! {
                    <p class="mt-2 text-xs text-muted" data-practice-authored-note="">
                        {"Some selected exercises use authored examples rather than the vocabulary filters."}
                    </p>
                }).unwrap_or_default()}
            </section>
        </div>
    }
}

fn exercise_icon(id: &str) -> IconData {
    descriptor(id).map_or(IconData::LUCIDE_SETTINGS, |entry| entry.icon)
}
