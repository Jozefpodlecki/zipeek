use crate::app::*;
use crate::dictionary::LexicalEntryFields;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::preferences::*;
use zipeek_plugin_web::contexts::preferences::use_preferences_store;
use zipeek_plugin_web::presentation::InlineError;
use zipeek_services::preferences::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::navigation::*;
use zipeek_ui::typography::Typography;

struct PresentationEditorState {
    profile: LexicalPresentationProfile,
    error: Option<PreferencesError>,
}

impl PresentationEditorState {
    fn new(store: &PreferencesStore) -> Self {
        match store.read_checked() {
            Ok(preferences) => Self {
                profile: preferences
                    .presentation
                    .lexical_browse(browse_presentation_defaults(), browse_presentation_layout()),
                error: None,
            },
            Err(error) => Self {
                profile: LexicalPresentationProfile::resolve(
                    browse_presentation_defaults(),
                    None,
                    browse_presentation_layout(),
                ),
                error: Some(error),
            },
        }
    }

    async fn change(&self, store: &PreferencesStore, change: LexicalPresentationChange) -> Self {
        match store
            .update(|preferences| {
                preferences.presentation.change_lexical_browse(
                    browse_presentation_defaults(),
                    browse_presentation_layout(),
                    change,
                );
            })
            .await
        {
            Ok(()) => Self::new(store),
            Err(error) => Self {
                profile: Self::new(store).profile,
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
            let state = state.clone();
            let store = store.clone();
            spawn_local(async move {
                state.set(state.change(&store, change).await);
            });
        })
    };
    let profile = &state.profile;
    let on_reset = on_change.reform(|_: MouseEvent| LexicalPresentationChange::Reset);
    let on_layout = {
        let on_change = on_change.clone();
        Callback::from(move |value: AttrValue| {
            let layout = match value.as_str() {
                "horizontal" => PresentationLayout::Horizontal,
                "vertical" => PresentationLayout::Vertical,
                _ => return,
            };
            on_change.emit(LexicalPresentationChange::Layout(layout));
        })
    };
    html! {
        <section
            data-settings-presentation=""
            class="min-w-0 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-6"
        >
            <h2 class={Typography::Subheading.class()}>{"Presentation"}</h2>
            <h3 class="mt-4 text-lg font-semibold">{"Lexical entries"}</h3>
            <div class="mt-3 flex flex-wrap items-center justify-between gap-2">
                <h4 class="font-semibold">{"Browse results"}</h4>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    class="inline-flex items-center gap-2"
                    on_click={on_reset}
                    data={DataAttributes::default().with("data-presentation-reset", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_ROTATE_CCW}
                        width="16px"
                        height="16px"
                    />
                    {"Reset to defaults"}
                </Button>
            </div>
            <div class="mt-3 grid min-w-0 gap-4 xl:grid-cols-2">
                <div
                    class="flex min-w-0 flex-col gap-2"
                    aria-label="Browse presentation fields"
                >
                    {for profile.fields().iter().map(|setting| html! {
                        <PresentationFieldRow
                            key={setting.field().key()}
                            setting={*setting}
                            can_move_earlier={profile.can_move(setting.field(), PresentationDirection::Earlier)}
                            can_move_later={profile.can_move(setting.field(), PresentationDirection::Later)}
                            on_change={on_change.clone()}
                        />
                    })}
                </div>
                <div
                    class="min-w-0 space-y-3"
                    data-presentation-preview=""
                >
                    <h4 class={Typography::Heading.class()}>{"Live preview"}</h4>
                    <SegmentedControl
                        label="Layout"
                        options={vec![NavigationOption::new("horizontal", "Horizontal"), NavigationOption::new("vertical", "Vertical")]}
                        value={profile.layout().key()}
                        on_change={on_layout}
                        style={NavigationStyle::Outline}
                        data={DataAttributes::default().with("data-presentation-layout-control", "")}
                    />
                    <div class="rounded-xl border border-line bg-canvas px-3 py-2">
                        <LexicalEntryFields
                            descriptor={browse_presentation_example()}
                            profile={(*profile).clone()}
                        />
                    </div>
                </div>
            </div>
            if let Some(error) = &state.error {
                <div class="mt-3">
                    <InlineError
                        message="Could not access presentation preferences"
                        code="PRESENTATION_PREFERENCES"
                        details={error.to_string()}
                    />
                </div>
            }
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
    let on_visibility = props
        .on_change
        .reform(move |visible| LexicalPresentationChange::Visibility(field, visible));
    let on_earlier = props.on_change.reform(move |_: MouseEvent| {
        LexicalPresentationChange::Move(field, PresentationDirection::Earlier)
    });
    let on_later = props.on_change.reform(move |_: MouseEvent| {
        LexicalPresentationChange::Move(field, PresentationDirection::Later)
    });
    let earlier_label = format!("Move {} earlier", field.label());
    let later_label = format!("Move {} later", field.label());
    html! {
        <div
            data-presentation-setting={field.key()}
            class="flex min-w-0 flex-wrap items-center justify-between gap-2 rounded-lg border border-line p-2"
        >
            <label class="flex min-w-0 flex-1 items-center gap-2 text-sm">
                if field.required() {
                    <span
                        class="inline-flex size-5 shrink-0 items-center justify-center text-muted"
                        title="Required field"
                        data-presentation-required={field.key()}
                    >
                        <Icon
                            data={IconData::LUCIDE_LOCK}
                            width="16px"
                            height="16px"
                        />
                        <span class="sr-only">{"Required field"}</span>
                    </span>
                } else {
                    <Checkbox
                        state={CheckState::from(props.setting.visible())}
                        on_change={on_visibility}
                        label={field.label()}
                        data={DataAttributes::default().with("data-presentation-visibility", field.key())}
                    />
                }
                <span class="min-w-0 break-words">{field.label()}</span>
            </label>
            <div class="flex shrink-0 gap-1">
                <IconButton
                    variant={ButtonVariant::CompactIconOutline}
                    icon={IconData::LUCIDE_CHEVRON_UP}
                    label={earlier_label}
                    disabled={!props.can_move_earlier}
                    on_click={on_earlier}
                    data={DataAttributes::default().with("data-presentation-earlier", field.key())}
                />
                <IconButton
                    variant={ButtonVariant::CompactIconOutline}
                    icon={IconData::LUCIDE_CHEVRON_DOWN}
                    label={later_label}
                    disabled={!props.can_move_later}
                    on_click={on_later}
                    data={DataAttributes::default().with("data-presentation-later", field.key())}
                />
            </div>
        </div>
    }
}
