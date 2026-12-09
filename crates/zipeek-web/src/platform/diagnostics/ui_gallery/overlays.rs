use zipeek_ui::layout::{ActionToolbar, Panel, PanelStyle};
use zipeek_ui::typography::Typography;
use crate::shared::ui::{ConfirmationDialog, Drawer};
use yew::prelude::*;
use zipeek_ui::button::{Button, ButtonVariant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    Confirmation,
    Drawer,
}

#[function_component(OverlayExamples)]
pub fn overlay_examples() -> Html {
    let active = use_state(|| None::<Overlay>);
    let result = use_state(|| "No action selected");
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
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>{"Overlays"}</h4>
            <ActionToolbar>
                <Button variant={ButtonVariant::CompactSecondary} on_click={open_confirmation}>{"Open confirmation"}</Button>
                <Button variant={ButtonVariant::CompactSecondary} on_click={open_drawer}>{"Open drawer"}</Button>
            </ActionToolbar>
            <p class={Typography::BodyMuted.class()} role="status">{*result}</p>
            {match *active {
                Some(Overlay::Confirmation) => html! {
                    <ConfirmationDialog title="Example confirmation" description="This only updates local gallery state." confirm_label="Confirm example" {on_cancel} {on_confirm} />
                },
                Some(Overlay::Drawer) => html! {
                    <Drawer title="Example drawer" {on_close}>
                        <p class={Typography::BodyMuted.class()}>{"This drawer uses the application's existing lifecycle and focus handling."}</p>
                    </Drawer>
                },
                None => Html::default(),
            }}
        </Panel>
    }
}
