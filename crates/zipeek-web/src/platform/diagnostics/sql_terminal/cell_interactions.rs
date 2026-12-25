use crate::platform::browser::*;
use std::rc::Rc;
use zipeek_ui::button::*;

use serde_json::{Map, Value};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use zipeek_plugin_web::contexts::notifications::use_notification_service;

#[derive(Clone, PartialEq)]
pub struct SelectedCell {
    row_index: usize,
    column: String,
    row: Rc<Map<String, Value>>,
    anchor: NodeRef,
}

impl SelectedCell {
    fn value(&self) -> String {
        self.row
            .get(&self.column)
            .map(cell_text)
            .unwrap_or_default()
    }
}

fn cell_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "NULL".into(),
        other => other.to_string(),
    }
}

#[derive(Clone, PartialEq)]
enum Popup {
    Menu { x: i32, y: i32 },
    Inspector,
}

#[derive(Clone, Default, PartialEq)]
pub struct CellInteractionState {
    selected: Option<SelectedCell>,
    popup: Option<Popup>,
}

pub enum CellAction {
    Select(SelectedCell),
    Menu(SelectedCell, i32, i32),
    Inspect(SelectedCell),
    Close,
    Clear,
}

impl Reducible for CellInteractionState {
    type Action = CellAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut state = (*self).clone();
        match action {
            CellAction::Select(cell) => {
                state.selected = Some(cell);
                state.popup = None;
            }
            CellAction::Menu(cell, x, y) => {
                state.selected = Some(cell);
                state.popup = Some(Popup::Menu { x, y });
            }
            CellAction::Inspect(cell) => {
                state.selected = Some(cell);
                state.popup = Some(Popup::Inspector);
            }
            CellAction::Close => state.popup = None,
            CellAction::Clear => state = Self::default(),
        }
        Rc::new(state)
    }
}

#[hook]
pub fn use_cell_copy() -> Callback<String> {
    let clipboard = use_clipboard();
    let notifications = use_notification_service();
    Callback::from(move |text: String| {
        let clipboard = clipboard.clone();
        let notifications = notifications.clone();
        spawn_local(async move {
            match clipboard.write_text(&text).await {
                Ok(_) => notifications.success("Copied to clipboard"),
                Err(_) => notifications.error("Could not copy to clipboard"),
            }
        });
    })
}

#[derive(Properties, PartialEq)]
pub struct GridCellProps {
    pub row_index: usize,
    pub row: Rc<Map<String, Value>>,
    pub column: String,
    pub state: UseReducerHandle<CellInteractionState>,
    pub copy: Callback<String>,
}

#[function_component(GridCell)]
pub fn grid_cell(props: &GridCellProps) -> Html {
    let anchor = use_node_ref();
    let cell = SelectedCell {
        row_index: props.row_index,
        column: props.column.clone(),
        row: props.row.clone(),
        anchor: anchor.clone(),
    };
    let selected = props.state.selected.as_ref().is_some_and(|current| {
        current.row_index == cell.row_index && current.column == cell.column
    });
    let onclick = {
        let state = props.state.clone();
        let cell = cell.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(CellAction::Select(cell.clone())))
    };
    let ondblclick = {
        let state = props.state.clone();
        let cell = cell.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(CellAction::Inspect(cell.clone())))
    };
    let oncontextmenu = {
        let state = props.state.clone();
        let cell = cell.clone();
        Callback::from(move |event: MouseEvent| {
            event.prevent_default();
            if let Some(element) = cell.anchor.cast::<HtmlElement>() {
                let _ = element.focus();
            }
            state.dispatch(CellAction::Menu(
                cell.clone(),
                event.client_x(),
                event.client_y(),
            ));
        })
    };
    let onkeydown = {
        let state = props.state.clone();
        let cell = cell.clone();
        let copy = props.copy.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" {
                event.prevent_default();
                state.dispatch(CellAction::Clear);
            } else if (event.ctrl_key() || event.meta_key())
                && event.key().eq_ignore_ascii_case("c")
            {
                event.prevent_default();
                state.dispatch(CellAction::Select(cell.clone()));
                copy.emit(cell.value());
            } else if event.key() == "ContextMenu" || (event.shift_key() && event.key() == "F10") {
                event.prevent_default();
                let (x, y) = cell
                    .anchor
                    .cast::<HtmlElement>()
                    .map(|element| {
                        let rect = element.get_bounding_client_rect();
                        (rect.left() as i32, rect.bottom() as i32)
                    })
                    .unwrap_or((16, 16));
                state.dispatch(CellAction::Menu(cell.clone(), x, y));
            }
        })
    };
    html! {
        <td class="max-w-64 p-0 border-b border-line/60">
            <button
                type="button"
                ref={anchor}
                {onclick}
                {ondblclick}
                {oncontextmenu}
                {onkeydown}
                aria-pressed={selected.to_string()}
                title="Right-click for cell actions; double-click to inspect"
                class={classes!("block", "min-h-9", "w-full", "truncate", "px-3", "py-2", "text-left", "focus-visible:outline-2", "focus-visible:outline-accent", if selected { "bg-accent-soft" } else { "hover:bg-raised" })}
            >
                {cell.value()}
            </button>
        </td>
    }
}

