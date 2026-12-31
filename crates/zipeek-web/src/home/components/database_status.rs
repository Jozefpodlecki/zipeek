use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

use super::technical_details::TechnicalDetails;
use crate::platform::database::DictionaryPreparation;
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
            <div
                data-welcome-database-state="loading"
            >
                <DictionaryPreparation embedded=true />
            </div>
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
                <h2 class={Typography::Heading.class()}>{failure.title()}</h2>
                <p
                    data-database-error-message=""
                    class="text-sm"
                >
                    {failure.message()}
                </p>
                <IconButton
                    on_click={retry}
                    label="Try again"
                    title="Try again"
                    class="grid size-10 place-items-center rounded-lg border border-white/40 cursor-theme-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
                    data={DataAttributes::default().with("data-database-retry", "")}
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="20px"
                    height="20px"
                />
                <TechnicalDetails
                    code={failure.code()}
                    details={failure.to_string()}
                />
            </section>
        },
    }
}
