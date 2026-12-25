use yew::{Html, Properties, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_application::practice::MaterialResolution;
use zipeek_ui::feedback::*;

#[derive(Properties, PartialEq)]
pub struct MaterialPreviewProps {
    pub resolution: Option<Result<MaterialResolution, String>>,
    #[prop_or(true)]
    pub show_failures: bool,
}

#[function_component(MaterialPreview)]
pub fn material_preview(props: &MaterialPreviewProps) -> Html {
    let pending = props.resolution.is_none();
    let count = props.resolution.as_ref().and_then(|result| result.as_ref().ok())
        .and_then(|resolution| {
            if resolution.minimum_vocabulary > 0 {
                Some((resolution.eligible_vocabulary, "Eligible words"))
            } else {
                resolution.matching_builder_sentences.map(|_| (
                    resolution.builder_sentences.as_ref().map_or(0, |snapshot| snapshot.len()),
                    "Compatible saved sentences",
                ))
            }
        });
    html! {
        <div
            class="min-w-0 max-w-full text-left sm:text-right"
            aria-live="polite"
            aria-busy={pending.to_string()}
            data-material-preview=""
        >
            <span
                class="inline-flex min-h-6 min-w-24 items-center justify-end gap-2 text-sm font-semibold tabular-nums"
                data-material-count=""
            >
                <span
                    class="inline-flex size-5 shrink-0 items-center justify-center text-muted"
                    aria-hidden="true"
                >
                    if pending { <Spinner size={SpinnerSize::Small} /> }
                    else { <Icon data={IconData::LUCIDE_LAYERS} width="17px" /> }
                </span>
                if let Some((value, label)) = count {
                    <span title={label}>
                        <span class="sr-only">
                            {format!("{label}: ")}
                        </span>
                        <span data-material-count-value="">
                            {value}
                        </span>
                    </span>
                } else {
                    <span class="text-muted">
                        <span aria-hidden="true">
                            {"—"}
                        </span>
                        <span class="sr-only">
                            {if pending { "Resolving selected material" } else { "Material count unavailable" }}
                        </span>
                    </span>
                }
            </span>
            if props.show_failures {
                {match &props.resolution {
                    Some(Ok(resolution)) => html! {
                        <>
                            {for resolution.failures.iter().map(|error| html! {
                                <p
                                    class="text-sm text-danger break-words"
                                    role="alert"
                                >
                                    {error.to_string()}
                                </p>
                            })}
                        </>
                    },
                    Some(Err(error)) => html! {
                        <p
                            class="text-sm text-danger break-words"
                            role="alert"
                        >
                            {error}
                        </p>
                    },
                    None => Html::default(),
                }}
            }
        </div>
    }
}
