use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::appearance::Preset;

#[derive(Properties, PartialEq)]
pub(super) struct PresetGridProps {
    pub preset: Preset,
    pub on_select: Callback<Preset>,
}

#[function_component(PresetGrid)]
pub(super) fn preset_grid(props: &PresetGridProps) -> Html {
    html! {
        <div class="grid gap-5 md:grid-cols-2 xl:grid-cols-3">
            {for Preset::ALL.into_iter().map(|preset| {
                let selected = preset == props.preset;
                let colors = preset.colors();
                let on_select = props.on_select.clone();
                let onclick = Callback::from(move |_: MouseEvent| on_select.emit(preset));
                let class = classes!(
                    "group", "rounded-2xl", "border-2", "p-3", "text-left", "transition-all",
                    "hover:-translate-y-0.5", "hover:shadow-xl", "focus-visible:outline-2",
                    "focus-visible:outline-offset-2", "focus-visible:outline-accent",
                    if selected { "border-accent bg-accent-soft" } else { "border-line bg-surface" },
                );
                html! {
                    <button key={preset.key()} type="button" data-theme-option={preset.key()}
                        aria-pressed={selected.to_string()} {onclick} {class}>
                        <PresetPreview {colors} />
                        <div class="flex items-center justify-between gap-3 px-1 pt-3">
                            <div>
                                <strong class="block text-base">{preset.name()}</strong>
                                <span class="text-sm text-muted">{preset.description()}</span>
                            </div>
                            {if selected {
                                html! {
                                    <span class="inline-flex items-center gap-1 rounded-full bg-brand-action px-2 py-1 text-xs font-bold text-white">
                                        <Icon data={IconData::LUCIDE_CHECK} width="12px" height="12px" />
                                        {"Selected"}
                                    </span>
                                }
                            } else {
                                Html::default()
                            }}
                        </div>
                        <div class="flex gap-2 px-1 pt-3" aria-hidden="true">
                            {for colors.into_iter().map(|color| html! {
                                <span class="size-5 rounded-full border border-line" style={format!("background:{color}")} />
                            })}
                        </div>
                    </button>
                }
            })}
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct PresetPreviewProps {
    colors: [&'static str; 3],
}

#[function_component(PresetPreview)]
fn preset_preview(props: &PresetPreviewProps) -> Html {
    let [primary, secondary, background] = props.colors;
    html! {
        <div class="overflow-hidden rounded-xl border border-line" style={format!("background:{background}; color:{primary};")}>
            <div class="flex h-6 items-center gap-1 border-b px-3" style={format!("border-color:{primary}40")}>
                <span class="size-2 rounded-full" style={format!("background:{primary}")} />
                <span class="size-2 rounded-full" style={format!("background:{secondary}")} />
                <span class="ml-2 text-[10px] font-bold">{"Zipeek"}</span>
            </div>
            <div class="flex h-32 gap-2 p-3">
                <div class="flex w-1/4 flex-col gap-2 rounded-md p-2" style={format!("background:{secondary}35")}>
                    <div class="h-2 w-full rounded-full" style={format!("background:{primary}")} />
                    <div class="h-2 w-3/4 rounded-full" style={format!("background:{secondary}90")} />
                    <div class="h-2 w-full rounded-full" style={format!("background:{secondary}90")} />
                </div>
                <div class="flex flex-1 flex-col gap-2">
                    <div class="flex h-12 flex-col gap-2 rounded-lg p-3" style={format!("background:{secondary}85")}>
                        <div class="h-2 w-2/3 rounded-full" style={format!("background:{primary}")} />
                        <div class="h-1.5 w-1/2 rounded-full" style={format!("background:{background}")} />
                    </div>
                    <div class="grid flex-1 grid-cols-3 gap-2">
                        {for (0..3).map(|_| html! {
                            <div class="rounded-md p-2" style={format!("background:{secondary}70")}>
                                <div class="h-2 rounded-full" style={format!("background:{primary}90")} />
                            </div>
                        })}
                    </div>
                </div>
            </div>
        </div>
    }
}
