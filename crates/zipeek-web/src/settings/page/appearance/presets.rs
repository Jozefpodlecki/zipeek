use zipeek_ui::layout::{GridStyle, ResponsiveGrid};
use zipeek_ui::typography::Typography;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use yew::prelude::*;

use crate::appearance::{PalettePreview, Preset, use_appearance};

#[function_component(ThemePresets)]
pub fn theme_presets() -> Html {
    let appearance = use_appearance();

    let presets = Preset::ALL.into_iter().map(|preset| {
        let active = appearance.preset == preset;
        let choose = appearance.select_preset.clone();
        let onclick = Callback::from(move |_| choose.emit(preset));
        let button_classes = classes!(
            "rounded-xl",
            "border",
            "p-3",
            "text-left",
            "text-sm",
            "focus-visible:outline-2",
            "focus-visible:outline-offset-2",
            "focus-visible:outline-accent",
            if active {
                classes!("border-accent", "bg-accent-soft", "ring-1", "ring-accent/40")
            } else {
                classes!("border-line", "hover:bg-raised")
            },
        );
        html! {
            <Button key={preset.key()} pressed={active.to_string()} on_click={onclick} class={button_classes} data={DataAttributes::default().with("data-background-preset", preset.key())}>
                <img
                    src={format!("backgrounds/{}", preset.background())}
                    alt={format!("{}: {}", preset.name(), preset.description())}
                    loading="lazy"
                    decoding="async"
                    class="mb-2 h-24 w-full rounded-lg object-cover"
                />
                <PalettePreview palette={preset} />
                <div class="flex items-center justify-between gap-2">
                    <strong>{preset.name()}</strong>
                    <span aria-hidden="true" data-cursor-preview={preset.key()}
                        class="theme-cursor-preview size-8 shrink-0 bg-contain bg-center bg-no-repeat" />
                </div>
            </Button>
        }
    });
    html! {
        <>
            <h3 class={Typography::SmallHeading.class()}>
                {"Theme preset"}
            </h3>
            <ResponsiveGrid style={GridStyle::WideCatalogue}>
                {for presets}
            </ResponsiveGrid>
        </>
    }
}
