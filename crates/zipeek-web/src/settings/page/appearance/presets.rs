use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

use crate::appearance::*;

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
            "p-2",
            "min-w-0",
            "flex",
            "flex-col",
            "items-stretch",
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
            <Button
                key={preset.key()}
                pressed={active.to_string()}
                on_click={onclick}
                class={button_classes}
                data={DataAttributes::default().with("data-background-preset", preset.key())}
            >
                <img
                    src={format!("backgrounds/{}", preset.background())}
                    alt={format!("{}: {}", preset.name(), preset.description())}
                    loading="lazy"
                    decoding="async"
                    class="mb-2 aspect-[5/2] max-h-24 w-full rounded-lg object-cover"
                />
                <PalettePreview palette={preset} />
                <div class="flex min-w-0 flex-1 items-center justify-between gap-1">
                    <strong class="min-w-0 break-words">{preset.name()}</strong>
                    <span
                        aria-hidden="true"
                        data-cursor-preview={preset.key()}
                        class="theme-cursor-preview size-6 shrink-0 bg-contain bg-center bg-no-repeat"
                    />
                </div>
            </Button>
        }
    });
    html! {
        <>
            <h3 class={Typography::SmallHeading.class()}>
                {"Theme preset"}
            </h3>
            <div
                data-settings-theme-grid=""
                class="grid min-w-0 gap-2"
            >
                {for presets}
            </div>
        </>
    }
}
