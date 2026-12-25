use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::layout::DisclosurePanel;

mod backup;
mod deletion;
mod history;
mod personal_storage_categories;

#[function_component(PersonalStoragePanel)]
pub fn personal_storage_panel() -> Html {
    let message = use_state(String::new);
    html! {
        <section
            data-component="personal-storage"
            class="space-y-3"
            aria-label="Learning data"
        >
            <history::PersonalLearningHistoryPanel />
            <DisclosurePanel
                class="rounded-lg border border-line p-3"
                summary_class="cursor-theme-pointer text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent"
                summary={html! {{"Word Sets and exclusions backup"}}}
                data={DataAttributes::default().with("data-learning-backup-section", "")}
            >
                <div class="mt-3"><backup::BackupPanel message={message.clone()} /></div>
            </DisclosurePanel>
            <DisclosurePanel
                class="rounded-lg border border-line p-3"
                summary_class="cursor-theme-pointer text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent"
                summary={html! {{"Manage Word Sets and exclusions"}}}
                data={DataAttributes::default().with("data-learning-delete-section", "")}
            >
                <div class="mt-3"><deletion::DeletionPanel message={message.clone()} /></div>
            </DisclosurePanel>
            if !message.is_empty() {
                <p
                    role="status"
                    data-personal-feedback=""
                    class="rounded-lg bg-raised p-3 text-sm"
                >{(*message).clone()}</p>
            }
        </section>
    }
}
