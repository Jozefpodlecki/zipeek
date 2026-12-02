use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub(super) struct TranslationSubmitActionProps {
    pub busy: bool,
    pub analyse_only: bool,
    pub model_ready: bool,
    pub has_source: bool,
    pub on_submit: Callback<MouseEvent>,
}

#[function_component(TranslationSubmitAction)]
pub(super) fn translation_submit_action(props: &TranslationSubmitActionProps) -> Html {
    html! {
        <div
            class="mt-3 flex flex-wrap items-center justify-between gap-3"
        >
            <span
                class="text-xs text-muted"
            >
                {"Ctrl+Enter or ⌘+Enter"}
            </span>
            <button
                data-translate-submit=""
                type="button"
                disabled={props.busy || !props.model_ready || !props.has_source}
                onclick={props.on_submit.clone()}
                aria-label={if props.analyse_only { "Analyse sentence" } else { "Translate and analyse" }}
                title={if props.analyse_only { "Analyse sentence" } else { "Translate and analyse" }}
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-not-allowed disabled:opacity-50"
            >
                <Icon
                    data={if props.analyse_only { IconData::LUCIDE_SEARCH } else { IconData::LUCIDE_LANGUAGES }}
                    width="19px"
                    height="19px"
                />
            </button>
        </div>
    }
}
