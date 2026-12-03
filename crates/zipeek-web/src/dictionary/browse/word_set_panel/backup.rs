use crate::word_sets::provider::WordSetsCommand;
use crate::word_sets::hooks::use_word_sets;
use crate::word_sets::state::WordSetsAction;
use crate::word_sets::state::WordSetsFeedback;
use crate::word_sets::model as word_sets;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[function_component(WordSetsBackupPage)]
pub(crate) fn word_sets_backup_page() -> Html {
    let sets = use_word_sets();
    let backup_text = use_state(String::new);
    let on_export = {
        let sets = sets.clone();
        let backup_text = backup_text.clone();
        Callback::from(move |_: MouseEvent| {
            if let Ok(saved) = &sets.state.sets {
                match word_sets::export(saved) {
                    Ok(raw) => {
                        backup_text.set(raw);
                        sets.state.dispatch(WordSetsAction::Feedback(
                            WordSetsFeedback::Success("Backup generated".into()),
                        ));
                    }
                    Err(error) => sets.state.dispatch(WordSetsAction::Feedback(
                        WordSetsFeedback::Error(error),
                    )),
                }
            }
        })
    };
    let on_import = {
        let sets = sets.clone();
        let backup_text = backup_text.clone();
        Callback::from(move |_: MouseEvent| {
            sets.execute.emit(WordSetsCommand::Import((*backup_text).clone()));
        })
    };
    let on_backup_text = {
        let backup_text = backup_text.clone();
        Callback::from(move |event: InputEvent| {
            backup_text.set(event.target_unchecked_into::<HtmlTextAreaElement>().value());
        })
    };
    html! {
        <section data-component="word-set-backup" data-word-set-backup="" class="mx-auto max-w-3xl rounded-2xl border border-line bg-surface p-5 shadow-sm sm:p-6">
            <div class="flex items-center gap-3">
                <Icon data={IconData::LUCIDE_DATABASE} width="23px" height="23px" />
                <div>
                    <h2 class="text-xl font-semibold">{"Word Set backup & restore"}</h2>
                    <p class="mt-1 text-sm text-muted">{"Export your personal Word Sets or restore them from a saved JSON backup."}</p>
                </div>
            </div>
            <div class="mt-6 flex flex-wrap gap-3">
                <button type="button" data-export-word-sets="" class="inline-flex min-h-11 items-center gap-2 rounded-lg bg-brand-action px-4 text-sm font-semibold text-white disabled:opacity-50" disabled={sets.state.sets.is_err()} onclick={on_export}>
                    <Icon data={IconData::LUCIDE_DOWNLOAD} width="17px" height="17px" />
                    {"Generate backup"}
                </button>
                <button type="button" data-import-word-sets="" class="inline-flex min-h-11 items-center gap-2 rounded-lg border border-line px-4 text-sm font-semibold disabled:opacity-50" disabled={sets.state.sets.is_err() || backup_text.trim().is_empty()} onclick={on_import}>
                    <Icon data={IconData::LUCIDE_UPLOAD} width="17px" height="17px" />
                    {"Merge backup"}
                </button>
            </div>
            <label class="mt-5 flex flex-col gap-2 text-sm font-semibold">
                {"Backup JSON"}
                <textarea data-word-set-backup-json="" class="min-h-52 w-full rounded-lg border border-line bg-surface p-3 font-mono text-xs font-normal" value={(*backup_text).clone()} oninput={on_backup_text} spellcheck="false" placeholder="Generate a backup or paste saved JSON here" />
            </label>
            <p class="mt-3 text-xs leading-relaxed text-muted">{"Restoring merges sets with matching names. Word IDs belong to the dictionary version that created them."}</p>
            {match sets.state.feedback.as_ref() {
                Some(WordSetsFeedback::Error(message)) => html! { <p role="alert" class="mt-3 text-sm text-red-400">{message}</p> },
                Some(WordSetsFeedback::Success(message)) => html! { <p role="status" class="mt-3 text-sm text-muted">{message}</p> },
                None => Html::default(),
            }}
        </section>
    }
}
