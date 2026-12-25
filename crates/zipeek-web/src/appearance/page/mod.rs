use zipeek_ui::typography::Typography;
mod density_selector;
mod preset_grid;

use yew::prelude::*;

use zipeek_plugin_web::contexts::appearance::use_appearance;
use density_selector::DensitySelector;
use preset_grid::PresetGrid;

#[function_component(ThemesPage)]
pub fn themes_page() -> Html {
    let appearance = use_appearance();

    html! {
        <section
            data-component="themes-page"
            class="mx-auto flex w-full max-w-7xl flex-col gap-7 py-4"
        >
            <header class="flex flex-wrap items-end justify-between gap-5">
                <div class="space-y-2">
                    <h1 class="text-3xl font-bold tracking-tight">{"Themes"}</h1>
                    <p class="text-muted">{"Choose a color palette and the spacing that feels right for you."}</p>
                </div>
                <DensitySelector
                    density={appearance.density}
                    on_select={appearance.select_density.clone()}
                />
            </header>
            <PresetGrid
                preset={appearance.preset}
                on_select={appearance.select_preset.clone()}
            />
            <p class={Typography::BodyMuted.class()}>
                {"Changes apply immediately and are stored on this device. The top-bar light/dark toggle remains available; Chinese character fonts are managed separately under Settings."}
            </p>
        </section>
    }
}
