use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TimeWeaverBankTileProps {
    pub tile_index: usize,
    pub text: String,
    pub reading: String,
    pub font_class: String,
    pub show_pinyin: bool,
    pub disabled: bool,
    pub on_select: Callback<MouseEvent>,
    pub on_drag_start: Callback<DragEvent>,
    pub on_drag_end: Callback<DragEvent>,
}

#[function_component(TimeWeaverBankTile)]
pub fn time_weaver_bank_tile(props: &TimeWeaverBankTileProps) -> Html {
    html! {
        <button
            type="button"
            lang="zh-Hans"
            data-time-weaver-tile={props.tile_index.to_string()}
            data-action="choose-time-weaver-tile"
            disabled={props.disabled}
            draggable={(!props.disabled).to_string()}
            onclick={props.on_select.clone()}
            ondragstart={props.on_drag_start.clone()}
            ondragend={props.on_drag_end.clone()}
            class="flex min-h-16 cursor-theme-grab flex-col items-center justify-center gap-1 rounded-xl border border-line bg-raised px-2 py-2 font-semibold text-ink shadow-sm transition-all hover:border-accent hover:bg-surface active:cursor-theme-grabbing disabled:cursor-theme-default disabled:opacity-25 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
        >
            <span class={props.font_class.clone()}>{props.text.clone()}</span>
            {if props.show_pinyin {
                html! {
                    <span
                        lang="en"
                        class="text-xs font-normal text-muted"
                    >
                        {props.reading.clone()}
                    </span>
                }
            } else {
                Html::default()
            }}
        </button>
    }
}

#[derive(Properties, PartialEq)]
pub struct TimeWeaverAnswerTileProps {
    pub tile_index: usize,
    pub text: String,
    pub reading: String,
    pub font_class: String,
    pub show_pinyin: bool,
    pub reviewed: bool,
    pub on_remove: Callback<MouseEvent>,
    pub on_drag_start: Callback<DragEvent>,
    pub on_drag_end: Callback<DragEvent>,
    pub on_drag_over: Callback<DragEvent>,
    pub on_drop: Callback<DragEvent>,
}

#[function_component(TimeWeaverAnswerTile)]
pub fn time_weaver_answer_tile(props: &TimeWeaverAnswerTileProps) -> Html {
    html! {
        <button
            type="button"
            lang="zh-Hans"
            data-time-weaver-answer-tile={props.tile_index.to_string()}
            data-action="remove-time-weaver-tile"
            aria-label={format!("Remove {} from answer; drag to rearrange", props.text)}
            title="Click to remove or drag to rearrange"
            disabled={props.reviewed}
            draggable={(!props.reviewed).to_string()}
            onclick={props.on_remove.clone()}
            ondragstart={props.on_drag_start.clone()}
            ondragend={props.on_drag_end.clone()}
            ondragover={props.on_drag_over.clone()}
            ondrop={props.on_drop.clone()}
            class="flex cursor-theme-grab flex-col items-center gap-0.5 rounded-lg border border-accent/40 bg-surface px-2.5 py-1.5 font-semibold text-ink hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action active:cursor-theme-grabbing disabled:cursor-theme-default"
        >
            <span class={props.font_class.clone()}>{props.text.clone()}</span>
            {if props.show_pinyin {
                html! {
                    <span
                        lang="en"
                        class="text-xs font-normal text-muted"
                    >
                        {props.reading.clone()}
                    </span>
                }
            } else {
                Html::default()
            }}
        </button>
    }
}
