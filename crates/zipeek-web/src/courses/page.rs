use super::{use_courses_world,map::WorldMap,panel::SetPanel};
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState, Loader};
use yew::prelude::*;
use yew_icons::{Icon,IconData};

#[function_component(CoursesPage)]
pub fn courses_page() -> Html {
    let world = use_courses_world();
    let escape={let select=world.select.clone();Callback::from(move |event:KeyboardEvent|{if event.key()=="Escape"{event.stop_propagation();select.emit(None);}})};
    let close={let select=world.select.clone();Callback::from(move |_|select.emit(None))};
    let acquired=world.state.acquisitions.as_ref().and_then(|r|r.as_ref().ok());
    let content = match &world.state.inventory {
        None => html! { <Loader /> },
        Some(Err(details)) => html! {
            <ErrorState error={ErrorPresentation {
                title: "Courses could not be loaded".into(), message: "Try loading your material again.".into(),
                code: "courses-world-load", details: Some(details.clone()), recovery: ErrorRecovery::Retry,
            }} on_retry={world.retry.clone()} />
        },
        Some(Ok(inventory)) => {
            let owned = inventory.features.iter().filter(|f| f.set_count>0 && acquired.is_some_and(|ids| inventory.links.iter().filter(|link|link.feature_id==f.id).all(|link|ids.contains(&link.set_id)))).map(|f|f.id.clone()).collect::<std::collections::BTreeSet<_>>();
            html! {<WorldMap features={inventory.features.clone()} owned={owned} selected={world.state.selection.clone()} on_select={world.select.clone()}/>}
        },
    };
    let status = match &world.state.inventory { None => "loading", Some(Err(_)) => "failed", Some(Ok(_)) => "ready" };
    let title=world.state.inventory.as_ref().and_then(|r|r.as_ref().ok()).and_then(|i|i.features.iter().find(|f|Some(&f.id)==world.state.selection.as_ref())).map(|f|f.title.clone()).unwrap_or_default();
    html! {
        <div data-component="courses-world" data-state={status} class="relative h-full min-h-0 w-full overflow-hidden" aria-label="Courses">
            {content}
            {if world.state.selection.is_some(){html!{<aside onkeydown={escape} aria-label="Selected location" data-component="world-material-panel" class="absolute right-2 top-2 bottom-2 w-[min(360px,calc(100%_-_16px))] overflow-auto rounded-xl border border-line bg-surface p-3 shadow-lg">
            <div class="mb-3 flex items-center justify-between gap-2"><h2 class="font-semibold">{title}</h2><button type="button" title="Close" aria-label="Close location" onclick={close} class="grid size-8 shrink-0 place-items-center rounded-md hover:bg-raised"><Icon data={IconData::LUCIDE_X} width="18px"/></button></div>
            {if let Some(error)=&world.state.acquisition_error{html!{<div role="alert" class="mb-2 text-sm">{error}</div>}}else{Html::default()}}
            {if let Some(Err(error))=&world.state.acquisitions{html!{<div role="alert" class="mb-2 text-sm">{error}</div>}}else{Html::default()}}
            {match &world.state.details{None=>html!{<Loader/>},Some(Err(error))=>html!{<div role="alert" class="text-sm">{error}</div>},Some(Ok(sets))=>html!{<div class="space-y-3">{for sets.iter().map(|set|html!{<SetPanel key={set.id.to_string()} set={set.clone()} acquired={acquired.is_some_and(|ids|ids.contains(&set.id))} available={acquired.is_some()} pending={world.state.acquiring.contains(&set.id)} on_acquire={world.acquire.clone()}/>})}</div>}}}
            </aside>}}else{Html::default()}}
        </div>
    }
}
