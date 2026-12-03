use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::state::{RecognitionEngine, RecognitionState};

#[derive(Properties, PartialEq)]
pub(super) struct RecognitionControlsProps {
    pub state: RecognitionState,
    pub model_configured: bool,
    pub on_strokes: Callback<MouseEvent>,
    pub on_ai: Callback<MouseEvent>,
}

#[function_component(RecognitionControls)]
pub(super) fn recognition_controls(props: &RecognitionControlsProps) -> Html {
    let state = &props.state;
    let recognizing_strokes = state.busy && state.active_engine == Some(RecognitionEngine::Strokes);
    let recognizing_ai = state.busy && state.active_engine == Some(RecognitionEngine::Ai);
    html! {
        <div class="grid w-full gap-2 sm:grid-cols-2" aria-label="Recognition controls">
            <button
                type="button"
                onclick={props.on_strokes.clone()}
                disabled={state.busy || !state.input.accepts_strokes()}
                class="inline-flex min-h-12 items-center justify-center gap-2 rounded-xl bg-brand-action px-4 py-3 text-sm font-semibold text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action disabled:cursor-not-allowed disabled:opacity-50"
                data-recognition-strokes=""
                title={if state.input == super::state::InputKind::Image || state.input == super::state::InputKind::Mixed { "Recognize strokes works with drawings only" } else { "Recognize a drawn Chinese character offline" }}
                aria-busy={recognizing_strokes.to_string()}
            >
                <Icon data={if recognizing_strokes { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_PENCIL }} width="19px" height="19px" class={if recognizing_strokes {"animate-spin motion-reduce:animate-none"} else {""}} />
                <span>{if recognizing_strokes {"Recognizing strokes"} else {"Recognize strokes"}}</span>
            </button>
            <button
                type="button"
                onclick={props.on_ai.clone()}
                disabled={state.busy || !props.model_configured || !state.input.has_input()}
                class="inline-flex min-h-12 items-center justify-center gap-2 rounded-xl border border-line bg-raised px-4 py-3 text-sm font-semibold text-ink hover:border-brand-action hover:bg-surface focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action disabled:cursor-not-allowed disabled:opacity-50"
                data-recognition-submit=""
                data-recognition-ai=""
                title={if props.model_configured { "Recognize drawn or uploaded Chinese characters using AI" } else { "Configure an image-capable AI model in Settings" }}
                aria-busy={recognizing_ai.to_string()}
            >
                <Icon data={if recognizing_ai { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_SCAN_LINE }} width="19px" height="19px" class={if recognizing_ai {"animate-spin motion-reduce:animate-none"} else {""}} />
                <span>{if recognizing_ai {"Recognizing with AI"} else {"Recognize with AI"}}</span>
            </button>
        </div>
    }
}
