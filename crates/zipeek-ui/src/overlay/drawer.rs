use super::modal::*;
use crate::button::IconButton;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DrawerWidth {
    #[default]
    Standard,
    Wide,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DrawerScroll {
    #[default]
    Surface,
    Content,
}

#[derive(Properties, PartialEq)]
pub struct DrawerSurfaceProps {
    pub title: AttrValue,
    pub on_close: Callback<()>,
    pub on_failure: Callback<ModalFailure>,
    #[prop_or_default]
    pub state: OverlayState,
    pub children: Children,
    #[prop_or_default]
    pub width: DrawerWidth,
    #[prop_or_default]
    pub scroll: DrawerScroll,
    #[prop_or_default]
    pub title_suffix: Html,
    #[prop_or_default]
    pub header_actions: Html,
    #[prop_or_default]
    pub motion: NodeRef,
}

#[function_component(DrawerSurface)]
pub fn drawer_surface(props: &DrawerSurfaceProps) -> Html {
    let panel = use_node_ref();
    let close = use_node_ref();
    let blocked = props.state.blocked();
    let on_close = { let callback = props.on_close.clone(); Callback::from(move |()| { if !blocked { callback.emit(()); } }) };
    use_modal_dialog(panel.clone(), close.clone(), on_close.clone(), props.on_failure.clone());
    html! {
        <dialog
            ref={panel}
            aria-modal="true"
            aria-label={props.title.clone()}
            class="fixed inset-y-0 left-auto right-0 m-0 h-dvh max-h-none w-full max-w-full overflow-hidden border-l border-line bg-canvas p-0 text-ink shadow-xl backdrop:bg-black/45 lg:data-[variant=wide]:w-[75vw] sm:data-[variant=standard]:w-[min(38rem,100vw)]"
            data-context-drawer=""
            data-ui="drawer"
            data-state={props.state.name()}
            data-variant={match props.width { DrawerWidth::Standard => "standard", DrawerWidth::Wide => "wide" }}
            data-scroll={match props.scroll { DrawerScroll::Surface => "surface", DrawerScroll::Content => "content" }}
        >
            <div
                ref={props.motion.clone()}
                data-stage-motion=""
                class="flex h-full min-h-0 flex-col"
            >
                <header
                    data-part="header"
                    class="flex shrink-0 items-center justify-between gap-3 border-b border-line px-4 py-3"
                >
                    <h3
                        class="flex min-w-0 items-center gap-2 font-semibold"
                    >
                        {props.title.clone()}{props.title_suffix.clone()}
                    </h3>
                    <div class="flex shrink-0 items-center gap-1">
                    <div
                        class="flex items-center gap-1"
                        inert={blocked}
                    >
                        {props.header_actions.clone()}
                    </div>
                    <IconButton
                        node_ref={close}
                        on_click={on_close.reform(|_: MouseEvent| ())}
                        disabled={blocked}
                        label="Close"
                        title="Close"
                        class="grid size-10 max-sm:size-12 place-items-center rounded-md cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        icon={IconData::LUCIDE_X}
                        width="20px"
                        height="20px"
                    />
                    </div>
                </header>
                <div
                    inert={blocked}
                    data-part="content"
                    data-scroll={match props.scroll { DrawerScroll::Surface => "surface", DrawerScroll::Content => "content" }}
                    class="min-h-0 flex-1 overscroll-contain data-[scroll=content]:overflow-hidden data-[scroll=content]:flex data-[scroll=content]:flex-col data-[scroll=surface]:overflow-y-auto data-[scroll=surface]:p-4"
                >
                    {for props.children.iter()}
                </div>
            </div>
        </dialog>
    }
}
