use yew::prelude::*;

mod density;
mod display_mode;
mod presets;

use density::LayoutDensity;
use display_mode::DisplayMode;
use presets::ThemePresets;

#[function_component(AppearanceSettings)]
pub fn appearance_settings() -> Html {
    html! {
        <div
            class="space-y-4 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-6"
            data-settings-appearance=""
        >
            <div>
                <h2 class="text-xl font-semibold">
                    {"Appearance"}
                </h2>
                <p class="text-sm text-muted">
                    {"Color palette and light/dark display mode are independent settings."}
                </p>
            </div>
            <ThemePresets />
            <DisplayMode />
            <LayoutDensity />
        </div>
    }
}
