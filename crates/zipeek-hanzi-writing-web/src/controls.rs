use yew::prelude::*;
use yew_icons::IconData;
use zipeek_hanzi_writing::practice::StrokeStudy;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{ButtonVariant, IconButton};

#[derive(Properties, PartialEq)]
pub struct WritingControlsProps {
    pub study: Option<Result<StrokeStudy, String>>,
    pub drawing: bool,
    pub lock_completed: bool,
    pub compact: bool,
    pub guide: bool,
    pub replaying: bool,
    pub allow_animation: bool,
    pub allow_guide_toggle: bool,
    pub on_replay: Callback<MouseEvent>,
    pub on_undo: Callback<MouseEvent>,
    pub on_clear: Callback<MouseEvent>,
    pub on_toggle_guide: Callback<MouseEvent>,
}

#[function_component(WritingControls)]
pub fn writing_controls(props: &WritingControlsProps) -> Html {
    let has_progress =
        matches!(&props.study, Some(Ok(current)) if current.session.learner_completed() > 0);
    let has_attempts = matches!(&props.study, Some(Ok(current)) if current.session.learner_completed() > 0 || current.session.last_rejection().is_some());
    let has_reference = matches!(&props.study, Some(Ok(_)));
    let complete = matches!(&props.study, Some(Ok(current)) if current.session.is_complete());

    html! {
        <div
            class={if props.compact { "flex min-w-0 flex-1 flex-wrap items-center justify-start gap-2" } else { "mx-auto flex standalone-writing-board-size flex-wrap items-center justify-center gap-2" }}
            data-component="hanzi-writing-controls"
            data-hanzi-writing-controls=""
            data-hanzi-watch-enabled={props.allow_animation.to_string()}
        >
            <IconButton
                on_click={props.on_undo.clone()}
                disabled={props.lock_completed || complete || !has_progress || props.replaying || props.drawing}
                label="Undo stroke"
                title="Undo stroke"
                variant={ButtonVariant::RaisedIcon}
                data={DataAttributes::default().with("data-action", "undo-stroke")}
                icon={IconData::LUCIDE_UNDO_2}
                width="16"
                height="16"
            />
            <IconButton
                on_click={props.on_clear.clone()}
                disabled={props.lock_completed || (!has_attempts && !props.drawing && !props.replaying)}
                label="Reset character"
                title="Reset character"
                variant={ButtonVariant::RaisedIcon}
                data={DataAttributes::default().with("data-action", "reset-character")}
                icon={IconData::LUCIDE_ROTATE_CCW}
                width="16"
                height="16"
            />
            if props.allow_animation {
                <IconButton
                    on_click={props.on_replay.clone()}
                    disabled={props.lock_completed || !has_reference || props.replaying || props.drawing}
                    label="Watch character stroke animation"
                    title="Watch character stroke animation"
                    variant={ButtonVariant::RaisedIcon}
                    data={DataAttributes::default().with("data-action", "replay-hanzi-strokes")}
                    icon={IconData::LUCIDE_PLAY}
                    width="16"
                    height="16"
                />
            }
            if props.allow_guide_toggle {
                <IconButton
                    pressed={props.guide.to_string()}
                    label={if props.guide { "Hide guide" } else { "Show guide" }}
                    title={if props.guide { "Hide guide" } else { "Show guide" }}
                    on_click={props.on_toggle_guide.clone()}
                    disabled={props.lock_completed || complete || props.replaying || props.drawing || !has_reference}
                    variant={ButtonVariant::RaisedIcon}
                    data={DataAttributes::default().with("data-action", "toggle-guide")}
                    icon={if props.guide { IconData::LUCIDE_EYE_OFF } else { IconData::LUCIDE_EYE }}
                    width="16"
                    height="16"
                />
            }
        </div>
    }
}
