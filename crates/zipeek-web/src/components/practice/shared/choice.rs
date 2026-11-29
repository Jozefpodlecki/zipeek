use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(crate) struct PracticeChoiceProps {
    pub name: AttrValue,
    pub test_id: AttrValue,
    pub label: AttrValue,
    pub checked: bool,
    pub on_select: Callback<()>,
}

#[function_component(PracticeChoice)]
pub(crate) fn practice_choice(props: &PracticeChoiceProps) -> Html {
    let on_select = props.on_select.clone();
    let onchange = Callback::from(move |_: Event| on_select.emit(()));
    html! {
        <label class="flex min-h-11 cursor-pointer items-center gap-3 rounded-lg border border-line bg-raised p-3 text-sm text-ink">
            <input
                type="radio"
                name={props.name.clone()}
                checked={props.checked}
                {onchange}
                data-practice-choice={props.test_id.clone()}
                class="size-5 accent-brand-action"
            />
            <span>{props.label.clone()}</span>
        </label>
    }
}
