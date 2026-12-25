use crate::practice::components::descriptor::descriptor;
use crate::practice::components::setup::material::MaterialPreview;
use crate::word_sets::UserWordSet;
use yew::{Callback, Html, MouseEvent, Properties, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_application::practice::*;
use zipeek_core::practice::*;
use zipeek_exercises::local_quiz::SelectionCounts;
use zipeek_exercises::material::*;
use zipeek_exercises::practice_draft::*;
use zipeek_ui::button::Button;

use super::*;

#[derive(Properties, Clone, PartialEq)]
pub struct ReviewProps {
    pub draft: PracticeDraft,
    pub resolution: Option<Result<MaterialResolution, String>>,
    pub variants: Vec<ExerciseVariant>,
    pub matching_pairs: u8,
    pub selection_counts: SelectionCounts,
    pub sentence_source_label: Option<String>,
    pub personal_sets: Result<Vec<UserWordSet>, String>,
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
    let material = MaterialPlan::from_draft(&props.draft).ok();
    let grammar_label = |selection: &GrammarSelection| {
        if selection.all() {
            "All patterns".to_owned()
        } else {
            format!("{} selected patterns", selection.len())
        }
    };
    html! {
        <div class="grid gap-3 md:grid-cols-2">
            <section
                class="min-w-0 rounded-xl border border-line bg-raised p-3 sm:p-4"
                data-practice-summary-configuration=""
            >

                <div class="mb-3 flex items-center gap-2">
                    <h3 class="flex items-center gap-2 font-semibold">
                        <Icon
                            data={IconData::LUCIDE_LAYOUT_GRID}
                            width="18px"
                            height="18px"
                        />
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
                                <Button
                                    on_click={props.on_edit_exercises.clone()}
                                    label={format!("Edit {} settings", exercise_label(&id))}
                                    class="group flex w-full items-center gap-3 rounded-lg border border-line/60 bg-surface px-3 py-2.5 text-left transition-colors hover:border-brand-action/60 hover:bg-surface/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                                >
                                    <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-raised text-ink">
                                        <Icon
                                            data={exercise_icon(&id)}
                                            width="18px"
                                            height="18px"
                                        />
                                    </span>
                                    <span class="min-w-0 flex-1">
                                        <span class="block text-sm font-semibold text-ink">
                                            {exercise_label(&id)}
                                        </span>
                                        if let Some(detail) = detail {
                                            <span class="mt-0.5 block text-xs text-muted">
                                                {detail}
                                            </span>
                                        }
                                        <span class="mt-1 flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted">
                                            if is_matching {
                                                <span>
                                                    {format!("{} pairs", props.matching_pairs)}
                                                </span>
                                            }
                                            if id == "multiple-choice" {
                                                <span>
                                                    {format!("Text: {} options", props.selection_counts.text.values().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "))}
                                                </span>
                                                if props.variants.iter().any(|variant| variant.is_mcq() && variant.modalities().1 == QuizModality::Image) {
                                                    <span>
                                                        {format!("Image: {} options", props.selection_counts.image.values().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "))}
                                                    </span>
                                                }
                                                if props.variants.iter().any(|variant| variant.is_mcq() && variant.modalities().1 == QuizModality::Audio) {
                                                    <span>
                                                        {format!("Audio: {} options", props.selection_counts.audio.values().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "))}
                                                    </span>
                                                }
                                            }
                                            if reversed {
                                                <span>
                                                    {"Reversed columns"}
                                                </span>
                                            }
                                            if id == "character-hunt" {
                                                <span>
                                                    {format!("{} difficulty", props.draft.hunt_difficulty.label())}
                                                </span>
                                            }
                                        </span>
                                    </span>
                                    <span
                                        class="shrink-0 text-muted transition-colors group-hover:text-brand-action"
                                        aria-hidden="true"
                                    >
                                        <Icon
                                            data={IconData::LUCIDE_CHEVRON_RIGHT}
                                            width="18px"
                                            height="18px"
                                        />
                                    </span>
                                </Button>
                            </li>
                        }
                    })}
                </ul>
            </section>
            <section
                class="min-w-0 rounded-xl border border-line bg-raised p-3 sm:p-4"
                data-practice-vocabulary-validation="on-launch"
            >
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h3 class="flex items-center gap-2 font-semibold">
                        <Icon
                            data={IconData::LUCIDE_BOOK_OPEN}
                            width="18px"
                            height="18px"
                        />
                        {"Learning material"}
                    </h3>
                    if props.draft.requires_vocabulary() || (props.draft.has_exercise("sentence-builder") && props.draft.material.builder_sentences.saved().is_some()) {
                        <MaterialPreview
                            resolution={props.resolution.clone()}
                            show_failures={false}
                        />
                    }
                </div>
                if props.draft.accepts_saved_sentences() {
                    <p
                        class="mt-2 text-sm font-medium text-ink"
                        data-practice-summary-sentence-source=""
                    >
                        {match &props.draft.material.sentences {
                            SentenceSource::GeneratedFromVocabulary => "AI-generated sentences from vocabulary".to_owned(),
                            SentenceSource::AllSaved => "All saved sentences".to_owned(),
                            SentenceSource::PersonalSets(ids) => format!("{} selected Sentence Sets", ids.len()),
                            SentenceSource::PersonalSet(_) => props.sentence_source_label.clone().unwrap_or_else(|| "Unavailable Sentence Set".to_owned()),
                        }}
                    </p>
                }
                if props.draft.has_exercise("sentence-builder") {
                    <p
                        class="mt-2 text-sm font-medium text-ink"
                        data-practice-summary-builder-source=""
                    >
                        {match &props.draft.material.builder_sentences {
                            BuilderSentenceSource::GeneratedFromVocabulary => "Sentence Builder: generated from vocabulary".to_owned(),
                            BuilderSentenceSource::BuiltIn => "Sentence Builder: built-in sentences".to_owned(),
                            BuilderSentenceSource::Saved(SentenceSource::AllSaved) => "Sentence Builder: all saved sentences".to_owned(),
                            BuilderSentenceSource::Saved(SentenceSource::PersonalSet(_)) => "Sentence Builder: one Sentence Set".to_owned(),
                            BuilderSentenceSource::Saved(SentenceSource::PersonalSets(ids)) => format!("Sentence Builder: {} selected Sentence Sets", ids.len()),
                            BuilderSentenceSource::Saved(SentenceSource::GeneratedFromVocabulary) => "Sentence Builder: invalid material".to_owned(),
                        }}
                    </p>
                }
                if props.draft.requires_vocabulary() {
                <p class="mt-2 text-sm font-medium text-ink">
                    {vocabulary_label(&props.draft.material.vocabulary)}
                </p>
                {match &props.draft.material.vocabulary {
                    VocabularySource::Dictionary(filters) => html! {
                        <div
                            class="mt-2 flex flex-wrap gap-1.5"
                            aria-label="Vocabulary filters"
                        >
                            {for filters.categories.iter().map(|category| html! {
                                <span
                                    key={category.clone()}
                                    class="rounded-full border border-brand-action/50 bg-brand-action/10 px-2 py-1 text-xs text-ink"
                                >
                                    {category}
                                </span>
                            })}
                            {for filters.hsk.iter().map(|band| html! {
                                <span
                                    key={format!("{}-{}", band.system, band.level)}
                                    class="rounded-full border border-line bg-surface px-2 py-1 text-xs text-ink"
                                >
                                    {format!("HSK {} · {}", band.system, band.level)}
                                </span>
                            })}
                        </div>
                    },
                    VocabularySource::Composed(material) => html! {
                        <div class="mt-2 space-y-2 text-xs text-muted">
                            if material.dictionary.is_some() && material.has_explicit_sources() { <p>{if material.combination == VocabularyCombination::Union { "Include all selected sources (OR)" } else { "Filter selected sources (AND)" }}</p> }
                            if let Some(filters) = &material.dictionary {
                                <div class="flex flex-wrap gap-1.5">
                                    {for filters.hsk.iter().map(|band| html! {
                                        <span class="rounded-full border border-line px-2 py-1">
                                            {format!("HSK {} · {}", band.system, band.level)}
                                        </span>
                                    })}
                                    {for filters.categories.iter().map(|category| html! {
                                        <span class="rounded-full border border-line px-2 py-1">
                                            {category.replace('_', " ")}
                                        </span>
                                    })}
                                    {for filters.parts_of_speech.iter().map(|pos| html! {
                                        <span class="rounded-full border border-line px-2 py-1">
                                            {pos}
                                        </span>
                                    })}
                                </div>
                            }
                            {for material.collections.iter().map(|reference| match reference {
                                VocabularyCollectionRef::Personal(id) => html! {
                                    <span
                                        class="flex items-center gap-1.5"
                                        data-material-summary-collection={format!("personal:{id}")}
                                    >
                                        <Icon
                                            data={IconData::LUCIDE_BOOKMARK}
                                            width="14px"
                                        />
                                        {props.personal_sets.as_ref().ok().and_then(|sets| sets.iter().find(|set| set.id.as_str() == id)).map(|set| set.name.as_str()).unwrap_or("Unavailable Word Set")}
                                    </span>
                                },
                                VocabularyCollectionRef::Acquired(id) => html! {
                                    <span
                                        class="flex items-center gap-1.5"
                                        data-material-summary-collection={format!("acquired:{id}")}
                                    >
                                        <Icon
                                            data={IconData::LUCIDE_GRADUATION_CAP}
                                            width="14px"
                                        />
                                        {"Acquired collection"}
                                    </span>
                                },
                            })}
                        </div>
                    },
                    VocabularySource::AcquiredSet(id) => html! {
                        <p class="mt-1 text-xs text-muted">
                            {id.to_string()}
                        </p>
                    },
                    VocabularySource::RecallReview => html! {
                        <p class="mt-1 text-xs text-muted">
                            {"Current vocabulary with unresolved recall mistakes. The pool is checked when the session starts."}
                        </p>
                    },
                    VocabularySource::PersonalSet { reference } => html! {
                        <p class="mt-1 text-xs text-muted">
                            {format!("Saved Word Set: {reference}")}
                        </p>
                    },
                }}
                }
                if material.as_ref().is_some_and(MaterialPlan::requires_grammar) {
                    <p class="mt-2 text-sm text-ink">
                        {format!("Transformation grammar: {}", grammar_label(&props.draft.material.transformation_grammar))}
                    </p>
                }
                if material.as_ref().is_some_and(MaterialPlan::uses_narrative_grammar) {
                    <p class="mt-2 text-sm text-ink">
                        {format!("Narrative grammar: {}", grammar_label(&props.draft.material.narrative_grammar))}
                    </p>
                }
                if material.as_ref().is_some_and(MaterialPlan::has_authored_content) {
                    <p
                        class="mt-2 text-sm text-muted"
                        data-practice-authored-note=""
                    >
                        {"Built-in authored examples (no vocabulary filters or AI generation)."}
                    </p>
                }
            </section>
        </div>
    }
}

fn exercise_icon(id: &str) -> IconData {
    descriptor(id).map_or(IconData::LUCIDE_SETTINGS, |entry| entry.icon)
}
