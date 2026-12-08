use yew::prelude::*;

use super::technical_details::TechnicalDetails;
use crate::platform::database::{context::DatabaseStatus, hooks::use_database_commands};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub status: DatabaseStatus,
}

#[function_component(WelcomeDatabaseStatus)]
pub fn welcome_database_status(props: &Props) -> Html {
    let commands = use_database_commands();
    let retry = Callback::from(move |_: MouseEvent| commands.retry());

    match &props.status {
        DatabaseStatus::Loading => html! {
            <p role="status" data-welcome-database-state="loading">
                {"Preparing dictionary…"}
            </p>
        },
        DatabaseStatus::Ready(_) => html! {
            <span data-welcome-database-state="ready" hidden=true />
        },
        DatabaseStatus::Failed(failure) => html! {
            <section
                data-welcome-database-state="failed"
                role="alert"
                class="w-full space-y-3 rounded-xl border border-white/35 bg-black/30 p-4 text-left"
            >
                <h2 class="font-semibold">{failure.title()}</h2>
                <p data-database-error-message="" class="text-sm">
                    {failure.message()}
                </p>
                <button
                    type="button"
                    data-database-retry=""
                    onclick={retry}
                    class="rounded-lg border border-white/40 px-4 py-2"
                >
                    {"Try again"}
                </button>
                <TechnicalDetails code={failure.code()} details={failure.to_string()} />
            </section>
        },
    }
}
