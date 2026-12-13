use yew::prelude::*;
use zipeek_ui::typography::Typography;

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
            class="min-w-0 space-y-4 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-6"
            data-settings-appearance=""
        >
            <div>
                <h2 class={Typography::Subheading.class()}>
                    {"Appearance"}
                </h2>
            </div>
            <ThemePresets />
            <DisplayMode />
            <LayoutDensity />
        </div>
    }
}
