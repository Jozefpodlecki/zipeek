use yew::prelude::*;

use crate::appearance::manager::Preset;

#[derive(Properties, PartialEq)]
pub(crate) struct PalettePreviewProps {
    pub palette: Preset,
    #[prop_or_default]
    pub detailed: bool,
}

#[function_component(PalettePreview)]
pub(crate) fn palette_preview(props: &PalettePreviewProps) -> Html {
    let swatch_class = if props.detailed {
        "h-5 w-5 flex-none rounded-full border border-[var(--border)]"
    } else {
        "h-5 min-w-0 flex-1 rounded"
    };
    let swatches = html! {
        <div
            class={classes!(
                "flex",
                if props.detailed { "gap-2 px-1 pt-3" } else { "gap-1" },
            )}
            aria-hidden="true"
        >
            <span
                class={classes!(swatch_class, "bg-[var(--preview-primary)]")}
            />
            <span
                class={classes!(swatch_class, "bg-[var(--preview-secondary)]")}
            />
            <span
                class={classes!(swatch_class, "bg-[var(--preview-tertiary)]")}
            />
        </div>
    };

    html! {
        <div
            class={classes!(
                "palette-preview",
                "text-[var(--preview-primary)]",
                (!props.detailed).then_some("mb-2"),
            )}
            data-palette={props.palette.key()}
            aria-hidden="true"
        >
            {if props.detailed {
                html! {
                    <>
                        <div
                            class="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--preview-tertiary)]"
                        >
                            <div
                                class="flex h-6 items-center gap-1 border-b border-b-[color-mix(in_srgb,var(--preview-primary)_25%,transparent)] px-3"
                            >
                                <span
                                    class="h-2 w-2 rounded-full bg-[var(--preview-primary)]"
                                />
                                <span
                                    class="h-2 w-2 rounded-full bg-[var(--preview-secondary)]"
                                />
                                <span
                                    class="ml-2 text-[0.625rem] font-bold"
                                >
                                    {"Zipeek"}
                                </span>
                            </div>
                            <div
                                class="flex h-32 gap-2 p-3"
                            >
                                <div
                                    class="flex w-1/4 flex-col gap-2 rounded-md bg-[color-mix(in_srgb,var(--preview-secondary)_21%,transparent)] p-2"
                                >
                                    <span
                                        class="h-2 w-full rounded-full bg-[var(--preview-primary)]"
                                    />
                                    <span
                                        class="h-2 w-3/4 rounded-full bg-[color-mix(in_srgb,var(--preview-secondary)_56%,transparent)]"
                                    />
                                    <span
                                        class="h-2 w-3/4 rounded-full bg-[color-mix(in_srgb,var(--preview-secondary)_56%,transparent)]"
                                    />
                                </div>
                                <div
                                    class="flex min-w-0 flex-1 flex-col gap-2"
                                >
                                    <div
                                        class="flex h-12 flex-col gap-2 rounded-lg bg-[color-mix(in_srgb,var(--preview-secondary)_52%,transparent)] p-3"
                                    >
                                        <span
                                            class="h-2 w-3/4 rounded-full bg-[var(--preview-primary)]"
                                        />
                                        <span
                                            class="h-1.5 w-1/2 rounded-full bg-[var(--preview-tertiary)]"
                                        />
                                    </div>
                                    <div
                                        class="grid flex-1 grid-cols-3 gap-2"
                                    >
                                        {for (0..3).map(|index| html! {
                                            <div
                                                key={index}
                                                class="rounded-md bg-[color-mix(in_srgb,var(--preview-secondary)_44%,transparent)] p-2"
                                            >
                                                <span
                                                    class="block h-2 w-full rounded-full bg-[color-mix(in_srgb,var(--preview-primary)_56%,transparent)]"
                                                />
                                            </div>
                                        })}
                                    </div>
                                </div>
                            </div>
                        </div>
                        {swatches}
                    </>
                }
            } else {
                swatches
            }}
        </div>
    }
}
