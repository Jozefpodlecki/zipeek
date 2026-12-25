use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ReviewMode {
    #[default]
    Local,
    Ai,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReviewPhase {
    Awaiting,
    Reviewing,
    Reviewed,
}

impl ReviewPhase {
    pub fn from_reviewed(reviewed: bool) -> Self {
        if reviewed {
            Self::Reviewed
        } else {
            Self::Awaiting
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Awaiting => "awaiting",
            Self::Reviewing => "reviewing",
            Self::Reviewed => "reviewed",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ExerciseReviewSlotProps {
    pub phase: ReviewPhase,
    #[prop_or_default]
    pub mode: ReviewMode,
    #[prop_or_default]
    pub actions: Html,
    #[prop_or_default]
    pub notice: Option<Html>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ExerciseReviewSlot)]
pub fn exercise_review_slot(props: &ExerciseReviewSlotProps) -> Html {
    let busy = props.phase == ReviewPhase::Reviewing;
    let ai = props.mode == ReviewMode::Ai;
    let waiting_label = if busy {
        "Reviewing your answer…"
    } else if ai {
        "Ready to review"
    } else {
        "Awaiting answer"
    };
    html! {
        <div
            class="relative min-w-0"
            data-exercise-review-slot=""
            data-review-mode={if ai {"ai"} else {"local"}}
            data-review-phase={props.phase.key()}
        >
            <section
                class="flex min-h-0 flex-col gap-2 rounded-xl border border-line bg-raised/50 p-2 sm:p-4"
                aria-busy={busy.to_string()}
            >
                if props.phase == ReviewPhase::Reviewed {
                    {for props.children.iter()}
                } else {
                    <div
                        class="flex min-h-0 flex-1 flex-col"
                        data-exercise-review-body=""
                    >
                        if let Some(notice) = &props.notice {
                            {notice.clone()}
                        } else {
                            <div
                                class="my-auto flex flex-col items-center justify-center gap-2 text-muted"
                                role="status"
                                aria-live="polite"
                                data-review-placeholder={if ai {"ai"} else {"local"}}
                            >
                                if ai {
                                    <div
                                        class="practice-review-robot relative flex size-16 items-center justify-center rounded-2xl border border-line bg-surface text-accent"
                                        data-review-bot=""
                                        data-review-busy={busy.to_string()}
                                        aria-hidden="true"
                                    >
                                        <Icon
                                            data={IconData::LUCIDE_BOT}
                                            width="38"
                                            height="38"
                                        />
                                        <span class="practice-review-signal absolute -top-1 -right-1 size-2.5 rounded-full bg-accent" />
                                    </div>
                                } else {
                                    <Icon
                                        data={IconData::LUCIDE_CHECK_CIRCLE}
                                        width="30"
                                        height="30"
                                        class="opacity-50"
                                    />
                                }
                                <span class={classes!("text-xs", (!ai && !busy).then_some("sr-only"))}>{waiting_label}</span>
                            </div>
                        }
                    </div>
                    <div
                        class="flex shrink-0 flex-wrap items-center justify-end gap-2"
                        data-exercise-review-actions=""
                    >{props.actions.clone()}</div>
                }
            </section>
        </div>
    }
}
