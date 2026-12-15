use crate::app::{browse_presentation_defaults, browse_presentation_example};
use crate::dictionary::LexicalEntryFields;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::preferences::{
    LexicalFieldSetting, LexicalPresentationChange, LexicalPresentationProfile, PresentationDirection,
};
use zipeek_plugin_web::contexts::preferences::use_preferences_store;
use zipeek_plugin_web::presentation::InlineError;
use zipeek_services::preferences::{PreferencesError, PreferencesStore};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{Button, ButtonVariant, IconButton};
use zipeek_ui::input::{CheckState, Checkbox};
use zipeek_ui::typography::Typography;

struct PresentationEditorState {
    profile: LexicalPresentationProfile,
    error: Option<PreferencesError>,
}

impl PresentationEditorState {
    fn new(store: &PreferencesStore) -> Self {
        match store.read_checked() {
            Ok(preferences) => Self {
                profile: preferences.presentation.lexical_browse(browse_presentation_defaults()),
                error: None,
            },
            Err(error) => Self {
                profile: LexicalPresentationProfile::resolve(browse_presentation_defaults(), None),
                error: Some(error),
            },
        }
    }

    fn change(&self, store: &PreferencesStore, change: LexicalPresentationChange) -> Self {
        let mut profile = self.profile.clone();
        match store.update(|preferences| {
            profile = preferences.presentation.change_lexical_browse(
                browse_presentation_defaults(),
                change,
            );
        }) {
            Ok(()) => Self { profile, error: None },
            Err(error) => Self {
                profile: self.profile.clone(),
                error: Some(error),
            },
        }
    }
}

#[function_component(PresentationSettings)]
pub fn presentation_settings() -> Html {
    let store = use_preferences_store();
    let state = use_state(|| PresentationEditorState::new(&store));
    let on_change = {
        let state = state.clone();
        Callback::from(move |change: LexicalPresentationChange| {
            state.set(state.change(&store, change));
        })
    };
    let profile = &state.profile;
    let on_reset = on_change.reform(|_: MouseEvent| LexicalPresentationChange::Reset);
    html! {
        <section data-settings-presentation="" class="min-w-0 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-6">
            <h2 class={Typography::Subheading.class()}>{"Presentation"}</h2>
            <p class="mt-2 text-sm text-muted">
                {"Choose which linguistic information appears in the application and in which order."}
            </p>
            <h3 class="mt-6 text-lg font-semibold">{"Lexical entries"}</h3>
            <h4 class="mt-3 font-semibold">{"Browse results"}</h4>
            <p class="mt-1 text-sm text-muted">
                {"The primary written form stays first. Other fields appear when enabled and available. Changes are saved immediately."}
            </p>
            <div class="mt-3 flex min-w-0 flex-col gap-2" aria-label="Browse presentation fields">
                {for profile.fields().iter().map(|setting| html! {
                    <PresentationFieldRow key={setting.field().key()} setting={*setting}
                        can_move_earlier={profile.can_move(setting.field(), PresentationDirection::Earlier)}
                        can_move_later={profile.can_move(setting.field(), PresentationDirection::Later)}
                        on_change={on_change.clone()} />
                })}
            </div>
            <div class="mt-6 space-y-2" data-presentation-preview="">
                <h4 class={Typography::Heading.class()}>{"Live preview"}</h4>
                <p class={Typography::Caption.class()}>{"Illustrative entry, not a dictionary record."}</p>
                <div class="rounded-xl border border-line bg-canvas px-3 py-2">
                    <LexicalEntryFields descriptor={browse_presentation_example()} profile={(*profile).clone()} />
                </div>
            </div>
            if let Some(error) = &state.error {
                <div class="mt-3">
                    <InlineError message="Could not access presentation preferences" code="PRESENTATION_PREFERENCES" details={error.to_string()} />
                </div>
            }
            <div class="mt-4">
                <Button variant={ButtonVariant::CompactSecondary} on_click={on_reset}
                    data={DataAttributes::default().with("data-presentation-reset", "")}>
                    {"Restore product defaults"}
                </Button>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct PresentationFieldRowProps {
    setting: LexicalFieldSetting,
    can_move_earlier: bool,
    can_move_later: bool,
    on_change: Callback<LexicalPresentationChange>,
}

#[function_component(PresentationFieldRow)]
fn presentation_field_row(props: &PresentationFieldRowProps) -> Html {
    let field = props.setting.field();
    let on_visibility = props.on_change.reform(move |visible| {
        LexicalPresentationChange::Visibility(field, visible)
    });
    let on_earlier = props.on_change.reform(move |_: MouseEvent| {
        LexicalPresentationChange::Move(field, PresentationDirection::Earlier)
    });
    let on_later = props.on_change.reform(move |_: MouseEvent| {
        LexicalPresentationChange::Move(field, PresentationDirection::Later)
    });
    let earlier_label = format!("Move {} earlier", field.label());
    let later_label = format!("Move {} later", field.label());
    html! {
        <div data-presentation-setting={field.key()} class="flex min-w-0 flex-wrap items-center justify-between gap-2 rounded-lg border border-line p-2">
            <label class="flex min-w-0 flex-1 items-center gap-2 text-sm">
                <Checkbox state={CheckState::from(props.setting.visible())} disabled={field.required()}
                    on_change={on_visibility} label={field.label()}
                    data={DataAttributes::default().with("data-presentation-visibility", field.key())} />
                <span class="min-w-0 break-words">{field.label()}</span>
            </label>
            <div class="flex shrink-0 gap-1">
                <IconButton variant={ButtonVariant::CompactIconOutline} icon={IconData::LUCIDE_CHEVRON_UP}
                    label={earlier_label} disabled={!props.can_move_earlier} on_click={on_earlier}
                    data={DataAttributes::default().with("data-presentation-earlier", field.key())} />
                <IconButton variant={ButtonVariant::CompactIconOutline} icon={IconData::LUCIDE_CHEVRON_DOWN}
                    label={later_label} disabled={!props.can_move_later} on_click={on_later}
                    data={DataAttributes::default().with("data-presentation-later", field.key())} />
            </div>
        </div>
    }
}
