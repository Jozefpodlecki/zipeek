use web_sys::HtmlInputElement;
use yew::prelude::*;
use zipeek_ui::button::Button;
use zipeek_ui::display::FilterChip;
use zipeek_ui::input::*;
use zipeek_ui::layout::*;
use zipeek_ui::navigation::*;
use zipeek_ui::typography::Typography;

const OPTIONS: &[&str] = &["Hanzi", "Pinyin", "Grammar", "Vocabulary"];

#[function_component(InteractionExamples)]
pub fn interaction_examples() -> Html {
    let query = use_state(String::new);
    let open = use_state(|| false);
    let active = use_state(|| 0usize);
    let page = use_state(|| 0usize);
    let more_page = use_state(|| 0usize);
    let chip = use_state(|| true);
    let matches: Vec<&'static str> = OPTIONS
        .iter()
        .copied()
        .filter(|option| option.to_lowercase().contains(&query.to_lowercase()))
        .collect();
    let on_input = {
        let query = query.clone();
        let open = open.clone();
        let active = active.clone();
        Callback::from(move |event: InputEvent| {
            query.set(event.target_unchecked_into::<HtmlInputElement>().value());
            active.set(0);
            open.set(true);
        })
    };
    let on_choose = {
        let query = query.clone();
        let open = open.clone();
        let active = active.clone();
        Callback::from(move |choice: &'static str| {
            query.set(choice.to_owned());
            open.set(false);
            active.set(0);
        })
    };
    let on_keydown = {
        let open = open.clone();
        let active = active.clone();
        let matches = matches.clone();
        let choose = on_choose.clone();
        Callback::from(move |event: KeyboardEvent| match event.key().as_str() {
            "ArrowDown" | "ArrowUp" => {
                event.prevent_default();
                if !*open {
                    open.set(true);
                    active.set(0);
                } else if let Some(index) = wrapped_option(
                    *active,
                    matches.len(),
                    if event.key() == "ArrowDown" {
                        OptionDirection::Next
                    } else {
                        OptionDirection::Previous
                    },
                ) {
                    active.set(index);
                }
            }
            "Enter" if *open => {
                event.prevent_default();
                if let Some(choice) = matches.get(*active) {
                    choose.emit(*choice);
                }
            }
            "Escape" => open.set(false),
            _ => {}
        })
    };
    let on_focus = {
        let open = open.clone();
        Callback::from(move |_: FocusEvent| open.set(true))
    };
    let on_blur = {
        let open = open.clone();
        Callback::from(move |_: FocusEvent| open.set(false))
    };
    let on_page = {
        let page = page.clone();
        Callback::from(move |index| page.set(index))
    };
    let on_remove = {
        let chip = chip.clone();
        Callback::from(move |_: MouseEvent| chip.set(false))
    };
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>{"Selection and navigation"}</h4>
            <Combobox
                id="gallery-search"
                label="Example suggestion search"
                class="w-full rounded-lg border border-line bg-raised px-3 py-2"
                value={(*query).clone()}
                expanded={*open}
                controls="gallery-options"
                active_id={(*open && *active < matches.len()).then(|| AttrValue::from(format!("gallery-option-{}", *active)))}
                placeholder="Search examples…"
                autocomplete="off"
                {on_input}
                {on_keydown}
                {on_focus}
                {on_blur}
            />
            if *open {
                <OptionList
                    id="gallery-options"
                    class="max-h-40 overflow-auto rounded-lg border border-line p-1"
                    label="Example suggestions"
                >
                    {for matches.iter().enumerate().map(|(index, choice)| {
                        let choice = *choice;
                        let on_select = on_choose.reform(move |_: MouseEvent| choice);
                        html! { <li key={choice}><ListOption id={format!("gallery-option-{index}")} selected={*active == index} preserve_focus=true {on_select}
                            class={classes!("w-full", "rounded-lg", "px-3", "py-2", "text-left", "aria-selected:bg-accent-soft")}><>{choice}</></ListOption></li> }
                    })}
                    if matches.is_empty() { <li class="p-2 text-sm text-muted">{"No matching examples"}</li> }
                </OptionList>
            }
            <Pagination
                position={PagePosition { index: *page, count: 5 }}
                label="Example pagination"
                mode={PaginationMode::FirstLast}
                class="flex items-center gap-2"
                button_class="grid size-9 place-items-center rounded-lg border border-line disabled:opacity-50"
                on_change={on_page}
            />
            <Pagination
                position={PagePosition { index: *more_page, count: *more_page + 1 }}
                has_more={true}
                label="Example pagination with more pages available"
                class="flex items-center gap-2"
                button_class="grid size-9 place-items-center rounded-lg border border-line disabled:opacity-50"
                on_change={Callback::from(move |index| more_page.set(index))}
            />
            if *chip { <FilterChip label="HSK 3" {on_remove} /> }
            else { <Button on_click={Callback::from(move |_: MouseEvent| chip.set(true))} class="text-sm text-accent">{"Restore filter"}</Button> }
        </Panel>
    }
}
