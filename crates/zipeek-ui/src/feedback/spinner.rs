use yew::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SpinnerSize {
    Small,
    Compact,
    #[default]
    Standard,
    Large,
}

impl SpinnerSize {
    const fn class(self) -> &'static str {
        match self {
            Self::Small => "loading-spinner-small",
            Self::Compact => "loading-spinner-compact",
            Self::Standard => "loading-spinner-standard",
            Self::Large => "loading-spinner-large",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SpinnerProps {
    #[prop_or_default]
    pub size: SpinnerSize,
}

#[function_component(Spinner)]
pub fn spinner(props: &SpinnerProps) -> Html {
    html! {
        <span
            class={classes!("loading-spinner", props.size.class())}
            aria-hidden="true"
        />
    }
}
