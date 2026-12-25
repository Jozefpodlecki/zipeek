use zipeek_plugin_web::practice::review_slot::*;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_core::sentence_tiles::TileMove;
use zipeek_exercises::phrase_builder::*;
use zipeek_pedagogy::learning::assessment::*;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

use crate::practice::session_ui::sentence_presentation::*;
use crate::translation::*;

use zipeek_plugin_web::practice::{feedback::*, instruction::InstructionIcon, surface::ExerciseSurface};

#[derive(Properties, PartialEq)]
pub struct PhrasePracticeProps {
    pub content: PhraseChallenge,
    pub seed: u64,
    pub on_assessed: Callback<ExerciseAssessment>,
}

#[derive(PartialEq)]
struct PhraseRound {
    challenge: Rc<PhraseChallenge>,
    words: Rc<Vec<String>>,
    pinyin: Rc<Vec<String>>,
    state: PhraseState,
}

enum Action {
    Move(TileMove),
    Clear,
    Hint,
    Check,
}

impl PhraseRound {
    fn new(challenge: PhraseChallenge, seed: u64) -> Self {
        let (words, readings): (Vec<_>, Vec<_>) = challenge.bank(seed).into_iter().unzip();
        let pinyin = if challenge.options.show_pinyin {
            readings
                .into_iter()
                .map(Option::unwrap_or_default)
                .collect()
        } else {
            Vec::new()
        };
        Self {
            challenge: Rc::new(challenge),
            words: Rc::new(words),
            pinyin: Rc::new(pinyin),
            state: PhraseState::default(),
        }
    }

    fn slots(&self) -> Option<usize> {
        (self.challenge.options.layout != PhraseLayout::FreeForm)
            .then(|| self.challenge.answer_len())
    }

    fn can_check(&self) -> bool {
        !self.state.selected().is_empty()
            && self
                .slots()
                .is_none_or(|count| self.state.selected().len() == count)
    }

    fn assessment(&self) -> Option<ExerciseAssessment> {
        let correct = self.state.verdict()?;
        let mut assessment = ExerciseAssessment::binary(correct);
        assessment.hints = self.state.hint_count();
        assessment.assisted = self.challenge.options.assisted()
            || self.pinyin.iter().any(|reading| !reading.is_empty())
            || assessment.hints > 0;
        let evidence_verdict = if correct && assessment.assisted {
            ExerciseVerdict::PartiallyCorrect
        } else {
            assessment.verdict
        };
        assessment.item_evidence.push(AssessmentEvidence {
            capability: AssessmentCapability::LexicalCombination,
            target: self.challenge.draft.phrase.clone(),
            item: None,
            recognition_validated: false,
            verdict: evidence_verdict,
            attempts: 1,
            mistakes: assessment.mistakes,
            hints: assessment.hints,
            assisted: assessment.assisted,
        });
        Some(assessment)
    }
}

impl Reducible for PhraseRound {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        if self.state.verdict().is_some() {
            return self;
        }
        let mut state = self.state.clone();
        match action {
            Action::Move(movement) => state.move_tile(movement, self.words.len(), self.slots()),
            Action::Clear => state.clear(),
            Action::Hint => state.reveal_hint(&self.challenge, &self.words),
            Action::Check => state.check(&self.challenge, &self.words),
        }
        if state == self.state {
            return self;
        }
        Rc::new(Self {
            challenge: self.challenge.clone(),
            words: self.words.clone(),
            pinyin: self.pinyin.clone(),
            state,
        })
    }
}

#[function_component(PhrasePractice)]
pub fn phrase_practice(props: &PhrasePracticeProps) -> Html {
    let state = use_reducer_eq(|| PhraseRound::new(props.content.clone(), props.seed));
    let dispatch = {
        let state = state.clone();
        Callback::from(move |action| state.dispatch(action))
    };
    let add = dispatch.reform(|index| Action::Move(TileMove::Add(index)));
    let remove = dispatch.reform(|index| Action::Move(TileMove::Remove(index)));
    let reorder = dispatch.reform(|(tile, target)| Action::Move(TileMove::Before { tile, target }));
    let end = dispatch.reform(|index| Action::Move(TileMove::End(index)));
    let clear = dispatch.reform(|_: MouseEvent| Action::Clear);
    let check = dispatch.reform(|_: MouseEvent| Action::Check);
    let hint = dispatch.reform(|_: MouseEvent| Action::Hint);
    let on_continue = {
        let state = state.clone();
        let on_assessed = props.on_assessed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(assessment) = state.assessment() {
                on_assessed.emit(assessment);
            }
        })
    };
    let challenge = &state.challenge;
    let verdict = state.state.verdict();
    let selected = state.state.selected();
    let order = (0..state.words.len()).collect::<Vec<_>>();
    html! {
        <div data-phrase-builder="">
            <ExerciseSurface icon={InstructionIcon::Exercise("phrase-builder")} instruction="Build the phrase" embedded=true>
                <div class="space-y-2 rounded-xl border border-line p-4 text-center">
                    if challenge.options.show_target {
                        <p
                            lang="zh-Hans"
                            class="text-2xl font-semibold text-accent"
                            data-phrase-target=""
                        >{&challenge.target}</p>
                    }
                    <p
                        class={Typography::Subheading.class()}
                        data-phrase-cue=""
                    >{&challenge.draft.meaning}</p>
                </div>
                <SentenceWordBank
                    words={state.words.as_ref().clone()}
                    pinyin={state.pinyin.as_ref().clone()}
                    order={order}
                    selected={selected.to_vec()}
                    answer_slots={state.slots()}
                    group_starts={challenge.group_starts()}
                    disabled={verdict.is_some()}
                    target_language="zh"
                    exercise_sizing=true
                    presentation={WordBankPresentation::Compact}
                    on_add={add}
                    on_remove={remove}
                    on_reorder={reorder}
                    on_move_to_end={end}
                />
                <ExerciseReviewSlot
                    phase={ReviewPhase::from_reviewed(verdict.is_some())}
                    notice={state.state.hint().map(|hint| html! {
                        <p
                            role="status"
                            class="text-sm text-accent"
                            data-phrase-hint=""
                        >
                            {format!("Tile {}: {}", hint.position + 1, hint.text)}
                        </p>
                    })}
                    actions={html! { <div class="flex flex-wrap items-center justify-end gap-3">
                        if challenge.options.enable_hint {
                            <IconButton
                                class="inline-flex size-11 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                                label="Reveal next tile"
                                title="Reveal next tile"
                                disabled={state.state.hint().is_some()}
                                on_click={hint}
                                icon={IconData::LUCIDE_LIGHTBULB}
                                width="20"
                                height="20"
                            />
                        }
                        <SentenceActions
                            kind={SentenceActionKind::Builder}
                            reset={Some(clear)}
                            check={Some(check)}
                            has_selection={!selected.is_empty()}
                            can_check={state.can_check()}
                        />
                    </div> }}
                >
                    if let Some(correct) = verdict {
                        <ExerciseReview reserved=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue}>
                            <p
                                class={Typography::Subheading.class()}
                                lang="zh-Hans"
                                data-phrase-reference=""
                            >{&challenge.draft.phrase}</p>
                            if let Some(reading) = challenge.answer_reading() {
                                <p
                                    lang="zh-Latn"
                                    class={Typography::BodyMuted.class()}
                                >{reading}</p>
                            }
                            <p>{&challenge.draft.meaning}</p>
                        </ExerciseReview>
                    }
                </ExerciseReviewSlot>
            </ExerciseSurface>
        </div>
    }
}
