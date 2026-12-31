use yew::prelude::*;
use zipeek_core::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::ListOption;

#[derive(Properties, PartialEq)]
pub struct ResultRowProps {
    pub word: Word,
    pub selected: bool,
    pub active: bool,
}

#[function_component(ResultRow)]
pub fn result_row(props: &ResultRowProps) -> Html {
    let word = &props.word;
    let classes = classes!(
        "w-full",
        "rounded-lg",
        "border",
        "px-3",
        "py-2",
        "text-left",
        "transition-colors",
        "motion-reduce:transition-none",
        "focus-visible:outline-none",
        if props.selected {
            "border-accent"
        } else if props.active {
            "border-accent/70"
        } else {
            "border-line"
        },
        if props.selected {
            "bg-accent-soft"
        } else if props.active {
            "bg-brand-action/15"
        } else {
            "bg-raised"
        },
        props.selected.then_some("ring-1"),
        props.selected.then_some("ring-accent"),
        (!props.selected && !props.active).then_some("hover:border-accent/40"),
    );
    let badges = [
        word.hsk2_level.map(HskLevel::Hsk2),
        word.hsk3_level.map(HskLevel::Hsk3),
    ]
    .into_iter()
    .flatten()
    .map(|level| {
        html! {
            <span class="rounded border border-line px-1.5 text-[10px] text-muted">
                {level.badge_label()}
            </span>
        }
    });

    html! {
        <li class="list-none studio-result-entry">
            <ListOption
                id={format!("write-hanzi-suggestion-{}", word.id.as_i32())}
                data={DataAttributes::default().with("data-word-id", word.id.as_i32().to_string())}
                selected={props.selected}
                class={classes}
            >
                <strong
                    lang="zh-Hans"
                    class="block text-lg"
                >{&word.simplified}</strong>
                <span class="block text-xs text-muted">{&word.pinyin}</span>
                <span class="block line-clamp-2 text-xs text-muted">
                    {word.english.as_deref().unwrap_or("Meaning unavailable").replace('|', " · ")}
                </span>
                <span class="mt-1 flex flex-wrap gap-1">{for badges}</span>
            </ListOption>
        </li>
    }
}
