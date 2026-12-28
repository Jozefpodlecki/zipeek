mod controller;
mod controls;

use std::rc::Rc;

use gloo::events::EventListener;
use yew::prelude::*;
use zipeek_services::AppServices;

use crate::platform::browser::use_browser_window;
use controller::{WindowController, WindowState};
use controls::WindowControls;

#[derive(Clone)]
struct WindowContext {
    controller: Rc<WindowController>,
    state: WindowState,
}

impl PartialEq for WindowContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.controller, &other.controller) && self.state == other.state
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub children: Children,
}

#[function_component(WindowChromeProvider)]
pub fn window_chrome_provider(props: &Props) -> Html {
    let services = use_context::<AppServices>().expect("Native service provider is required");
    let browser = use_browser_window();
    let state = use_state_eq(WindowState::default);
    let controller = {
        let setter = state.setter();
        use_memo((), move |_| {
            WindowController::new(services.window(), setter)
        })
    };
    {
        let controller = controller.clone();
        use_effect_with((), move |_| {
            let resize = {
                let controller = controller.clone();
                EventListener::new(&browser, "resize", move |_| controller.refresh())
            };
            let focus = {
                let controller = controller.clone();
                EventListener::new(&browser, "focus", move |_| controller.refresh())
            };
            controller.refresh();
            move || {
                controller.dispose();
                drop((resize, focus));
            }
        });
    }
    let context = WindowContext {
        controller,
        state: (*state).clone(),
    };
    let fallback = !context.state.custom_requested && context.state.decorated == Some(false);
    html! {
        <ContextProvider<WindowContext> context={context}>
            {props.children.clone()}
            if fallback {
                <div
                    class="fixed top-0 right-0 z-[100] flex h-10 items-stretch rounded-bl-lg border-b border-l border-line bg-canvas text-ink shadow-sm"
                    data-component="window-fallback"
                >
                    <div
                        data-tauri-drag-region=""
                        class="w-12 select-none"
                        aria-hidden="true"
                    />
                    <WindowControls />
                </div>
            }
        </ContextProvider<WindowContext>>
    }
}

#[hook]
pub fn use_custom_window_header() -> bool {
    let context = use_context::<WindowContext>();
    let controller = context.as_ref().map(|context| context.controller.clone());
    let available = controller.is_some();
    use_effect_with(available, move |_| {
        if let Some(controller) = &controller {
            controller.request_custom(true);
        }
        move || {
            if let Some(controller) = controller {
                controller.request_custom(false);
            }
        }
    });
    available
}

pub use controls::DesktopWindowControls;

#[function_component(DesktopWindowHeader)]
pub fn desktop_window_header() -> Html {
    let custom_window = use_custom_window_header();
    if !custom_window {
        return Html::default();
    }
    html! {
        <header data-component="desktop-window-header" data-tauri-drag-region="" class="sticky top-0 z-20 flex h-10 items-center justify-between border-b border-line bg-surface pl-3 text-ink">
            <span class="select-none text-sm font-semibold" data-tauri-drag-region="">{"Zipeek"}</span>
            <div class="flex h-full items-center gap-1">
                <super::application_windows::NewWindowButton />
                <DesktopWindowControls />
            </div>
        </header>
    }
}
