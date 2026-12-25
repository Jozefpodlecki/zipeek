use yew::prelude::*;
use zipeek_exercises::image_questions::ImageQuestionMode;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::Segment;

#[derive(Properties, PartialEq)]
pub struct ModeSelectorProps {
    pub mode: ImageQuestionMode,
    pub on_change: Callback<ImageQuestionMode>,
}

#[function_component(ModeSelector)]
pub fn mode_selector(props: &ModeSelectorProps) -> Html {
    html! {
        <fieldset class="flex flex-wrap items-center gap-3 rounded-xl border border-line p-3">
            <legend class="text-sm font-semibold">{"Answer mode"}</legend>
            <ModeButton
                mode={ImageQuestionMode::OneOfThree}
                current={props.mode}
                label="One of three"
                on_select={props.on_change.clone()}
            />
            <ModeButton
                mode={ImageQuestionMode::SelectAll}
                current={props.mode}
                label="Select all"
                on_select={props.on_change.clone()}
            />
        </fieldset>
    }
}

#[derive(Properties, PartialEq)]
struct ModeButtonProps {
    mode: ImageQuestionMode,
    current: ImageQuestionMode,
    label: &'static str,
    on_select: Callback<ImageQuestionMode>,
}

#[function_component(ModeButton)]
fn mode_button(props: &ModeButtonProps) -> Html {
    let selected = props.mode == props.current;
    let mode = props.mode;
    let on_select = props.on_select.clone();
    let on_click = Callback::from(move |_: MouseEvent| on_select.emit(mode));
    let action = match mode {
        ImageQuestionMode::OneOfThree => "one-of-three",
        ImageQuestionMode::SelectAll => "select-all",
        ImageQuestionMode::Grid(_) => "grid",
    };
    let button_classes = classes!(
        "rounded-lg",
        "px-3",
        "py-2",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-2",
        if selected {
            "bg-brand-action text-white"
        } else {
            "border border-line"
        }
    );
    html! {
        <Segment
            selected={selected}
            on_select={on_click}
            class={button_classes}
            data={DataAttributes::default().with("data-action", action)}
        >
            <>{props.label}</>
        </Segment>
    }
}
