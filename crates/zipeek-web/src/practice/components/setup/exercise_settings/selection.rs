use super::widgets::*;
use crate::practice::state::setup_flow::PracticeSetupAction;
use yew::prelude::*;
use zipeek_application::practice::ExerciseOptionEdit;
use zipeek_core::practice::*;
use zipeek_exercises::{
    local_quiz::SelectionCounts,
    practice_draft::PracticeDraft,
};
use zipeek_ui::attributes::DataAttributes;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use zipeek_ui::input::*;

#[derive(Properties, PartialEq)]
pub struct SelectionSettingsProps {
    pub draft: PracticeDraft,
    pub counts: SelectionCounts,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub autoplay_audio: bool,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(SelectionSettings)]
pub fn selection_settings(props: &SelectionSettingsProps) -> Html {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let definition = match database.exercise_catalogue().require("multiple-choice") {
        Ok(definition) => definition,
        Err(error) => return html! { <p role="alert">{error.to_string()}</p> },
    };
    let configuration = &definition.configuration;
    let formats = configuration.options_for("formats");
    let on_edit = props.on_action.reform(PracticeSetupAction::EditOptions);
    html! {
        <ConfigPanel family={Some(AttrValue::from("multiple-choice"))}>
            <fieldset class="space-y-2">
                <legend class="font-semibold">
                    {"Question → answer"}
                </legend>
                <div class="overflow-x-auto">
                    <table
                        class="w-full min-w-80 table-fixed text-center text-xs"
                        data-selection-format-matrix=""
                    >
                        <thead>
                            <tr>
                                <th
                                    scope="col"
                                    class="text-left"
                                >
                                    {"Question"}
                                </th>
                                {for QuizModality::ALL.into_iter().map(|kind| html! {
                                    <th
                                        scope="col"
                                        class="py-2 font-medium"
                                    >
                                        {kind.label()}
                                    </th>
                                })}
                            </tr>
                        </thead>
                        <tbody>
                        {for QuizModality::ALL.into_iter().map(|prompt| html! {
                            <tr>
                                <th
                                    scope="row"
                                    class="py-2 text-left font-medium"
                                >
                                    {prompt.label()}
                                </th>
                                {for QuizModality::ALL.into_iter().map(|answer| {
                                    let variant = formats.iter().find_map(|option| {
                                        let variant = ExerciseVariant::from_seed_token(option.variant_code.as_deref()?)?;
                                        (variant.is_mcq() && variant.modalities() == (prompt, answer)).then_some((variant, option.title.as_str()))
                                    });
                                    html! {
                                        <td class="py-2">
                                            if let Some((variant, title)) = variant {
                                                <Checkbox
                                                    state={CheckState::from(props.draft.multiple_choice_formats.contains(&variant))}
                                                    label={title.to_owned()}
                                                    on_change={props.on_action.reform(move |_: bool| PracticeSetupAction::ToggleFormat(variant))}
                                                    data={DataAttributes::default().with("data-setup-choice", variant.seed_token())}
                                                />
                                            } else {
                                                <span
                                                    class="text-muted"
                                                    aria-label="Unavailable"
                                                >
                                                    {"—"}
                                                </span>
                                            }
                                        </td>
                                    }
                                })}
                            </tr>
                        })}
                        </tbody>
                    </table>
                </div>
                <p class="text-xs text-muted">
                    {"Formats vary between rounds. Images require eligible concrete vocabulary and a ready image service."}
                </p>
                if props.draft.multiple_choice_formats.is_empty() {
                    <p
                        role="status"
                        class="text-xs text-muted"
                    >
                        {"Choose at least one format."}
                    </p>
                }
            </fieldset>
            <div class="space-y-2 border-t border-line pt-3">
                <ConfigSwitch
                    label="Show Pinyin"
                    checked={props.show_pinyin}
                    on_change={on_edit.reform(ExerciseOptionEdit::SetSelectionShowPinyin)}
                />
                <ConfigSwitch
                    label="Pronunciation audio"
                    checked={props.play_hanzi_audio}
                    on_change={on_edit.reform(ExerciseOptionEdit::SetSelectionPlayHanziAudio)}
                />
                <ConfigSwitch
                    label="Autoplay audio"
                    checked={props.autoplay_audio}
                    on_change={on_edit.reform(ExerciseOptionEdit::SetSelectionAutoplayAudio)}
                />
            </div>
            <div class="space-y-3 border-t border-line pt-3">
                <p class="font-semibold">
                    {"Answer counts"}
                </p>
                {for [(QuizModality::Hanzi, "Text", "counts.text"), (QuizModality::Image, "Image", "counts.image"), (QuizModality::Audio, "Audio", "counts.audio")].into_iter().map(|(kind,label,parameter)| {
                    let selected = props.counts.for_answer(kind);
                    let choices = configuration.options_for(parameter).into_iter()
                        .filter_map(|option| {
                            let count = u8::try_from(option.integer_value?).ok()?;
                            Some(MultiSelectChoice {
                                id: option.option_code.clone().into(),
                                label: option.title.clone().into(),
                                selected: selected.contains(count),
                                on_toggle: on_edit.reform(move |()| ExerciseOptionEdit::ToggleSelectionCount(kind, count)),
                            })
                        })
                        .collect::<Vec<_>>();
                    html! {
                        <ConfigMultiSelect
                            label={label}
                            marker={ButtonMarker::None}
                            {choices}
                        />
                    }
                })}
            </div>
        </ConfigPanel>
    }
}
