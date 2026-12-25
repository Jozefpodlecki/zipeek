use zipeek_plugin_web::practice::review_slot::*;
use zipeek_plugin_web::practice::{feedback::*, instruction::InstructionIcon, surface::ExerciseSurface};
use crate::settings::use_preferences_service;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::ai_narrative::DialogueResponse;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct DialogueResponseProps {
    pub content: DialogueResponse,
    pub show_pinyin: bool,
    pub on_scored: Callback<bool>,
}

#[function_component(DialogueResponseView)]
pub fn dialogue_response(props: &DialogueResponseProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let speech = use_speech_service();
    let selected = use_state(|| None::<usize>);
    let verdict = use_state(|| None::<bool>);
    let audio_error = use_state(|| None::<String>);
    let finished = use_mut_ref(|| false);
    let correct = usize::from(props.content.correct_index);
    let on_play = {
        let speech = speech.clone();
        let text = props.content.speaker_text.clone();
        let audio_error = audio_error.clone();
        Callback::from(move |_: MouseEvent| {
            audio_error.set(
                speech
                    .speak_mandarin(&text)
                    .err()
                    .map(|error| error.to_string()),
            );
        })
    };
    let on_check = {
        let selected = selected.clone();
        let verdict = verdict.clone();
        Callback::from(move |_: MouseEvent| {
            if verdict.is_none() {
                if let Some(index) = *selected {
                    verdict.set(Some(index == correct));
                }
            }
        })
    };
    let on_continue = {
        let verdict = verdict.clone();
        let on_scored = props.on_scored.clone();
        let finished = finished.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(result) = *verdict {
                if !*finished.borrow() {
                    *finished.borrow_mut() = true;
                    on_scored.emit(result);
                }
            }
        })
    };
    let reply = (*selected).and_then(|index| props.content.choices.get(index));
    let on_play_reply = {
        let text = props.content.choices[correct].clone();
        let audio_error = audio_error.clone();
        Callback::from(move |_: MouseEvent| {
            audio_error.set(
                speech
                    .speak_mandarin(&text)
                    .err()
                    .map(|error| error.to_string()),
            );
        })
    };
    html! {
        <div
            class="w-full"
            data-dialogue-response=""
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("dialogue-response")}
                instruction="Complete the chat"
            >
                <div class="flex items-start gap-3">
                    <span class="flex size-10 shrink-0 items-center justify-center rounded-full bg-raised border border-line"><Icon data={IconData::LUCIDE_USER} width="24" height="24" /></span>
                    <div class="min-w-0 rounded-2xl rounded-tl-sm border border-line bg-surface p-3 space-y-1">
                        <div class="flex items-start gap-2">
                            <IconButton
                                title="Play utterance"
                                label="Play utterance"
                                class="shrink-0 text-accent"
                                on_click={on_play}
                                icon={IconData::LUCIDE_VOLUME_2}
                                width="24"
                                height="24"
                            />
                            <p
                                class={classes!(typography.tile(), "break-words")}
                                lang="zh-Hans"
                            >{&props.content.speaker_text}</p>
                        </div>
                        if props.show_pinyin && !props.content.speaker_pinyin.is_empty() {
                            <p
                                class={Typography::BodyMuted.class()}
                                lang="zh-Latn"
                            >{&props.content.speaker_pinyin}</p>
                        }
                    </div>
                </div>
                <div class="flex items-start justify-end gap-3">
                    <div class="min-w-0 rounded-2xl rounded-tr-sm border border-line bg-raised p-3">
                        <p
                            class={classes!(typography.tile(), "break-words")}
                            lang="zh-Hans"
                        >{reply.map(String::as_str).unwrap_or("______")}</p>
                    </div>
                    <span class="flex size-10 shrink-0 items-center justify-center rounded-full bg-raised border border-line"><Icon data={IconData::LUCIDE_USER} width="24" height="24" /></span>
                </div>
                <div
                    role="radiogroup"
                    aria-label="Choose your reply"
                    class="space-y-2"
                >
                    {for props.content.choices.iter().enumerate().map(|(index, text)| {
                        let selected_state = selected.clone();
                        let answered = verdict.is_some();
                        let onclick = Callback::from(move |_: MouseEvent| { if !answered { selected_state.set(Some(index)); } });
                        let style = AnswerState::for_choice(*verdict, *selected == Some(index), index == correct);
                        html! {
                            <button
                                type="button"
                                role="radio"
                                aria-checked={(*selected == Some(index)).to_string()}
                                disabled={answered}
                                class={classes!("flex", "items-center", "gap-3", "w-full", "rounded-xl", "border", "p-3", "text-left", style.class(), typography.tile())}
                                {onclick}
                            >
                                <span
                                    class="shrink-0 rounded-md border border-line px-2 text-sm"
                                    aria-hidden="true"
                                >{index + 1}</span>
                                <span
                                    class="min-w-0 flex-1 break-words"
                                    lang="zh-Hans"
                                >{text}</span>
                                if answered && index == correct { <Icon data={IconData::LUCIDE_CHECK} width="20" height="20" /> }
                                else if answered && *selected == Some(index) { <Icon data={IconData::LUCIDE_X} width="20" height="20" /> }
                            </button>
                        }
                    })}
                </div>
                <ExerciseReviewSlot
                    phase={ReviewPhase::from_reviewed(verdict.is_some())}
                    actions={if verdict.is_some() { Html::default() } else { html! {
                    <ExercisePrimaryAction
                        label="Check answer"
                        on_activate={on_check}
                        disabled={selected.is_none()}
                    />
                } } }
                >
                if let Some(result) = *verdict {
                    <ExerciseReview reserved=true verdict={if result { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} {on_continue}>
                        <div class="flex items-center gap-2">
                            <IconButton
                                title="Play correct reply"
                                label="Play correct reply"
                                on_click={on_play_reply}
                                class="text-accent"
                                icon={IconData::LUCIDE_VOLUME_2}
                                width="20"
                                height="20"
                            />
                            <p lang="zh-Hans">{&props.content.choices[correct]}</p>
                        </div>
                        <p>{&props.content.correct_translation}</p>
                        <p class={Typography::BodyMuted.class()}>{&props.content.explanation}</p>
                    </ExerciseReview>
                }
                </ExerciseReviewSlot>
                if let Some(error) = &*audio_error { <p role="alert" class={Typography::BodyMuted.class()}>{error}</p> }
            </ExerciseSurface>
        </div>
    }
}
