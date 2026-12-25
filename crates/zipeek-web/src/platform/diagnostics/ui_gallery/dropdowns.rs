use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::{attributes::DataAttributes, button::*, input::*, typography::Typography};

#[function_component(DropdownExamples)]
pub fn dropdown_examples() -> Html {
    let value = use_state_eq(|| AttrValue::from("auto"));
    let local = use_state_eq(|| (AttrValue::default(), None::<AttrValue>));
    let options = vec![
        SelectOption { icon: Some(IconData::LUCIDE_CPU), description: Some("Infer device placement".into()), ..SelectOption::new("auto", "Automatic") },
        SelectOption { disabled: true, ..SelectOption::new("unavailable", "Unavailable") },
        SelectOption::new("manual", "Manual"),
    ];
    let on_change = { let value = value.clone(); Callback::from(move |next: AttrValue| value.set(next)) };
    let on_query_change = { let local = local.clone(); Callback::from(move |query: AttrValue| local.set((query, None))) };
    let on_select = { let local = local.clone(); Callback::from(move |option: SelectOption| local.set((option.label, Some(option.value)))) };
    html! {
        <section
            class="space-y-3 min-w-0"
            data-gallery-dropdowns="true"
            data-gallery-local-query={local.0.clone()}
        >
            <h4 class={Typography::Heading.class()}> {"Custom dropdowns"} </h4>
            <SelectField
                label="Device placement"
                options={options.clone()}
                value={Some((*value).clone())}
                on_change={on_change.clone()}
                data={DataAttributes::default().with("data-gallery-select", "standard")}
            />
            <SelectField
                label="Disabled select"
                options={options.clone()}
                value={Some(AttrValue::from("auto"))}
                disabled=true
                on_change={Callback::noop()}
            />
            <SelectField
                label="Required select"
                options={options}
                invalid=true
                placeholder="Choose a provider…"
                on_change={Callback::noop()}
                data={DataAttributes::default().with("data-gallery-select", "required")}
            />
            <SelectField
                label="Empty select"
                options={Vec::<SelectOption>::new()}
                on_change={Callback::noop()}
            />
            <SelectField
                label="Long option list"
                options={(1..=40).map(|n| SelectOption::new(n, format!("Option {n}"))).collect::<Vec<_>>()}
                on_change={on_change}
            />
            <Autocomplete
                label="Language"
                placeholder="Search languages…"
                suggestions={AutocompleteOptions::Local(vec![SelectOption::new("zh", "Mandarin"), SelectOption::new("ja", "Japanese"), SelectOption::new("ko", "Korean")])}
                query={local.0.clone()}
                value={local.1.clone()}
                {on_query_change}
                {on_select}
                min_chars={1}
                data={DataAttributes::default().with("data-gallery-autocomplete", "local")}
            />
            <RemoteAutocompleteExample />
            <GroupedAutocompleteExample />
        </section>
    }
}

#[function_component(RemoteAutocompleteExample)]
fn remote_autocomplete_example() -> Html {
    let selection = use_state_eq(|| (AttrValue::default(), None::<AttrValue>));
    let suggestions = use_state_eq(|| AutocompleteOptions::Pending { query: AttrValue::default(), options: Vec::new() });
    let on_query_change = { let selection = selection.clone(); Callback::from(move |query: AttrValue| selection.set((query, None))) };
    let on_select = { let selection = selection.clone(); Callback::from(move |option: SelectOption| selection.set((option.label, Some(option.value)))) };
    let publish_current = {
        let query = selection.0.clone();
        let suggestions = suggestions.clone();
        Callback::from(move |_| suggestions.set(AutocompleteOptions::Remote {
            query: query.clone(), options: vec![SelectOption::new("hanzi", "Hanzi")],
        }))
    };
    let publish_stale = {
        let suggestions = suggestions.clone();
        Callback::from(move |_| suggestions.set(AutocompleteOptions::Remote {
            query: "obsolete".into(), options: vec![SelectOption::new("stale", "Stale result")],
        }))
    };
    let publish_error = {
        let query = selection.0.clone();
        let suggestions = suggestions.clone();
        Callback::from(move |_| suggestions.set(AutocompleteOptions::Failed {
            query: query.clone(), options: Vec::new(), message: "Suggestions unavailable".into(),
        }))
    };
    html! {
        <div
            class="space-y-2"
            data-gallery-remote-autocomplete="true"
            data-gallery-remote-query={selection.0.clone()}
        >
            <Autocomplete
                label="Remote suggestions example"
                placeholder="Type a query…"
                suggestions={(*suggestions).clone()}
                query={selection.0.clone()}
                value={selection.1.clone()}
                {on_query_change}
                {on_select}
                min_chars={1}
                data={DataAttributes::default().with("data-gallery-autocomplete", "remote")}
            />
            <div class="flex flex-wrap gap-2">
                <Button
                    variant={ButtonVariant::SmallOutline}
                    on_click={publish_current}
                    data={DataAttributes::default().with("data-gallery-publish", "current")}
                >{"Publish matching results"}</Button>
                <Button
                    variant={ButtonVariant::SmallOutline}
                    on_click={publish_stale}
                    data={DataAttributes::default().with("data-gallery-publish", "stale")}
                >{"Publish obsolete results"}</Button>
                <Button
                    variant={ButtonVariant::SmallOutline}
                    on_click={publish_error}
                    data={DataAttributes::default().with("data-gallery-publish", "error")}
                >{"Publish error"}</Button>
            </div>
        </div>
    }
}

#[function_component(GroupedAutocompleteExample)]
fn grouped_autocomplete_example() -> Html {
    let query = use_state_eq(|| AttrValue::from("学"));
    let included = use_state_eq(|| vec![AttrValue::from("study")]);
    let mut options = [("study", "学习", "study"), ("student", "学生", "student"), ("school", "学校", "school")]
        .into_iter().map(|(id, label, meaning)| {
            let mut option = SelectOption::new(id, label);
            let member = included.iter().any(|value| value == &AttrValue::from(id));
            option.disabled = member;
            option.group = Some(if member { "In this set" } else { "Add from dictionary" }.into());
            option.description = Some(meaning.into());
            option.trailing_icon = Some(if member { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_PLUS });
            option
        }).collect::<Vec<_>>();
    options.sort_by_key(|option| !option.disabled);
    let on_query_change = { let query = query.clone(); Callback::from(move |value: AttrValue| query.set(value)) };
    let on_select = { let included = included.clone(); Callback::from(move |option: SelectOption| {
        if !included.contains(&option.value) {
            let mut next = (*included).clone();
            next.push(option.value);
            included.set(next);
        }
    }) };
    html! {
        <Autocomplete label="Grouped persistent suggestions" query={(*query).clone()} suggestions={AutocompleteOptions::Local(options)}
            {on_query_change} {on_select} keep_open_on_select=true open_on_focus=true min_chars={1}
            data={DataAttributes::default().with("data-gallery-autocomplete", "grouped")} />
    }
}
