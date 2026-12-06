use yew::prelude::*;

mod backup;
mod deletion;
mod history;
mod personal_storage_categories;

#[function_component(PersonalStoragePanel)]
pub fn personal_storage_panel() -> Html {
    let message = use_state(String::new);
    html! {
        <section data-component="personal-storage" class="space-y-3" aria-label="Learning data">
            <history::PersonalLearningHistoryPanel />
            <details class="rounded-lg border border-line p-3" data-learning-backup-section="">
                <summary class="cursor-theme-pointer text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent">{"Word Sets and exclusions backup"}</summary>
                <div class="mt-3"><backup::BackupPanel message={message.clone()} /></div>
            </details>
            <details class="rounded-lg border border-line p-3" data-learning-delete-section="">
                <summary class="cursor-theme-pointer text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent">{"Manage Word Sets and exclusions"}</summary>
                <div class="mt-3"><deletion::DeletionPanel message={message.clone()} /></div>
            </details>
            if !message.is_empty() {
                <p role="status" data-personal-feedback="" class="rounded-lg bg-raised p-3 text-sm">{(*message).clone()}</p>
            }
        </section>
    }
}
