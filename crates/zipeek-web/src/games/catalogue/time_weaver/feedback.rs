use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

use super::pinyin;

#[derive(Properties, PartialEq)]
pub struct TimeWeaverFeedbackProps {
    pub correct: bool,
    pub submitted_answer: Option<String>,
    pub correct_answer: String,
    pub show_pinyin: bool,
    pub on_next: Callback<MouseEvent>,
}

#[function_component(TimeWeaverFeedback)]
pub fn time_weaver_feedback(props: &TimeWeaverFeedbackProps) -> Html {
    let panel_class = if props.correct {
        "border-emerald-400/50 bg-emerald-400/10"
    } else {
        "border-rose-400/50 bg-rose-400/10"
    };
    let outcome_class = if props.correct {
        "text-emerald-300"
    } else {
        "text-rose-300"
    };
    let outcome_icon = if props.correct {
        IconData::LUCIDE_CHECK
    } else {
        IconData::LUCIDE_X
    };
    html! {
        <section
            aria-live="polite"
            data-component="time-weaver-feedback"
            data-state={if props.correct { "correct" } else { "incorrect" }}
            data-time-weaver-review=""
            class={classes!(
                "mt-4", "flex", "flex-wrap", "items-center", "justify-between", "gap-3", "rounded-xl", "border", "p-3", "sm:p-4",
                panel_class,
            )}
        >
            <div class="min-w-0 space-y-1">
                <p class={classes!("flex", "items-center", "gap-2", "text-base", "font-bold", outcome_class)}>
                    <Icon
                        data={outcome_icon}
                        width="19"
                        height="19"
                    />
                    {if props.correct { "Correct!" } else { "Incorrect" }}
                </p>
                {if !props.correct {
                    html! {
                        <p class="text-sm text-ink">
                            {"Your answer: "}
                            <span
                                lang="zh-Hans"
                                class={Typography::Heading.class()}
                            >
                                {props.submitted_answer.clone().unwrap_or_default()}
                            </span>
                        </p>
                    }
                } else {
                    Html::default()
                }}
                <p class="text-sm text-ink">
                    {if props.correct { "Answer: " } else { "Correct answer: " }}
                    <span
                        lang="zh-Hans"
                        class={Typography::Heading.class()}
                    >
                        {props.correct_answer.clone()}
                    </span>
                </p>
                {if props.show_pinyin {
                    html! {
                        <p
                            class={Typography::BodyMuted.class()}
                            lang="en"
                        >
                            {pinyin::reading(&props.correct_answer)}
                        </p>
                    }
                } else {
                    Html::default()
                }}
            </div>
            <Button
                on_click={props.on_next.clone()}
                class="shrink-0 rounded-xl bg-brand-action px-5 py-2.5 text-sm font-semibold text-white hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
                data={DataAttributes::default().with("data-time-weaver-next", "").with("data-action", "continue-time-weaver")}
            >
                {"Continue"}
            </Button>
        </section>
    }
}
