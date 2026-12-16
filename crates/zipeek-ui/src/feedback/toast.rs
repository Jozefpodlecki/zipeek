use crate::button::IconButton;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct ToastSurfaceProps {
    pub role: AttrValue,
    pub title: AttrValue,
    pub message: Option<AttrValue>,
    pub icon: IconData,
    pub icon_class: Classes,
    pub actions: Html,
    pub on_mouse_enter: Callback<MouseEvent>,
    pub on_mouse_leave: Callback<MouseEvent>,
    pub on_focus_in: Callback<FocusEvent>,
    pub on_focus_out: Callback<FocusEvent>,
    pub on_dismiss: Callback<MouseEvent>,
}

#[function_component(ToastSurface)]
pub fn toast_surface(props: &ToastSurfaceProps) -> Html {
    html! {
                <article
                    data-component="app-toast"
                    role={props.role.clone()}
                    class="pointer-events-auto my-1 flex items-start gap-2.5 rounded-xl border border-line bg-surface p-3 text-sm shadow-xl"
                    onmouseenter={props.on_mouse_enter.clone()}
                    onmouseleave={props.on_mouse_leave.clone()}
                    onfocusin={props.on_focus_in.clone()}
                    onfocusout={props.on_focus_out.clone()}
                >
                    <Icon
                        data={props.icon}
                        width="18"
                        height="18"
                        class={props.icon_class.clone()}
                    />
                    <div class="min-w-0 flex-1">
                        <div class="break-words font-semibold text-ink">{&props.title}</div>
                        if let Some(message) = &props.message {
                            <p class="mt-1 break-words text-xs text-muted">{message}</p>
                        }
                        {props.actions.clone()}
                    </div>
                    <IconButton
                        title="Dismiss notification"
                        label="Dismiss notification"
                        on_click={props.on_dismiss.clone()}
                        class="grid size-7 shrink-0 place-items-center rounded text-muted hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        icon={IconData::LUCIDE_X}
                        width="14"
                        height="14"
                    />
                </article>
    }
}
