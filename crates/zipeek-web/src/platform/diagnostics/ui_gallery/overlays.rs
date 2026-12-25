use crate::shared::ui::*;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::display::*;
use zipeek_ui::overlay::*;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    Confirmation,
    Drawer,
}

#[function_component(OverlayExamples)]
pub fn overlay_examples() -> Html {
    let active = use_state(|| None::<Overlay>);
    let result = use_state(|| "No action selected");
    let menu_anchor = use_node_ref();
    let open_confirmation = {
        let active = active.clone();
        Callback::from(move |_: MouseEvent| active.set(Some(Overlay::Confirmation)))
    };
    let open_drawer = {
        let active = active.clone();
        Callback::from(move |_: MouseEvent| active.set(Some(Overlay::Drawer)))
    };
    let on_cancel = {
        let active = active.clone();
        let result = result.clone();
        Callback::from(move |()| {
            active.set(None);
            result.set("Cancelled");
        })
    };
    let on_confirm = {
        let active = active.clone();
        let result = result.clone();
        Callback::from(move |()| {
            active.set(None);
            result.set("Confirmed example");
        })
    };
    let on_close = {
        let active = active.clone();
        let result = result.clone();
        Callback::from(move |()| {
            active.set(None);
            result.set("Drawer closed");
        })
    };
    let on_copy = {
        let result = result.clone();
        Callback::from(move |()| result.set("Example diagnostics copied"))
    };
    let menu_action = {
        let result = result.clone();
        Callback::from(move |()| result.set("Context menu action selected"))
    };
    let menu_items = vec![
        ContextMenuItem::new("Example action", IconData::LUCIDE_CHECK, menu_action),
        ContextMenuItem::new("Unavailable action", IconData::LUCIDE_DOWNLOAD, Callback::from(|()| ()))
            .unavailable("Unavailable in this example"),
    ];
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>{"Overlays"}</h4>
            <ActionToolbar>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    on_click={open_confirmation}
                >{"Open confirmation"}</Button>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    on_click={open_drawer}
                >{"Open drawer"}</Button>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    node_ref={menu_anchor.clone()}
                    data={DataAttributes::default().with("data-gallery-context-menu", "")}
                    on_click={Callback::from(|_: MouseEvent| ())}
                >
                    {"Context menu (right-click)"}
                </Button>
                <ContextMenu
                    anchor={menu_anchor}
                    label="Example actions"
                    items={menu_items}
                />
                <InfoPopover
                    title="Example information"
                    label="Open example information"
                >
                    <DescriptionList items={vec![
                        DescriptionItem::new("Status", "Ready"),
                        DescriptionItem::new("Example path", "C:/zipeek/models/long-example-dictionary-model-filename.gguf"),
                    ]} />
                    <CopyButton
                        label="Copy example diagnostics"
                        on_copy={on_copy.clone()}
                    />
                </InfoPopover>
                <InfoPopover
                    title="Compact information"
                    label="Open compact information"
                    density={InfoPopoverDensity::Compact}
                >
                    <DescriptionList
                        density={DescriptionListDensity::Compact}
                        items={vec![
                        DescriptionItem::new("Status", "Ready"),
                        DescriptionItem::new("Example path", "C:/zipeek/models/long-example-dictionary-model-filename.gguf"),
                    ]}
                    />
                    <CopyButton
                        label="Copy compact diagnostics"
                        {on_copy}
                    />
                </InfoPopover>
            </ActionToolbar>
            <p
                class={Typography::BodyMuted.class()}
                role="status"
            >{*result}</p>
            {match *active {
                Some(Overlay::Confirmation) => html! {
                    <ConfirmationDialog
                        title="Example confirmation"
                        description="This only updates local gallery state."
                        confirm_label="Confirm example"
                        {on_cancel}
                        {on_confirm}
                    />
                },
                Some(Overlay::Drawer) => html! {
                    <Drawer
                        title="Example drawer"
                        {on_close}
                    >
                        <p class={Typography::BodyMuted.class()}>{"This drawer uses the application's existing lifecycle and focus handling."}</p>
                    </Drawer>
                },
                None => Html::default(),
            }}
        </Panel>
    }
}
