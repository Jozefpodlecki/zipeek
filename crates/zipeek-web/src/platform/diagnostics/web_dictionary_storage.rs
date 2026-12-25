use super::storage_view::*;
use crate::platform::browser::use_browser_document;
use crate::platform::database::{context::DatabaseStatus, hooks::use_database_status};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::typography::Typography;

#[function_component(WebDictionaryStorage)]
pub fn web_dictionary_storage() -> Html {
    let status = use_database_status();
    let document = use_browser_document();
    let action_error = use_state(|| None::<String>);
    let download = match &status {
        DatabaseStatus::Ready(info) => info.download.clone(),
        _ => None,
    };
    let on_download = {
        let download = download.clone();
        let action_error = action_error.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(download) = &download {
                action_error.set(
                    zipeek_browser::files::download_url(
                        &document,
                        &download.url,
                        &download.filename,
                    )
                    .err()
                    .map(|error| error.to_string()),
                );
            }
        })
    };
    html! {
        <section
            data-debug-dictionary-storage=""
            class="space-y-3 rounded-xl border border-line bg-raised p-4"
        >
            <h3 class={Typography::Heading.class()}>{"Dictionary database"}</h3>
            {if let Some(download) = &download {
                html! {
                    <dl class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-2 text-sm">
                        <dt class="text-muted">{"Path"}</dt>
                        <dd
                            class="min-w-0"
                            data-dictionary-db-path=""
                        >
                            <StoragePath
                                path={download.url.clone()}
                                action={on_download}
                                icon={IconData::LUCIDE_DOWNLOAD}
                                label="Download dictionary"
                            />
                        </dd>
                        <dt class="text-muted">{"Status"}</dt><dd>{"Loaded"}</dd>
                        <dt class="text-muted">{"Download size"}</dt><dd data-dictionary-db-size="">{format_size(Some(download.size_bytes))}</dd>
                        <dt class="text-muted">{"Access"}</dt><dd>{"Read-only"}</dd>
                    </dl>
                }
            } else if matches!(status, DatabaseStatus::Loading) {
                html! {
                    <p
                        role="status"
                        class={Typography::BodyMuted.class()}
                    >
                        {"Loading dictionary location…"}
                    </p>
                }
            } else {
                html! {
                    <p
                        role="status"
                        class={Typography::BodyMuted.class()}
                    >
                        {"Dictionary location unavailable."}
                    </p>
                }
            }}
            {if let Some(error) = &*action_error {
                html! { <p role="alert" class="text-sm text-danger">{error}</p> }
            } else { Html::default() }}
        </section>
    }
}
