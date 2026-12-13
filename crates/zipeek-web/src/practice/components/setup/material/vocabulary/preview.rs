use yew::{Html, Properties, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_application::practice::MaterialResolution;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MaterialPreviewProps {
    pub resolution: Option<Result<MaterialResolution, String>>,
}

#[function_component(MaterialPreview)]
pub fn material_preview(props: &MaterialPreviewProps) -> Html {
    html! {
        <div class="min-w-0 max-w-full text-right" aria-live="polite" data-material-preview="">
            {match &props.resolution {
                None => html! { <span class="inline-flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_REFRESH_CW} width="15px" class="animate-spin motion-reduce:animate-none" />{"Resolving material..."}</span> },
                Some(Ok(resolution)) => html! {
                    <div>
                        if resolution.minimum_vocabulary > 0 {
                            <span class="inline-flex items-center gap-2 text-sm font-semibold"><Icon data={IconData::LUCIDE_LAYERS} width="17px" />{format!("{} matching words; {} eligible", resolution.matching_vocabulary, resolution.eligible_vocabulary)}</span>
                            <p class={Typography::Caption.class()}>{format!("Minimum eligible vocabulary: {}. Preparation pools may be bounded; candidates vary by round.", resolution.minimum_vocabulary)}</p>
                        }
                        if let Some(matching) = resolution.matching_builder_sentences {
                            <p class="text-sm font-semibold">{format!("Sentence Builder: {matching} saved sentences; {} compatible", resolution.builder_sentences.as_ref().map_or(0, |snapshot| snapshot.len()))}</p>
                        }
                        {for resolution.candidates.iter().filter(|candidate| candidate.exercise_id != "sentence-builder" || resolution.matching_builder_sentences.is_none()).map(|candidate| html! { <p class={Typography::Caption.class()}>{match candidate.available { Some(available) => format!("{}: {available} compatible candidates in the preparation pool (minimum {})", candidate.exercise_id, candidate.minimum), None => format!("{}: candidate availability checked during exercise preparation", candidate.exercise_id) }}</p> })}
                        {for resolution.failures.iter().map(|error| html! { <p class="text-sm text-danger break-words" role="alert">{error.to_string()}</p> })}
                    </div>
                },
                Some(Err(error)) => html! { <p class="text-sm text-danger break-words" role="alert">{error}</p> },
            }}
        </div>
    }
}
