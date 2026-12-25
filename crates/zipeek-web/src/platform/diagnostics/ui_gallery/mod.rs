mod controls;
mod dropdowns;
mod exercise_interaction;
mod foundations;
mod interaction;
mod overlays;
mod presentation;
mod surfaces;

use controls::ControlExamples;
use foundations::FoundationExamples;
use interaction::InteractionExamples;
use overlays::OverlayExamples;
use presentation::PresentationExamples;
use surfaces::SurfaceExamples;
use yew::prelude::*;
use zipeek_ui::typography::Typography;

#[function_component(UiGallery)]
pub fn ui_gallery() -> Html {
    html! {
        <section
            class="space-y-4"
            data-component="ui-gallery"
            aria-label="Shared UI component gallery"
        >
            <header class="space-y-1">
                <h3 class={Typography::SectionTitle.class()}>{"Shared UI component gallery"}</h3>
                <p class={Typography::BodyMuted.class()}>{"Live components use the current theme. Examples are local to this page and do not write learning data."}</p>
            </header>
            <FoundationExamples />
            <ControlExamples />
            <dropdowns::DropdownExamples />
            <InteractionExamples />
            <exercise_interaction::ExerciseInteractionExamples />
            <PresentationExamples />
            <SurfaceExamples />
            <OverlayExamples />
        </section>
    }
}
