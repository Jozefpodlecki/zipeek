use crate::platform::browser::use_browser_document;
use crate::platform::storage::personal_data;
use crate::platform::storage::personal_data::PersonalDataService;
use crate::platform::storage::use_local_storage;
use crate::platform::storage::use_opfs_store;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct BackupPanelProps {
    pub message: UseStateHandle<String>,
}

#[derive(Properties, PartialEq)]
struct BackupExportActionsProps {
    on_export: Callback<MouseEvent>,
    on_save_snapshot: Callback<MouseEvent>,
    on_load_snapshot: Callback<MouseEvent>,
}

#[function_component(BackupExportActions)]
fn backup_export_actions(props: &BackupExportActionsProps) -> Html {
    html! {
        <div
            data-component="backup-export-actions"
            class={FlowStyle::WrappingRow.class()}
        >
            <Button
                class="rounded-lg bg-brand-action px-4 py-3 font-semibold text-white"
                on_click={props.on_export.clone()}
                data={DataAttributes::default().with("data-personal-export", "").with("data-action", "download-personal-backup")}
            >
                {"Download backup"}
            </Button>
            <Button
                variant={ButtonVariant::PaddedOutline}
                on_click={props.on_save_snapshot.clone()}
                data={DataAttributes::default().with("data-personal-opfs-snapshot", "").with("data-action", "save-personal-snapshot")}
            >
                {"Save private browser snapshot"}
            </Button>
            <Button
                variant={ButtonVariant::PaddedOutline}
                on_click={props.on_load_snapshot.clone()}
                data={DataAttributes::default().with("data-personal-load-snapshot", "").with("data-action", "load-personal-snapshot")}
            >
                {"Load private snapshot"}
            </Button>
        </div>
    }
}

