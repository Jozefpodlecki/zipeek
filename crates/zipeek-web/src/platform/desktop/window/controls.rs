use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::window::WindowAction;
use zipeek_ui::button::Button;

use super::WindowContext;

#[function_component(DesktopWindowControls)]
pub fn desktop_window_controls() -> Html {
    let context = use_context::<WindowContext>();
    if context.is_none() {
        return Html::default();
    }
    html! {
        <div
            class="flex h-full shrink-0 items-stretch border-l border-line pl-1"
            data-component="desktop-window-controls"
        >
            <WindowControls />
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ControlProps {
    label: &'static str,
    icon: IconData,
    action: WindowAction,
    disabled: bool,
    on_action: Callback<WindowAction>,
}

#[function_component(WindowButton)]
fn window_button(props: &ControlProps) -> Html {
    let onclick = {
        let action = props.action;
        let on_action = props.on_action.clone();
        Callback::from(move |_: MouseEvent| on_action.emit(action))
    };
    let classes = classes!(
        "grid",
        "w-10",
        "place-items-center",
        "text-muted",
        "transition-colors",
        "duration-150",
        "focus-visible:outline-2",
        "focus-visible:-outline-offset-2",
        "focus-visible:outline-accent",
        "disabled:opacity-40",
        "motion-reduce:transition-none",
        "md:w-11",
        if props.action == WindowAction::Close {
            "hover:bg-red-600 hover:text-white"
        } else {
            "hover:bg-raised hover:text-ink"
        },
    );
    html! {
        <Button
            class={classes}
            label={props.label}
            title={props.label}
            disabled={props.disabled}
            on_click={onclick}
        >
            <span aria-hidden="true"><Icon data={props.icon} width="16px" height="16px" /></span>
        </Button>
    }
}

#[function_component(WindowControls)]
pub fn window_controls() -> Html {
    let context = use_context::<WindowContext>().expect("Desktop window controller is required");
    let on_action = {
        let controller = context.controller.clone();
        Callback::from(move |action| controller.perform(action))
    };
    let (label, icon) = match context.state.maximized {
        Some(true) => ("Restore window", IconData::LUCIDE_COPY),
        Some(false) => ("Maximize window", IconData::LUCIDE_SQUARE),
        None => ("Toggle window maximize", IconData::LUCIDE_SQUARE),
    };
    let disabled = context.state.pending;
    html! {
        <>
            if let Some(error) = context.state.action_error.as_ref().or(context.state.status_error.as_ref()) {
                <span
                    role="status"
                    title={error.clone()}
                    aria-label={format!("Window control error: {error}")}
                    class="grid w-8 place-items-center text-danger"
                >
                    <Icon
                        data={IconData::LUCIDE_ALERT_TRIANGLE}
                        width="16px"
                        height="16px"
                    />
                </span>
            }
            <WindowButton
                label="Minimize window"
                icon={IconData::LUCIDE_MINUS}
                action={WindowAction::Minimize}
                {disabled}
                on_action={on_action.clone()}
            />
            <WindowButton
                label={label}
                {icon}
                action={WindowAction::ToggleMaximize}
                {disabled}
                on_action={on_action.clone()}
            />
            <WindowButton
                label="Close window"
                icon={IconData::LUCIDE_X}
                action={WindowAction::Close}
                {disabled}
                {on_action}
            />
        </>
    }
}
