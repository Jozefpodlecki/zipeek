use zipeek_ui::typography::Typography;
use crate::home::WordSpotlight;
use yew::prelude::*;

use super::{LexicalCriteria, LexicalFilterPicker};

#[function_component(Discover)]
pub fn discover() -> Html {
    let criteria = use_state_eq(LexicalCriteria::default);
    let on_change = {
        let criteria = criteria.clone();
        Callback::from(move |value: LexicalCriteria| criteria.set(value))
    };
    html! {
        <main data-component="discover-page" class="mx-auto flex w-full max-w-2xl flex-col gap-3 py-3">
            <header class="flex items-center justify-between gap-3">
                <h1 class={Typography::Subheading.class()}>{"Discover"}</h1>
                <LexicalFilterPicker criteria={(*criteria).clone()} {on_change} />
            </header>
            <WordSpotlight compact={true} criteria={(*criteria).clone()} />
        </main>
    }
}
