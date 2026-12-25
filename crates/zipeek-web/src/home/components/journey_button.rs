use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub disabled: bool,
    pub onclick: Callback<MouseEvent>,
}

#[function_component(JourneyButton)]
pub fn journey_button(props: &Props) -> Html {
    html! {
        <Button
            label="Get started"
            title="Get started"
            disabled={props.disabled}
            on_click={props.onclick.clone()}
            class="mt-2 inline-flex size-16 items-center justify-center rounded-full bg-welcome-action text-welcome-action-ink transition-colors duration-[180ms] hover:bg-white disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white motion-reduce:transition-none"
            data={DataAttributes::default().with("data-welcome-enter", "")}
        >
            <svg
                aria-hidden="true"
                class="size-7"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path d="M4 16v-2.38C4 11.5 2.97 10.5 3 8c.03-2.72 1.49-6 4.5-6C9.37 2 10 3.8 10 5.5c0 3.11-2 5.66-2 8.68V16a2 2 0 1 1-4 0Z" />
                <path d="M20 20v-2.38c0-2.12 1.03-3.12 1-5.62-.03-2.72-1.49-6-4.5-6C14.63 6 14 7.8 14 9.5c0 3.11 2 5.66 2 8.68V20a2 2 0 1 0 4 0Z" />
                <path d="M16 17h4" />
                <path d="M4 13h4" />
            </svg>
        </Button>
    }
}