#[function_component(BackupPanel)]
pub fn backup_panel(props: &BackupPanelProps) -> Html {
    let cap_document = use_browser_document();
    let cap_local_storage = use_local_storage();
    let cap_opfs = use_opfs_store();
    let cap_word_sets = use_word_set_repository();
    let personal_data = PersonalDataService::new(
        cap_local_storage.clone(),
        cap_document.clone(),
        cap_opfs.clone(),
        cap_word_sets.clone(),
    );
    let message = props.message.clone();
    let backup_text = use_state(String::new);
    let import_confirmation = use_state(String::new);
    let restore_revision = use_mut_ref(|| 0u64);
    {
        let restore_revision = restore_revision.clone();
        use_effect_with((), move |_| {
            move || {
                let mut revision = restore_revision.borrow_mut();
                *revision = revision.wrapping_add(1);
            }
        });
    }
    let export = {
        let personal_data = personal_data.clone();
        let message = message.clone();
        Callback::from(move |_| {
            let personal_data = personal_data.clone();
            let message = message.clone();
            spawn_local(async move {
                let result = personal_data
                    .export_backup()
                    .await
                    .and_then(|raw| personal_data.download_backup(&raw));
                message.set(match result {
                    Ok(()) => "Backup download requested. Keep the file somewhere safe.".to_owned(),
                    Err(error) => personal_data::error_message(error),
                });
            });
        })
    };

    let on_backup_text = {
        let backup_text = backup_text.clone();
        let import_confirmation = import_confirmation.clone();
        let restore_revision = restore_revision.clone();
        Callback::from(move |event: InputEvent| {
            *restore_revision.borrow_mut() += 1;
            backup_text.set(event.target_unchecked_into::<HtmlTextAreaElement>().value());
            import_confirmation.set(String::new());
        })
    };

    let choose_backup_file = {
        let personal_data = personal_data.clone();
        let backup_text = backup_text.clone();
        let message = message.clone();
        let import_confirmation = import_confirmation.clone();
        let restore_revision = restore_revision.clone();
        Callback::from(move |_| {
            let revision = {
                let mut current = restore_revision.borrow_mut();
                *current += 1;
                *current
            };
            let backup_text = backup_text.clone();
            let message = message.clone();
            let import_confirmation = import_confirmation.clone();
            let personal_data = personal_data.clone();
            let restore_revision = restore_revision.clone();
            import_confirmation.set(String::new());
            spawn_local(async move {
                let result = personal_data.pick_backup_file().await;
                if *restore_revision.borrow() != revision {
                    return;
                }
                match result {
                    Ok(raw) if !raw.is_empty() => match personal_data.preview_backup(&raw) {
                        Ok(summary) => {
                            backup_text.set(raw);
                            import_confirmation.set(String::new());
                            message.set(format!(
                                "File validated: {summary}. Review before typing REPLACE."
                            ));
                        }
                        Err(error) => {
                            backup_text.set(String::new());
                            message.set(personal_data::error_message(error));
                        }
                    },
                    Ok(_) => {}
                    Err(error) => message.set(personal_data::error_message(error)),
                }
            });
        })
    };

    let preview = {
        let personal_data = personal_data.clone();
        let message = message.clone();
        let backup_text = backup_text.clone();
        Callback::from(move |_| {
            message.set(match personal_data.preview_backup(&backup_text) {
                Ok(text) => text,
                Err(error) => personal_data::error_message(error),
            })
        })
    };

    let import = {
        let personal_data = personal_data.clone();
        let message = message.clone();
        let backup_text = backup_text.clone();
        let import_confirmation = import_confirmation.clone();
        Callback::from(move |_| {
            if *import_confirmation != "REPLACE" || backup_text.trim().is_empty() {
                return;
            }
            let personal_data = personal_data.clone();
            let message = message.clone();
            let raw = (*backup_text).clone();
            import_confirmation.set(String::new());
            spawn_local(async move {
                message.set(match personal_data.import_backup(&raw).await {
                    Ok(text) => text,
                    Err(error) => personal_data::error_message(error),
                });
            });
        })
    };

    let on_import_confirm = {
        let import_confirmation = import_confirmation.clone();
        Callback::from(move |event: InputEvent| {
            import_confirmation.set(event.target_unchecked_into::<HtmlTextAreaElement>().value())
        })
    };

    let load_snapshot = {
        let personal_data = personal_data.clone();
        let backup_text = backup_text.clone();
        let message = message.clone();
        let import_confirmation = import_confirmation.clone();
        let restore_revision = restore_revision.clone();
        Callback::from(move |_| {
            let revision = {
                let mut current = restore_revision.borrow_mut();
                *current += 1;
                *current
            };
            let backup_text = backup_text.clone();
            let message = message.clone();
            let import_confirmation = import_confirmation.clone();
            let personal_data = personal_data.clone();
            let restore_revision = restore_revision.clone();
            import_confirmation.set(String::new());
            spawn_local(async move {
                let result = personal_data.read_snapshot().await;
                if *restore_revision.borrow() != revision {
                    return;
                }
                match result {
                    Ok(text) => {
                        backup_text.set(text);
                        import_confirmation.set(String::new());
                        message.set("Private snapshot loaded into the restore preview. Type REPLACE to apply it.".to_owned());
                    }
                    Err(error) => message.set(personal_data::error_message(error)),
                }
            });
        })
    };

    let save_snapshot = {
        let personal_data = personal_data.clone();
        let message = message.clone();
        Callback::from(move |_| {
            let message = message.clone();
            let personal_data = personal_data.clone();
            spawn_local(async move {
                message.set(match personal_data.save_snapshot().await {
                    Ok(text) => text,
                    Err(error) => personal_data::error_message(error),
                });
            });
        })
    };
    html! {
        <div
            data-component="personal-backup-panel"
            class="space-y-4"
        >
            <section
                data-component="personal-backup-export"
                class={PanelStyle::Standard.class()}
            >
                <h3
                    class={Typography::Heading.class()}
                >
                    {"Portable backup"}
                </h3>
                <p
                    class={Typography::BodyMuted.class()}
                >
                    {"Downloads a JSON backup of Word Sets and excluded vocabulary. Learning history is exported separately as DuckDB."}
                </p>
                <BackupExportActions
                    on_export={export}
                    on_save_snapshot={save_snapshot}
                    on_load_snapshot={load_snapshot}
                />
                <p
                    class={Typography::Caption.class()}
                >
                    {"A private snapshot stays on this browser and may be erased when site data is cleared. Download backups for protection against losing the device."}
                </p>
            </section>
            <section
                data-component="personal-backup-restore"
                class={PanelStyle::Standard.class()}
            >
                <h3
                    class={Typography::Heading.class()}
                >
                    {"Restore backup"}
                </h3>
                <p
                    class={Typography::BodyMuted.class()}
                >
                    {"Select a JSON backup file or paste its contents below. Preview it first. Restore replaces only the categories present in the backup and keeps unrelated data unchanged. Word Set IDs refer to the dictionary build used when they were saved; review mappings after replacing the dictionary."}
                </p>
                <Button
                    variant={ButtonVariant::Outline}
                    on_click={choose_backup_file}
                    data={DataAttributes::default().with("data-personal-select-backup-file", "")}
                >
                    {"Select JSON backup file"}
                </Button>
                <TextArea
                    value={(*backup_text).clone()}
                    on_input={on_backup_text}
                    class="min-h-28 w-full rounded-lg border border-line bg-raised p-3 font-mono text-xs"
                    placeholder="Paste personal backup JSON…"
                    data={DataAttributes::default().with("data-personal-import-text", "")}
                />
                <Button
                    variant={ButtonVariant::Outline}
                    on_click={preview}
                    data={DataAttributes::default().with("data-personal-preview", "")}
                >
                    {"Preview backup"}
                </Button>
                <label
                    class="block text-sm"
                    for="personal-import-confirm"
                >
                    {"Type REPLACE to enable restore"}
                </label>
                <TextArea
                    id="personal-import-confirm"
                    rows="1"
                    value={(*import_confirmation).clone()}
                    on_input={on_import_confirm}
                    style={FieldStyle::RaisedPadded}
                    data={DataAttributes::default().with("data-personal-import-confirm", "")}
                />
                <Button
                    disabled={*import_confirmation != "REPLACE" || backup_text.trim().is_empty()}
                    class="rounded-lg border border-line px-4 py-3 disabled:opacity-50"
                    on_click={import}
                    data={DataAttributes::default().with("data-personal-import", "")}
                >
                    {"Replace categories from backup"}
                </Button>
            </section>
        </div>
    }
}
