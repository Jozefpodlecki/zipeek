use zipeek_ui::button::IconButton;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceOwnership {
    Managed,
    External,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceCapability {
    HealthCheck,
    Start,
    Stop,
    ConfigureEndpoint,
    DiscoverModels,
}

impl ServiceOwnership {
    pub fn supports(self, capability: ServiceCapability) -> bool {
        match self {
            Self::Managed => matches!(
                capability,
                ServiceCapability::HealthCheck | ServiceCapability::Start | ServiceCapability::Stop
            ),
            Self::External => matches!(
                capability,
                ServiceCapability::HealthCheck
                    | ServiceCapability::ConfigureEndpoint
                    | ServiceCapability::DiscoverModels
            ),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ServiceActionProps {
    pub icon: IconData,
    pub label: AttrValue,
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub busy: bool,
}

#[function_component(ServiceAction)]
pub fn service_action(props: &ServiceActionProps) -> Html {
    html! {
        <IconButton class="inline-grid size-9 shrink-0 place-items-center rounded-lg border border-line bg-raised text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent disabled:cursor-theme-disabled disabled:opacity-40" on_click={props.onclick.clone()} disabled={props.disabled || props.busy} title={props.label.clone()} label={props.label.clone()} icon={props.icon} width="16px" height="16px" icon_class={if props.busy {"animate-spin motion-reduce:animate-none"} else {""}} />
    }
}
