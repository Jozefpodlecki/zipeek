use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SuggestionListProps {
    pub id: AttrValue,
    pub candidates: Vec<String>,
    pub active: Option<usize>,
    pub on_choose: Callback<usize>,
}

#[function_component(SuggestionList)]
pub fn suggestion_list(props: &SuggestionListProps) -> Html {
    let preserve_focus = Callback::from(|event: MouseEvent| event.prevent_default());
    html! {
        <div id={props.id.clone()} role="listbox" aria-label="Pinyin suggestions"
            data-pinyin-suggestions=""
            class="mt-1 grid max-h-32 grid-cols-5 gap-1 overflow-y-auto rounded-lg border border-line bg-surface p-1">
            {for props.candidates.iter().enumerate().map(|(index, candidate)| {
                let on_choose = props.on_choose.clone();
                let onclick = Callback::from(move |_: MouseEvent| on_choose.emit(index));
                let selected = props.active == Some(index);
                html! {
                    <button key={index} id={format!("{}-{index}", props.id)} type="button" role="option"
                        tabindex="-1" aria-selected={selected.to_string()} data-pinyin-candidate=""
                        class={classes!("min-w-0", "rounded-lg", "border", "border-line", "px-1", "py-1.5", "text-sm", "font-medium", "hover:bg-raised", selected.then_some("bg-accent-soft"))}
                        onmousedown={preserve_focus.clone()} {onclick}>
                        {candidate}
                    </button>
                }
            })}
        </div>
    }
}
