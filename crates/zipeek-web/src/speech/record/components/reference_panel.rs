use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

use super::waveform::*;
use crate::dictionary::ReadingGlyph;
use crate::speech::record::controller::ReferenceStatus;
use crate::speech::record::state::Playback;
use crate::speech::record::state::RecordState;
use crate::speech::record::state::RecordingStage;
use crate::speech::record::state::*;

#[derive(Properties, PartialEq)]
pub struct ReferencePanelProps {
    pub state: UseReducerHandle<RecordState>,
    pub waveform: Vec<f32>,
    pub status: ReferenceStatus,
    pub readings: Vec<ReadingGlyph>,
    pub on_play: Callback<MouseEvent>,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(ReferencePanel)]
pub fn reference_panel(props: &ReferencePanelProps) -> Html {
    let state = &props.state;
    let active = state.playback.is_reference();
    let playback = if active && props.status == ReferenceStatus::Ready {
        state.playback.handle()
    } else {
        None
    };
    let progress = use_playback_progress(playback);
    let on_seek = playback.map(|handle| {
        Callback::from(move |fraction: f64| {
            handle.seek(fraction);
        })
    });
    let render_text = |text: &str, class: &'static str| {
        let characters: Vec<char> = text.chars().collect();
        let highlighted = if active {
            (characters.len() as f64 * progress).ceil() as usize
        } else {
            0
        };
        let aligned = props.readings.len() == characters.len()
            && props
                .readings
                .iter()
                .zip(&characters)
                .all(|(glyph, character)| glyph.character == *character);
        html! {
            <p
                class={classes!(class, "flex", "flex-wrap", "gap-x-0.5", "gap-y-2")}
                lang="zh-CN"
            >
                {for characters.into_iter().enumerate().map(|(index, character)| {
                    let pinyin = if aligned {props.readings[index].pinyin.as_deref()} else {None};
                    html! {
                        <span
                            key={index}
                            class="inline-flex min-w-0 flex-col items-center justify-end align-bottom"
                        >
                            <span
                                class="min-h-4 text-xs font-normal leading-4 text-muted"
                                lang="zh-Latn"
                            >{pinyin.unwrap_or("\u{00a0}")}</span>
                            <span class={if index < highlighted {"text-violet-300"} else {"text-ink"}}>{character}</span>
                        </span>
                    }
                })}
            </p>
        }
    };
    html! {
        <section
            class="flex min-w-0 flex-col justify-between gap-3 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-5"
            aria-label="Reference text"
        >
            <div class="min-h-32 space-y-1">
                if state.mode == TargetMode::Sentence {
                    {render_text(if state.sentence.trim().is_empty() {"Enter a sentence above"} else {state.sentence.as_str()}, "break-words text-2xl font-semibold leading-relaxed")}
                } else {
                    {match &state.vocabulary {
                        VocabularyTarget::Pending { .. } => html! {
                            <div
                                role="status"
                                aria-label="Loading vocabulary"
                                class="grid place-items-center py-5 text-muted"
                            >
                                <Icon
                                    data={IconData::LUCIDE_REFRESH_CW}
                                    width="20px"
                                    height="20px"
                                    class="animate-spin motion-reduce:animate-none"
                                />
                            </div>
                        },
                        VocabularyTarget::Ready(word) => html! {
                            <div
                                data-record-target-word={word.simplified.clone()}
                                data-record-target-id={word.id.as_i32().to_string()}
                            >
                                {render_text(&word.simplified, "text-4xl font-semibold leading-tight sm:text-5xl")}
                                if let Some(meaning) = word.english.as_ref() {
                                    <p class="mt-1 line-clamp-2 text-sm text-muted">{meaning.split('|').next().unwrap_or(meaning)}</p>
                                }
                            </div>
                        },
                        VocabularyTarget::Empty => html! {
                            <p
                                data-record-vocabulary-empty=""
                                role="status"
                                class="py-5 text-sm text-muted"
                            >
                                {"No eligible vocabulary. Adjust the filters."}
                            </p>
                        },
                        VocabularyTarget::Failed(error) => html! {
                            <p
                                role="alert"
                                class="py-5 text-sm text-muted"
                            >
                                {format!("Could not load vocabulary: {error}")}
                            </p>
                        },
                    }}
                }
            </div>
            if state.target().is_some() {
            <div class="relative rounded-xl border border-line bg-raised px-3 py-2">
                if active {
                    <IconButton
                        label="Stop reference audio"
                        title="Stop audio"
                        on_click={props.on_play.clone()}
                        class="absolute right-2 top-1/2 z-10 inline-flex h-8 w-8 -translate-y-1/2 items-center justify-center rounded-lg bg-brand-action text-white shadow-sm focus-visible:outline focus-visible:outline-2 focus-visible:outline-violet-300"
                        data={DataAttributes::default().with("data-record-play", "")}
                        icon={IconData::LUCIDE_SQUARE}
                        width="16px"
                        height="16px"
                    />
                }
                if props.status == ReferenceStatus::Loading {
                    <div
                        class="flex h-10 items-center justify-center gap-2 text-xs text-muted"
                        role="status"
                    >
                        <Icon
                            data={IconData::LUCIDE_REFRESH_CW}
                            width="16px"
                            height="16px"
                            class="animate-spin motion-reduce:animate-none"
                        />
                        {"Preparing audio"}
                    </div>
                } else if matches!(props.status, ReferenceStatus::Failed | ReferenceStatus::PlaybackOnly) {
                    <div
                        class="flex items-center justify-center gap-2"
                        data-record-reference-playback-only=""
                    >
                        <Button
                            on_click={props.on_play.clone()}
                            disabled={active || state.stage != RecordingStage::Idle || state.playback != Playback::None}
                            title="Play pronunciation (waveform unavailable)"
                            label="Play pronunciation"
                            class="inline-flex h-9 items-center gap-2 rounded-lg px-3 text-sm text-accent hover:bg-surface disabled:opacity-40"
                            data={DataAttributes::default().with("data-record-play-direct", "")}
                        >
                            <Icon
                                data={IconData::LUCIDE_VOLUME_2}
                                width="18px"
                                height="18px"
                            />{"Play pronunciation"}
                        </Button>
                        <IconButton
                            on_click={props.on_retry.clone()}
                            disabled={active || state.stage != RecordingStage::Idle || state.playback != Playback::None}
                            label="Retry reference waveform"
                            title="Retry reference waveform"
                            class="grid size-9 place-items-center rounded-lg text-muted hover:bg-surface disabled:opacity-40"
                            icon={IconData::LUCIDE_REFRESH_CW}
                            width="16px"
                            height="16px"
                        />
                    </div>
                } else {
                    <Waveform
                        peaks={props.waveform.clone()}
                        label="reference audio"
                        progress={progress}
                        {on_seek}
                        on_activate={if props.status == ReferenceStatus::Ready && !active && state.target().is_some() && state.stage == RecordingStage::Idle && state.playback == Playback::None {Some(props.on_play.clone())} else {None}}
                    />
                }
            </div>
            }
        </section>
    }
}
