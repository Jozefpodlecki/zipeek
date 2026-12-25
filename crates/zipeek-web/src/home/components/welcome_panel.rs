use web_sys::Element;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct WelcomePanelProps {
    pub class: Classes,
    pub on_panel: Callback<Element>,
    pub children: Children,
}

#[function_component(WelcomePanel)]
pub fn welcome_panel(props: &WelcomePanelProps) -> Html {
    let node = use_node_ref();
    {
        let node = node.clone();
        let on_panel = props.on_panel.clone();
        use_effect_with((), move |_| {
            if let Some(element) = node.cast::<Element>() {
                on_panel.emit(element);
            }
        });
    }
    let class = classes!(
        "flex",
        "w-full",
        "max-w-3xl",
        "flex-col",
        "gap-5",
        "rounded-3xl",
        "border",
        "border-welcome-border",
        "bg-welcome-surface/52",
        "text-white",
        "shadow-welcome-panel",
        "backdrop-blur-welcome-panel",
        props.class.clone(),
    );
    html! {
        <section
            ref={node}
            {class}
            data-welcome-panel=""
        >
            {for props.children.iter()}
        </section>
    }
}
