use std::rc::Rc;

use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinishPrompt {
    Hidden,
    Confirming,
}

enum FinishPromptAction {
    Show,
    Cancel,
}

impl Reducible for FinishPrompt {
    type Action = FinishPromptAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            FinishPromptAction::Show => Rc::new(Self::Confirming),
            FinishPromptAction::Cancel => Rc::new(Self::Hidden),
        }
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct ExerciseFrameProps {
    pub position: usize,
    pub total: usize,
    pub endless: bool,
    #[prop_or_default]
    pub on_finish_endless: Option<Callback<MouseEvent>>,
    pub children: Children,
}

#[function_component(ExerciseFrame)]
pub(super) fn exercise_frame(props: &ExerciseFrameProps) -> Html {
    let finish_prompt = use_reducer_eq(|| FinishPrompt::Hidden);
    {
        let finish_prompt = finish_prompt.clone();
        use_effect_with(props.position, move |_| {
            finish_prompt.dispatch(FinishPromptAction::Cancel);
        });
    }
    let position = if props.endless {
        format!("Exercise {}", props.position)
    } else {
        format!("Exercise {} of {}", props.position, props.total)
    };
    let on_show_finish = {
        let finish_prompt = finish_prompt.clone();
        Callback::from(move |_: MouseEvent| finish_prompt.dispatch(FinishPromptAction::Show))
    };
    let on_cancel_finish = {
        let finish_prompt = finish_prompt.clone();
        Callback::from(move |_: MouseEvent| finish_prompt.dispatch(FinishPromptAction::Cancel))
    };
    html! {
        <section class="relative mx-auto flex w-full max-w-3xl flex-col items-center" aria-label={position.clone()} data-practice-exercise-frame="">
            <div class="absolute left-3 top-3 z-30" data-practice-session-controls="">
            {if props.endless {
                if let Some(on_finish) = props.on_finish_endless.as_ref() {
                    if *finish_prompt == FinishPrompt::Confirming {
                        html! {
                            <div
                                class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 px-4"
                                role="presentation"
                                data-practice-finish-confirmation=""
                            >
                                <div
                                    class="w-full max-w-sm rounded-2xl border border-line bg-canvas p-5 text-ink shadow-2xl sm:p-6"
                                    role="dialog"
                                    aria-modal="true"
                                    aria-label="Finish session confirmation"
                                >
                                    <div class="mb-5 flex items-center gap-3">
                                        <span class="inline-flex size-10 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent">
                                            <Icon data={IconData::LUCIDE_FLAG} width="20" height="20" />
                                        </span>
                                        <p class="text-sm font-medium">{"Finish this session and save your progress?"}</p>
                                    </div>
                                    <div class="grid grid-cols-2 gap-3">
                                        <button
                                            type="button"
                                            class="min-h-11 rounded-lg border border-line bg-raised px-3 text-sm font-medium text-ink hover:border-brand-action focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                            onclick={on_cancel_finish}
                                        >
                                            {"Keep practicing"}
                                        </button>
                                        <button
                                            type="button"
                                            class="min-h-11 rounded-lg bg-brand-action px-3 text-sm font-semibold text-white hover:bg-brand-hover focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                            onclick={on_finish.clone()}
                                            data-practice-finish-endless=""
                                        >
                                            {"Finish session"}
                                        </button>
                                    </div>
                                </div>
                            </div>
                        }
                    } else {
                        html! {
                            <button type="button" class="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface/95 text-ink hover:border-brand-action focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent" onclick={on_show_finish} title="Finish session" aria-label="Finish session" data-practice-request-finish="">
                                <Icon data={IconData::LUCIDE_FLAG} width="18" height="18" />
                            </button>
                        }
                    }
                } else {
                    html! { <button type="button" class="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface/75 text-muted opacity-60" disabled=true title="Complete one exercise before finishing" aria-label="Finish session" data-practice-request-finish=""><Icon data={IconData::LUCIDE_FLAG} width="18" height="18" /></button> }
                }
            } else {
                Html::default()
            }}
            </div>
            <div class="w-full" data-practice-exercise-body="">
                {for props.children.iter()}
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_confirmation_reducer_is_reversible() {
        let state = Rc::new(FinishPrompt::Hidden);
        let state = state.reduce(FinishPromptAction::Show);
        assert_eq!(*state, FinishPrompt::Confirming);
        let state = state.reduce(FinishPromptAction::Cancel);
        assert_eq!(*state, FinishPrompt::Hidden);
    }
}
