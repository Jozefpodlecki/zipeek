use yew::prelude::*;

use crate::dictionary::browse::BrowseResults;
use crate::dictionary::browse::BrowseSearchForm;

#[function_component(Browse)]
pub fn browse() -> Html {
    html! {
        <section
            data-component="browse-page"
            data-browse=""
            class="mx-auto flex w-full max-w-6xl flex-col gap-5 px-1 py-2"
        >
            <div
                class="flex min-w-0 flex-col gap-4"
            >
                <BrowseSearchForm />
                <BrowseResults />
            </div>

        </section>
    }
}
