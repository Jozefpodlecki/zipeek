use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

use zipeek_plugin_web::contexts::appearance::Preset;
use crate::appearance::palette_preview::PalettePreview;

#[derive(Properties, PartialEq)]
pub struct PresetGridProps {
    pub preset: Preset,
    pub on_select: Callback<Preset>,
}

#[function_component(PresetGrid)]
pub fn preset_grid(props: &PresetGridProps) -> Html {
    html! {
        <div class="grid gap-5 md:grid-cols-2 xl:grid-cols-3">
            {for Preset::ALL.into_iter().map(|preset| {
                let selected = preset == props.preset;
                let on_select = props.on_select.clone();
                let onclick = Callback::from(move |_: MouseEvent| on_select.emit(preset));
                let class = classes!(
                    "group", "rounded-2xl", "border-2", "p-3", "text-left", "transition-all",
                    "hover:-translate-y-0.5", "hover:shadow-xl", "focus-visible:outline-2",
                    "focus-visible:outline-offset-2", "focus-visible:outline-accent",
                    if selected { classes!("border-accent", "bg-accent-soft") } else { classes!("border-line", "bg-surface") },
                );
                html! {
                    <Segment
                        key={preset.key()}
                        selected={selected}
                        on_select={onclick}
                        class={class}
                        data={DataAttributes::default().with("data-theme-option", preset.key())}
                    >
                        <PalettePreview palette={preset} detailed=true />
                        <div class="flex items-center justify-between gap-3 px-1 pt-3">
                            <div>
                                <div class="flex items-center gap-2">
                                    <strong class="block text-base">{preset.name()}</strong>
                                    <span
                                        aria-hidden="true"
                                        data-cursor-preview={preset.key()}
                                        class="theme-cursor-preview size-8 shrink-0 bg-contain bg-center bg-no-repeat"
                                    />
                                </div>
                                <span class={Typography::BodyMuted.class()}>{preset.description()}</span>
                            </div>
                            {if selected {
                                html! {
                                    <span class="inline-flex items-center gap-1 rounded-full bg-brand-action px-2 py-1 text-xs font-bold text-white">
                                        <Icon
                                            data={IconData::LUCIDE_CHECK}
                                            width="12px"
                                            height="12px"
                                        />
                                        {"Selected"}
                                    </span>
                                }
                            } else {
                                Html::default()
                            }}
                        </div>
                    </Segment>
                }
            })}
        </div>
    }
}
