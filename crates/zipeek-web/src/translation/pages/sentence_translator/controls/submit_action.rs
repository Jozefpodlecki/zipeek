use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;

#[derive(Properties, PartialEq)]
pub struct TranslationSubmitActionProps {
    pub busy: bool,
    pub analyse_only: bool,
    pub model_ready: bool,
    pub has_source: bool,
    pub on_submit: Callback<MouseEvent>,
}

#[function_component(TranslationSubmitAction)]
pub fn translation_submit_action(props: &TranslationSubmitActionProps) -> Html {
    html! {
        <div
            class="mt-3 flex flex-wrap items-center justify-end gap-3"
        >
            <IconButton
                disabled={props.busy || !props.model_ready || !props.has_source}
                on_click={props.on_submit.clone()}
                label={if props.analyse_only { "Analyse sentence" } else { "Translate and analyse" }}
                title={if props.analyse_only { "Analyse · Ctrl+Enter / ⌘+Enter" } else { "Translate · Ctrl+Enter / ⌘+Enter" }}
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-theme-disabled disabled:opacity-50"
                data={DataAttributes::default().with("data-translate-submit", "")}
                icon={if props.analyse_only { IconData::LUCIDE_SEARCH } else { IconData::LUCIDE_LANGUAGES }}
                width="19px"
                height="19px"
            />
        </div>
    }
}
