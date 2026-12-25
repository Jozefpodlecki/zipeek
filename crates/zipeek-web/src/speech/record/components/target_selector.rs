use crate::dictionary::*;
use web_sys::InputEvent;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::input::*;
use zipeek_ui::navigation::Segment;

use crate::speech::record::state::*;

#[derive(Properties, PartialEq)]
pub struct TargetSelectorProps {
    pub state: UseReducerHandle<RecordState>,
    pub on_mode: Callback<TargetMode>,
    pub on_sentence: Callback<InputEvent>,
    pub on_criteria: Callback<LexicalCriteria>,
    pub on_eligibility: Callback<PronunciationEligibility>,
    pub on_random: Callback<MouseEvent>,
}

#[function_component(TargetSelector)]
pub fn target_selector(props: &TargetSelectorProps) -> Html {
    let state = &props.state;
    let busy = state.stage != RecordingStage::Idle || state.playback != Playback::None;
    let include_single = {
        let eligibility = state.eligibility;
        let on_change = props.on_eligibility.clone();
        Callback::from(move |checked: bool| {
            let mut eligibility = eligibility;
            eligibility.include_single_character = checked;
            on_change.emit(eligibility);
        })
    };
    let include_classifiers = {
        let eligibility = state.eligibility;
        let on_change = props.on_eligibility.clone();
        Callback::from(move |checked: bool| {
            let mut eligibility = eligibility;
            eligibility.include_classifier_only = checked;
            on_change.emit(eligibility);
        })
    };
    html! {
        <>
            <div
                class="flex flex-wrap items-center gap-3 border-b border-line"
                role="group"
                aria-label="Recording target"
            >
                {for [(TargetMode::Vocabulary, "Vocabulary", IconData::LUCIDE_BOOK_OPEN), (TargetMode::Sentence, "Sentence", IconData::LUCIDE_FILE_TEXT), (TargetMode::Live, "Live", IconData::LUCIDE_MIC)].into_iter().map(|(mode, label, icon)| {
                    let on_mode = props.on_mode.clone();
                    let selected = state.mode == mode;
                    html! {
                        <Segment
                            key={label}
                            selected={selected}
                            on_select={Callback::from(move |_| on_mode.emit(mode))}
                            class={classes!("inline-flex", "min-h-10", "items-center", "gap-2", "border-b-2", "px-2", "text-sm", if selected { classes!("border-accent", "text-accent", "font-semibold") } else { classes!("border-transparent", "text-muted", "hover:text-ink") })}
                        >
                            <Icon
                                data={icon}
                                width="16px"
                                height="16px"
                            />{label}
                        </Segment>
                    }
                })}
            </div>
            if state.mode == TargetMode::Vocabulary {
                <div
                    data-record-vocabulary-filters=""
                    class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line bg-surface p-2"
                >
                    <LexicalFilterPicker
                        criteria={state.criteria.clone()}
                        on_change={props.on_criteria.clone()}
                        disabled={busy}
                    >
                        <div class="mt-2 space-y-2 border-t border-line pt-2 text-sm">
                            <label class="flex items-center gap-2">
                                <Checkbox
                                    state={CheckState::from(state.eligibility.include_single_character)}
                                    on_change={include_single}
                                    disabled={busy}
                                    data={DataAttributes::default().with("data-record-include-single", "")}
                                />
                                {"Include single-character words"}
                            </label>
                            <label class="flex items-center gap-2">
                                <Checkbox
                                    state={CheckState::from(state.eligibility.include_classifier_only)}
                                    on_change={include_classifiers}
                                    disabled={busy}
                                    data={DataAttributes::default().with("data-record-include-classifier-only", "")}
                                />
                                {"Include classifier-only entries"}
                            </label>
                        </div>
                    </LexicalFilterPicker>
                    <IconButton
                        disabled={busy || state.vocabulary.is_pending()}
                        on_click={props.on_random.clone()}
                        label="Choose another word"
                        title="Choose another word"
                        class="grid size-9 shrink-0 place-items-center rounded-lg bg-brand-action text-white disabled:opacity-40"
                        data={DataAttributes::default().with("data-record-random", "")}
                        icon={IconData::LUCIDE_DICE_5}
                        width="18px"
                        height="18px"
                    />
                </div>
            } else if state.mode == TargetMode::Sentence {
                <TextArea
                    label="Mandarin sentence"
                    rows="2"
                    maxlength="200"
                    placeholder="Enter a Mandarin sentence…"
                    value={state.sentence.clone()}
                    on_input={props.on_sentence.clone()}
                    class="w-full resize-none rounded-xl border border-line bg-surface px-4 py-3 text-xl text-ink"
                    data={DataAttributes::default().with("data-record-sentence", "")}
                />
            }
        </>
    }
}
