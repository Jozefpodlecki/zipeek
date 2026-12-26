mod progress;
mod diagnostics;
use diagnostics::RuntimeDiagnostics;
use crate::app::routing::Route;
use crate::app::shell::theme_toggle::ThemeToggle;
use crate::platform::desktop::window::*;
use progress::HeaderProgress;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct ShellHeaderProps {
    pub expanded: bool,
    pub recording_enabled: bool,
    pub game_workspace: bool,

    pub on_drawer_toggle: Callback<MouseEvent>,
}

#[function_component(ShellHeader)]
pub fn shell_header(props: &ShellHeaderProps) -> Html {
    let custom_window = use_custom_window_header();
    let element_classes_1 = classes!(
        "grid",
        "size-10",
        "place-items-center",
        "rounded-lg",
        "bg-transparent",
        "text-muted",
        "transition-colors",
        "duration-150",
        "hover:bg-raised",
        "hover:text-ink",
        "focus-visible:outline-offset-1",
        "motion-reduce:transition-none",
        if props.game_workspace { "hidden" } else { "" },
    );
    html! {
            <header
                data-component="app-header"
                data-topbar=""
                data-tauri-drag-region={custom_window.then_some("")}
                class="sticky top-0 z-20 col-span-full flex h-(--topbar-height) w-full items-center justify-between gap-4 border-b border-line bg-surface px-3 backdrop-blur-[12px] md:px-5"
            >
                <div
                    class="flex shrink-0 items-center gap-3"
                >
                    <Button
                        class={element_classes_1}
                        label="Toggle navigation"
                        controls="app-drawer"
                        expanded={props.expanded.to_string()}
                        on_click={props.on_drawer_toggle.clone()}
                        data={DataAttributes::default().with("data-drawer-toggle", "")}
                    >
                        <span
                            aria-hidden="true"
                        >
                            <Icon
                                data={IconData::LUCIDE_MENU}
                                width="20px"
                                height="20px"
                            />
                            </span>
                    </Button>
                    <span
                        data-brand-link=""
                        class="inline-flex"
                    >
                        <Link<Route> to={Route::Home} classes="flex items-center gap-[.8rem] text-ink no-underline md:px-2">
                            <img
                                src="brand/logo.svg"
                                alt=""
                                class="size-8 shrink-0"
                            />
                            <strong class="sr-only sm:not-sr-only">
                                {"Zipeek"}
                            </strong>
                        </Link<Route>>
                    </span>
                    <RuntimeDiagnostics />
                </div>
                <div
                    data-tauri-drag-region={custom_window.then_some("")}
                    class={classes!("min-w-0", "flex-1", "px-1", "sm:px-3", "lg:px-7", if custom_window { "flex self-stretch items-center" } else { "hidden sm:block" })}
                >
                    if custom_window {
                        <div
                            class="hidden w-full sm:block"
                            data-tauri-drag-region=""
                        >
                            <HeaderProgress
                                key={props.recording_enabled.to_string()}
                                recording_enabled={props.recording_enabled}
                            />
                        </div>
                        <div
                            class="h-full w-8 shrink-0 select-none"
                            data-tauri-drag-region=""
                            aria-hidden="true"
                        />
                    } else {
                        <HeaderProgress
                            key={props.recording_enabled.to_string()}
                            recording_enabled={props.recording_enabled}
                        />
                    }
                </div>
                <div
                    class={classes!("flex", "shrink-0", "items-center", if custom_window { "h-full gap-2" } else { "gap-3" })}
                >
                    <ThemeToggle />
                    <crate::platform::desktop::application_windows::NewWindowButton />
                    if custom_window {
                        <DesktopWindowControls />
                    }
                </div>
            </header>
    }
}
