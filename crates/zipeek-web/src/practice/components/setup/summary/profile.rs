use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::TextField;

use zipeek_application::practice::PracticeExerciseOptions;
use zipeek_exercises::practice_draft::PracticeDraft;

#[derive(Properties, Clone, PartialEq)]
pub struct ProfileProps {
    pub draft: PracticeDraft,
    pub profile_name: String,
    pub profile_error: Option<String>,
    pub profile_saved_notice: Option<String>,
    pub loaded_profile: Option<PracticeProfile>,
    pub profile_advanced: bool,
    pub profile_options: PracticeExerciseOptions,
    pub on_profile_name: Callback<InputEvent>,
    pub on_save_profile: Callback<MouseEvent>,
}

use zipeek_application::practice::PracticeProfile;

#[function_component(PracticeSummaryProfile)]
pub fn practice_summary_profile(props: &ProfileProps) -> Html {
    let loaded = props.loaded_profile.as_ref();
    let unchanged = loaded.is_some_and(|profile| {
        PracticeProfile::capture(
            &profile.name,
            props.profile_advanced,
            &props.draft,
            props.profile_options,
        )
        .is_ok_and(|current| current == *profile)
    });
    let profile_name_changed =
        loaded.is_some_and(|profile| profile.name != props.profile_name.trim());
    let show_form = !unchanged || profile_name_changed;
    let heading = if loaded.is_some() {
        "Save changes to profile"
    } else {
        "Save this configuration"
    };
    let save_label = if loaded.is_some() && !profile_name_changed {
        "Update profile"
    } else {
        "Save profile"
    };

    html! {
        <div
            class="border-t border-line pt-3"
            data-practice-save-profile=""
        >
            {if let Some(profile) = loaded {
                html! {
                    <div
                        class="flex items-center gap-2 text-sm text-muted"
                        data-practice-profile-active=""
                    >
                        <Icon
                            data={IconData::LUCIDE_BOOKMARK}
                            width="18px"
                            height="18px"
                        />
                        <span>{format!("Using saved profile: {}", profile.name)}</span>
                    </div>
                }
            } else { Html::default() }}
            {if show_form {
                html! {
                    <details
                        class="group"
                        open={props.profile_error.is_some()}
                    >
                        <summary class="flex min-h-10 cursor-theme-pointer list-none items-center gap-2 font-semibold text-ink focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon
                                data={IconData::LUCIDE_BOOKMARK}
                                width="17px"
                                height="17px"
                            />
                            {heading}
                            <span
                                class="ml-auto text-muted transition-transform group-open:rotate-180"
                                aria-hidden="true"
                            >
                                <Icon
                                    data={IconData::LUCIDE_CHEVRON_DOWN}
                                    width="19px"
                                    height="19px"
                                />
                            </span>
                        </summary>
                        <div class="mt-2 flex flex-wrap items-center gap-2">
                            <label
                                class="sr-only"
                                for="practice-profile-name"
                            >{"Profile name"}</label>
                            <TextField
                                id="practice-profile-name"
                                maxlength="64"
                                value={props.profile_name.clone()}
                                on_input={props.on_profile_name.clone()}
                                placeholder="Profile name"
                                class="min-h-10 w-full max-w-sm rounded-lg border border-line bg-raised px-3 text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                            />
                            <Button
                                on_click={props.on_save_profile.clone()}
                                class="min-h-10 rounded-lg border border-line px-4 font-semibold"
                                data={DataAttributes::default().with("data-practice-profile-save", "")}
                            >
                                <span class="inline-flex items-center gap-2">
                                    <Icon
                                        data={IconData::LUCIDE_SAVE}
                                        width="17px"
                                        height="17px"
                                    />
                                    {save_label}
                                </span>
                            </Button>
                        </div>
                    </details>
                }
            } else { Html::default() }}
            {if let Some(error) = &props.profile_error {
                html! {
                    <p
                        role="alert"
                        data-practice-profile-error=""
                        class="text-sm text-danger"
                    >
                        {error.clone()}
                    </p>
                }
            } else { Html::default() }}
            {if let Some(notice) = props.profile_saved_notice.as_ref().filter(|_| unchanged) {
                html! {
                    <p
                        role="status"
                        data-practice-profile-saved=""
                        class="flex items-center gap-2 text-sm text-green-400"
                    >
                        <Icon
                            data={IconData::LUCIDE_CHECK}
                            width="18px"
                            height="18px"
                        />
                        {notice.clone()}
                    </p>
                }
            } else { Html::default() }}
        </div>
    }
}
