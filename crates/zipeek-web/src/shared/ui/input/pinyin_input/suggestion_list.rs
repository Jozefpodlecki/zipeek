use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::*;

#[derive(Properties, PartialEq)]
pub struct SuggestionListProps {
    pub id: AttrValue,
    pub candidates: Vec<String>,
    pub active: Option<usize>,
    pub on_choose: Callback<usize>,
}

#[function_component(SuggestionList)]
pub fn suggestion_list(props: &SuggestionListProps) -> Html {
    html! {
        <OptionList
            id={props.id.clone()}
            kind={OptionListKind::Block}
            label="Pinyin suggestions"
            data={DataAttributes::default().with("data-pinyin-suggestions", "")}
            class="mt-1 grid max-h-32 grid-cols-5 gap-1 overflow-y-auto rounded-lg border border-line bg-surface p-1"
        >
            {for props.candidates.iter().enumerate().map(|(index, candidate)| {
                let on_choose = props.on_choose.clone();
                let onclick = Callback::from(move |_: MouseEvent| on_choose.emit(index));
                let selected = props.active == Some(index);
                html! {
                    <ListOption key={index} id={format!("{}-{index}", props.id)} selected={selected} data={DataAttributes::default().with("data-pinyin-candidate", "")}
                        class={classes!("min-w-0", "rounded-lg", "border", "border-line", "px-1", "py-1.5", "text-sm", "font-medium", "hover:bg-raised", selected.then_some("bg-accent-soft"))}
                        preserve_focus=true on_select={onclick}>
                        <>{candidate}</>
                    </ListOption>
                }
            })}
        </OptionList>
    }
}
