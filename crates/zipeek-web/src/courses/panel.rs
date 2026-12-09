use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon,IconData};
use zipeek_core::material::{AcquisitionKind,MaterialSet,MaterialSetId};
use zipeek_db::world::MaterialPreview;
use super::use_material_repository;
use crate::speech::ListenButton;

#[derive(Properties,PartialEq)]
pub struct SetPanelProps {
    pub set: MaterialSet,
    pub acquired: bool,
    pub pending: bool,
    pub available: bool,
    pub on_acquire: Callback<MaterialSetId>,
}
#[function_component(SetPanel)]
pub fn set_panel(props:&SetPanelProps)->Html {
    let repository=use_material_repository();
    let page=use_state_eq(||0_u32);
    let rows=use_state(||None::<Result<Vec<MaterialPreview>,String>>);
    let retry=use_state_eq(||0_u32);
    {
        let rows=rows.clone();
        use_effect_with((repository,props.set.id.clone(),*page,*retry),move |(repository,id,page,_)| {
            rows.set(None);
            let cancelled=Rc::new(Cell::new(false));let flag=cancelled.clone();let repo=repository.clone();let id=id.clone();let offset=*page*24;
            spawn_local(async move {let result=repo.material_previews(&id,offset,24).await.map_err(|e|e.to_string());if !flag.get(){rows.set(Some(result));}});
            move || cancelled.set(true)
        });
    }
    let acquire={let id=props.set.id.clone();let cb=props.on_acquire.clone();Callback::from(move |_|cb.emit(id.clone()))};
    let prev={let page=page.clone();Callback::from(move |_|page.set((*page).saturating_sub(1)))};
    let next={let page=page.clone();Callback::from(move |_|page.set(*page+1))};
    let retry_click={let retry=retry.clone();Callback::from(move |_|retry.set((*retry).wrapping_add(1)))};
    let label=if props.acquired {"Acquired"}else if props.pending {"Acquiring"}else{"Acquire material"};
    html!{<section class="space-y-2 border-b border-line pb-3">
    <div class="flex items-center justify-between gap-2"><h3 class="font-semibold text-sm">{&props.set.title}</h3><button type="button" title={label} aria-label={label} disabled={props.acquired||props.pending||!props.available} onclick={acquire} class="grid size-9 shrink-0 place-items-center rounded-lg border border-line text-accent hover:bg-raised disabled:opacity-60"><Icon data={if props.acquired{IconData::LUCIDE_CHECK}else{IconData::LUCIDE_PLUS}} width="18px"/></button></div>
    {match &*rows {
        None=>html!{<div role="status" class="text-sm text-muted">{"Loading…"}</div>},
        Some(Err(error))=>html!{<div role="alert" class="text-sm">{error}<button type="button" onclick={retry_click} class="ml-2 text-accent" title="Retry" aria-label="Retry"><Icon data={IconData::LUCIDE_REFRESH_CW} width="16px"/></button></div>},
        Some(Ok(items))=>html!{<div class="space-y-2">{for items.iter().map(|item|html!{<div class="rounded-lg bg-raised p-2 text-sm"><div class="flex items-center justify-between gap-2"><strong class="text-base break-words">{&item.label}</strong>{if matches!(item.membership.kind,AcquisitionKind::Vocabulary|AcquisitionKind::Character){html!{<ListenButton hanzi={item.label.clone()} pinyin={Some(AttrValue::from(item.pronunciation.clone()))} compact=true/>}}else{Html::default()}}</div>{if !item.pronunciation.is_empty(){html!{<div class="text-accent">{&item.pronunciation}</div>}}else{Html::default()}}<div class="text-muted">{&item.explanation}</div>{if !item.example.is_empty(){html!{<div class="mt-1">{&item.example}<div class="text-muted">{&item.translation}</div></div>}}else{Html::default()}}</div>})}</div>}
    }}
    {if props.set.member_count>24{html!{<div class="flex justify-end gap-1"><button type="button" aria-label="Previous material page" title="Previous material page" disabled={*page==0} onclick={prev} class="p-2 disabled:opacity-30"><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="16px"/></button><button type="button" aria-label="Next material page" title="Next material page" disabled={(*page+1)*24>=props.set.member_count} onclick={next} class="p-2 disabled:opacity-30"><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16px"/></button></div>}}else{Html::default()}}
    </section>}
}