#[derive(Properties, PartialEq)]
pub struct CellOverlayProps {
    pub state: UseReducerHandle<CellInteractionState>,
    pub copy: Callback<String>,
}

#[function_component(CellOverlay)]
pub fn cell_overlay(props: &CellOverlayProps) -> Html {
    let window = use_browser_window();
    let first = use_node_ref();
    {
        let first = first.clone();
        use_effect_with(props.state.popup.clone(), move |popup| {
            if popup.is_some() {
                if let Some(element) = first.cast::<HtmlElement>() {
                    let _ = element.focus();
                }
            }
        });
    }
    let (Some(cell), Some(popup)) = (&props.state.selected, &props.state.popup) else {
        return Html::default();
    };
    let close = {
        let state = props.state.clone();
        let anchor = cell.anchor.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(CellAction::Close);
            if let Some(element) = anchor.cast::<HtmlElement>() {
                let _ = element.focus();
            }
        })
    };
    let onkeydown = {
        let state = props.state.clone();
        let anchor = cell.anchor.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" {
                event.prevent_default();
                state.dispatch(CellAction::Close);
                if let Some(element) = anchor.cast::<HtmlElement>() {
                    let _ = element.focus();
                }
            }
        })
    };
    let copy_cell = {
        let copy = props.copy.clone();
        let value = cell.value();
        let close = close.clone();
        Callback::from(move |event: MouseEvent| {
            copy.emit(value.clone());
            close.emit(event);
        })
    };
    let copy_row = {
        let copy = props.copy.clone();
        let value = Value::Object((*cell.row).clone()).to_string();
        let close = close.clone();
        Callback::from(move |event: MouseEvent| {
            copy.emit(value.clone());
            close.emit(event);
        })
    };
    let inspect = {
        let state = props.state.clone();
        let cell = cell.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(CellAction::Inspect(cell.clone())))
    };
    let content = match popup {
        Popup::Menu { x, y } => {
            let width = window
                .inner_width()
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or(320.0) as i32;
            let height = window
                .inner_height()
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or(240.0) as i32;
            let x = (*x).clamp(8, (width - 208).max(8));
            let y = (*y).clamp(8, (height - 144).max(8));
            html! {
                <div
                    role="group"
                    aria-label="Cell actions"
                    {onkeydown}
                    style={format!("left:{x}px;top:{y}px")}
                    class="fixed z-[112] flex w-48 flex-col gap-1 rounded-lg border border-line bg-raised p-1.5 shadow-xl text-xs"
                >
                    <Button
                        node_ref={first.clone()}
                        on_click={copy_cell}
                        variant={ButtonVariant::MenuAction}
                    >
                        <Icon
                            data={IconData::LUCIDE_COPY}
                            width="14"
                            height="14"
                        />
                        {"Copy cell"}
                    </Button>
                    <Button
                        on_click={copy_row}
                        variant={ButtonVariant::MenuAction}
                    >
                        <Icon
                            data={IconData::LUCIDE_COPY}
                            width="14"
                            height="14"
                        />
                        {"Copy row as JSON"}
                    </Button>
                    <Button
                        on_click={inspect}
                        variant={ButtonVariant::MenuAction}
                    >
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="14"
                            height="14"
                        />
                        {"Inspect value"}
                    </Button>
                </div>
            }
        }
        Popup::Inspector => html! {
            <section
                role="dialog"
                aria-label="Full cell value"
                {onkeydown}
                class="fixed left-1/2 top-1/2 z-[112] w-[min(44rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 rounded-xl border border-line bg-raised p-4 shadow-xl"
            >
                <div class="flex items-center gap-2">
                    <strong class="min-w-0 flex-1 truncate text-sm">
                        {&cell.column}
                    </strong>
                    <IconButton
                        on_click={copy_cell}
                        title="Copy value"
                        label="Copy value"
                        class="grid size-8 place-items-center rounded-md border border-line hover:bg-accent-soft"
                        icon={IconData::LUCIDE_COPY}
                        width="15"
                        height="15"
                    />
                    <IconButton
                        node_ref={first.clone()}
                        on_click={close.clone()}
                        title="Close inspector"
                        label="Close inspector"
                        class="grid size-8 place-items-center rounded-md border border-line hover:bg-accent-soft"
                        icon={IconData::LUCIDE_X}
                        width="15"
                        height="15"
                    />
                </div>
                <pre class="mt-3 max-h-[60vh] overflow-auto whitespace-pre-wrap break-all text-xs select-text">
                    {cell.value()}
                </pre>
            </section>
        },
    };
    html! {
        <>
            <div
                class="fixed inset-0 z-[111]"
                onclick={close}
            />
            {content}
        </>
    }
}
