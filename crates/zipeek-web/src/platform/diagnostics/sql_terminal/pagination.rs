use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::SelectField;
use zipeek_ui::button::IconButton;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::IconData;

use crate::platform::diagnostics::TablePageSize;

#[derive(Properties, PartialEq)]
pub struct PaginationProps {
    pub page: usize,
    pub size: TablePageSize,
    pub total: u64,
    #[prop_or_default]
    pub busy: bool,
    pub on_page: Callback<usize>,
    pub on_size: Callback<TablePageSize>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(Pagination)]
pub fn pagination(props: &PaginationProps) -> Html {
    let size = props.size.rows() as u64;
    let last = (props.total.saturating_sub(1) / size) as usize;
    let start = (props.page as u64).saturating_mul(size);
    let end = start.saturating_add(size).min(props.total);
    let range = if props.total == 0 {
        "0 / 0".to_owned()
    } else {
        format!("{}–{} / {}", start + 1, end, props.total)
    };
    let on_size = {
        let on_size = props.on_size.clone();
        Callback::from(move |event: Event| {
            if let Some(select) = event.target_dyn_into::<HtmlSelectElement>() {
                if let Some(size) = TablePageSize::ALL
                    .into_iter()
                    .find(|size| size.rows().to_string() == select.value())
                {
                    on_size.emit(size);
                }
            }
        })
    };
    html! {
        <div class="flex shrink-0 flex-wrap items-center justify-between gap-2 text-xs text-muted" data-debug-pagination="">
            <SelectField
                label="Records per page"
                title="Records per page"
                disabled={props.busy}
                on_change={on_size}
                value={props.size.rows().to_string()}
                class="h-8 rounded-md border border-line bg-surface px-2 focus-visible:outline-2 focus-visible:outline-accent"
                data={DataAttributes::default().with("data-debug-page-size", "")}
            >
                {for TablePageSize::ALL.into_iter().map(|size| html! {
                    <option value={size.rows().to_string()} selected={props.size == size}>{size.rows()}</option>
                })}
            </SelectField>
            <span role="status" data-debug-table-page="">{range}</span>
            <div class="flex items-center gap-1">
                {props.children.clone()}
                {for [
                    ("First page", IconData::LUCIDE_CHEVRONS_LEFT, 0, props.page == 0),
                    ("Previous page", IconData::LUCIDE_CHEVRON_LEFT, props.page.saturating_sub(1), props.page == 0),
                    ("Next page", IconData::LUCIDE_CHEVRON_RIGHT, props.page.saturating_add(1), props.page >= last),
                    ("Last page", IconData::LUCIDE_CHEVRONS_RIGHT, last, props.page >= last),
                ].into_iter().map(|(label, icon, page, disabled)| {
                    let on_page = props.on_page.clone();
                    let onclick = Callback::from(move |_: MouseEvent| on_page.emit(page));
                    html! {
                        <IconButton on_click={onclick} label={label} title={label} disabled={disabled || props.busy} class="inline-flex size-8 items-center justify-center rounded-md border border-line disabled:opacity-35 focus-visible:outline-2 focus-visible:outline-accent" icon={icon} width="16" height="16" />
                    }
                })}
            </div>
        </div>
    }
}
