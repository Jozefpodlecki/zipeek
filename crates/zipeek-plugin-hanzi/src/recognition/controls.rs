use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;

use super::state::*;

#[derive(Properties, PartialEq)]
pub struct RecognitionControlsProps {
    pub input: InputKind,
    pub busy: bool,
    pub active_engine: Option<RecognitionEngine>,
    pub model_configured: bool,
    pub strokes_available: bool,
    pub on_strokes: Callback<MouseEvent>,
    pub on_ai: Callback<MouseEvent>,
}

#[function_component(RecognitionControls)]
pub fn recognition_controls(props: &RecognitionControlsProps) -> Html {
    let recognizing_strokes = props.busy && props.active_engine == Some(RecognitionEngine::Strokes);
    let recognizing_ai = props.busy && props.active_engine == Some(RecognitionEngine::Ai);
    let stroke_title = if !props.strokes_available {
        "Offline recognition requires dictionary handwriting references"
    } else if props.input == InputKind::Image || props.input == InputKind::Mixed {
        "Recognize strokes works with drawings only"
    } else {
        "Recognize a drawn Chinese character offline"
    };
    let ai_title = if props.model_configured {
        "Recognize drawn or uploaded Chinese characters using AI"
    } else {
        "Configure an image-capable AI model in Settings"
    };
    let strokes_label = if recognizing_strokes {
        "Recognizing strokes"
    } else {
        "Recognize strokes"
    };
    let ai_label = if recognizing_ai {
        "Recognizing with AI"
    } else {
        "Recognize with AI"
    };
    html! {
        <div
            class="flex w-full flex-wrap justify-center gap-2"
            role="group"
            aria-label="Recognition controls"
        >
            <IconButton
                on_click={props.on_strokes.clone()}
                disabled={props.busy || !props.strokes_available || !props.input.accepts_strokes()}
                class="inline-flex size-12 items-center justify-center rounded-xl bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                title={stroke_title}
                label={strokes_label}
                busy={recognizing_strokes.to_string()}
                icon={if recognizing_strokes { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_PENCIL }}
                icon_class={classes!(recognizing_strokes.then_some("animate-spin motion-reduce:animate-none"))}
                width="21px"
                height="21px"
                data={DataAttributes::default().with("data-recognition-strokes", "")}
            />
            <IconButton
                on_click={props.on_ai.clone()}
                disabled={props.busy || !props.model_configured || !props.input.has_input()}
                class="inline-flex size-12 items-center justify-center rounded-xl border border-line bg-raised text-ink focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                title={ai_title}
                label={ai_label}
                busy={recognizing_ai.to_string()}
                icon={if recognizing_ai { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_CPU }}
                icon_class={classes!(recognizing_ai.then_some("animate-spin motion-reduce:animate-none"))}
                width="21px"
                height="21px"
                data={DataAttributes::default().with("data-recognition-submit", "").with("data-recognition-ai", "")}
            />
            if !props.strokes_available {
                <p
                    role="status"
                    data-recognition-strokes-unavailable=""
                    class="w-full text-center text-sm text-muted"
                >
                    {"Offline recognition is unavailable: no handwriting references are installed."}
                </p>
            }
        </div>
    }
}
