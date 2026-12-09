use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::{AcquisitionKind, MaterialSet, MaterialSetId};
use zipeek_db::learning::material_progress::MaterialProgress;

use crate::app::{Route, use_required_navigator};

const ACTION_CLASSES: &str = "grid size-9 shrink-0 place-items-center rounded-lg border border-line text-accent cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:cursor-default disabled:opacity-50";

#[derive(Properties, PartialEq)]
pub struct SetPanelProps {
    pub set: MaterialSet,
    pub acquired: bool,
    pub pending: bool,
    pub available: bool,
    pub progress: Option<MaterialProgress>,
    pub on_acquire: Callback<MaterialSetId>,
}

fn material_icon(kind: AcquisitionKind) -> (IconData, &'static str, &'static str) {
    match kind {
        AcquisitionKind::Vocabulary => (IconData::LUCIDE_BOOK_OPEN, "Word set", "words"),
        AcquisitionKind::Character => (IconData::LUCIDE_PENCIL, "Character set", "characters"),
        AcquisitionKind::Grammar => (IconData::LUCIDE_FILE_TEXT, "Grammar set", "patterns"),
        AcquisitionKind::Radical => (IconData::LUCIDE_PUZZLE, "Radical set", "radicals"),
        AcquisitionKind::Pinyin => (IconData::LUCIDE_VOLUME_2, "Pinyin set", "items"),
    }
}

#[function_component(SetPanel)]
pub fn set_panel(props: &SetPanelProps) -> Html {
    let navigator = use_required_navigator();
    let open_practice = {
        let id = props.set.id.clone();
        Callback::from(move |_: MouseEvent| {
            let source = format!("acquired:{id}");
            if let Err(error) =
                navigator.push_with_query(&Route::PracticeSetup, &[("source", source.as_str())])
            {
                log::error!("Could not open acquired material: {error}");
            }
        })
    };
    let acquire = {
        let id = props.set.id.clone();
        let callback = props.on_acquire.clone();
        Callback::from(move |_: MouseEvent| callback.emit(id.clone()))
    };
    let (icon, kind, units) = material_icon(props.set.kind);
    let (action_icon, action_label) = if props.acquired {
        (IconData::LUCIDE_CHECK, "Acquired")
    } else if props.pending {
        (IconData::LUCIDE_REFRESH_CW, "Acquiring")
    } else {
        (IconData::LUCIDE_PLUS, "Acquire set")
    };
    let count = props.progress.as_ref().map_or_else(
        || format!("{} {units}", props.set.member_count),
        |progress| {
            format!(
                "{} / {} {units} learned",
                progress.learned_items, progress.total_items
            )
        },
    );
    html! {
        <article data-component="world-material-set" data-material-set={props.set.id.to_string()}
            class="flex items-start gap-3 rounded-lg border border-line bg-surface p-3">
            <div class="grid size-11 shrink-0 place-items-center rounded-lg bg-accent-soft text-accent" title={kind} aria-label={kind}>
                <Icon data={icon} width="24px" height="24px" />
            </div>
            <div class="min-w-0 flex-1 space-y-1">
                <h3 class="text-sm font-semibold leading-snug wrap-break-word">{&props.set.title}</h3>
                <p class="text-xs text-muted tabular-nums" data-material-learned={props.progress.as_ref().map(|p| p.learned_items.to_string())}
                    data-material-total={props.set.member_count.to_string()}>{count}</p>
            </div>
            <div class="flex shrink-0 flex-col gap-1">
                <button type="button" title={action_label} aria-label={action_label}
                    disabled={props.acquired || props.pending || !props.available} onclick={acquire} class={ACTION_CLASSES}>
                    <Icon data={action_icon} width="18px" height="18px"
                        class={if props.pending { "animate-spin motion-reduce:animate-none" } else { "" }} />
                </button>
                if props.acquired && props.set.kind == AcquisitionKind::Vocabulary {
                    <button type="button" title="Practice acquired vocabulary" aria-label="Practice acquired vocabulary"
                        onclick={open_practice} class={ACTION_CLASSES}>
                        <Icon data={IconData::LUCIDE_PLAY} width="18px" height="18px" />
                    </button>
                }
            </div>
        </article>
    }
}

#[derive(Properties, PartialEq)]
pub struct SetPaginationProps {
    pub page: u32,
    pub pages: u32,
    pub pending: bool,
    pub on_page: Callback<u32>,
}

#[function_component(SetPagination)]
pub fn set_pagination(props: &SetPaginationProps) -> Html {
    let previous = props.page.saturating_sub(1);
    let next = props.page.saturating_add(1);
    let on_previous = props.on_page.reform(move |_: MouseEvent| previous);
    let on_next = props.on_page.reform(move |_: MouseEvent| next);
    if props.pages <= 1 {
        return Html::default();
    }
    html! {
        <nav aria-label="Material set pages" data-component="world-set-pagination"
            class="flex shrink-0 items-center justify-center gap-3 border-t border-line pt-2">
            <button type="button" class={ACTION_CLASSES} title="Previous set page" aria-label="Previous set page"
                disabled={props.pending || props.page == 0} onclick={on_previous}>
                <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" />
            </button>
            <span class="text-xs tabular-nums text-muted" aria-live="polite">{format!("{} / {}", props.page + 1, props.pages)}</span>
            <button type="button" class={ACTION_CLASSES} title="Next set page" aria-label="Next set page"
                disabled={props.pending || next >= props.pages} onclick={on_next}>
                <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
            </button>
        </nav>
    }
}
