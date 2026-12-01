use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub(super) struct AnswerActionsProps {
    pub evaluating: bool,
    pub complete: bool,
    pub on_reset: Callback<MouseEvent>,
    pub on_check: Callback<MouseEvent>,
}

#[function_component(AnswerActions)]
pub(super) fn answer_actions(props: &AnswerActionsProps) -> Html {
    html! {
        <div class="flex justify-end gap-3">
            <button
                type="button"
                class="inline-flex size-11 items-center justify-center rounded-lg border border-line bg-surface text-ink transition-colors hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                aria-label={if props.evaluating { "Cancel evaluation" } else { "Clear answer" }}
                title={if props.evaluating { "Cancel evaluation" } else { "Clear answer" }}
                onclick={props.on_reset.clone()}
            >
                <Icon data={if props.evaluating {IconData::LUCIDE_X} else {IconData::LUCIDE_ROTATE_CCW}} width="20" height="20" />
            </button>
            <button
                type="button"
                data-generated-translation-submit=""
                aria-label="Check answer"
                title="Check answer"
                disabled={!props.complete || props.evaluating}
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white transition-colors hover:bg-brand-hover disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                onclick={props.on_check.clone()}
            >
                <Icon data={IconData::LUCIDE_CHECK} width="20" height="20" />
            </button>
        </div>
    }
}
