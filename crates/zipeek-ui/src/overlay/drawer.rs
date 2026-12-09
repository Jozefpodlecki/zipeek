use crate::button::IconButton;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Properties, PartialEq)]
pub struct DrawerSurfaceProps {
    pub panel: NodeRef,
    pub close: NodeRef,
    pub title: AttrValue,
    pub on_close: Callback<MouseEvent>,
    pub children: Children,
    pub wide: bool,
    pub title_suffix: Html,
    pub header_actions: Html,
    pub independent_content_scroll: bool,
}

#[function_component(DrawerSurface)]
pub fn drawer_surface(props: &DrawerSurfaceProps) -> Html {
    html! {
        <dialog
            ref={props.panel.clone()}
            aria-modal="true"
            aria-label={props.title.clone()}
            class={classes!("fixed", "inset-y-0", "left-auto", "right-0", "m-0", "h-dvh", "max-h-none", "w-full", "max-w-full", "overflow-hidden", "border-l", "border-line", "bg-canvas", "p-0", "text-ink", "shadow-xl", "backdrop:bg-black/45", if props.wide { "lg:w-[75vw]" } else { "sm:w-[min(38rem,100vw)]" })}
            data-context-drawer=""
        >
            <div class="flex h-full min-h-0 flex-col">
                <header class="flex shrink-0 items-center justify-between gap-3 border-b border-line px-4 py-3">
                    <h3 class="flex min-w-0 items-center gap-2 font-semibold">{props.title.clone()}{props.title_suffix.clone()}</h3>
                    <div class="flex shrink-0 items-center gap-1">
                    {props.header_actions.clone()}
                    <IconButton node_ref={props.close.clone()} on_click={props.on_close.clone()} label="Close" title="Close" class="grid size-10 place-items-center rounded-md cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" icon={IconData::LUCIDE_X} width="20px" height="20px" />
                    </div>
                </header>
                <div class={classes!("min-h-0", "flex-1", "overscroll-contain", if props.independent_content_scroll { classes!("overflow-hidden", "flex", "flex-col") } else { classes!("overflow-y-auto", "p-4") })}>
                    {for props.children.iter()}
                </div>
            </div>
        </dialog>
    }
}
