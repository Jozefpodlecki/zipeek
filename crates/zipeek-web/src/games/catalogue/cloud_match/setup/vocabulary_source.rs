use super::state::*;
use crate::word_sets::UserWordSet;
use yew::prelude::*;
use zipeek_ui::button::Button;
use zipeek_ui::input::*;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct VocabularySourceProps {
    pub setup: UseReducerHandle<CloudSetupState>,
    pub sets: Vec<UserWordSet>,
}

#[function_component(VocabularySource)]
pub fn vocabulary_source(props: &VocabularySourceProps) -> Html {
    let setup = props.setup.clone();
    let on_hsk = {
        let setup = setup.clone();
        Callback::from(move |_| setup.dispatch(SetupAction::Source("hsk".to_owned())))
    };
    let on_sets = {
        let setup = setup.clone();
        Callback::from(move |_| setup.dispatch(SetupAction::Source("sets".to_owned())))
    };
    let on_word_set = {
        let setup = setup.clone();
        Callback::from(move |value: AttrValue| {
            setup.dispatch(SetupAction::WordSet(value.to_string()));
        })
    };
    let hsk_classes = classes!(
        "rounded-lg",
        "px-4",
        "py-2",
        "font-semibold",
        if setup.source == "hsk" {
            "bg-brand-action"
        } else {
            "border"
        },
        if setup.source == "hsk" {
            "text-white"
        } else {
            "border-line"
        }
    );
    let sets_classes = classes!(
        "rounded-lg",
        "px-4",
        "py-2",
        "font-semibold",
        if setup.source == "sets" {
            "bg-brand-action"
        } else {
            "border"
        },
        if setup.source == "sets" {
            "text-white"
        } else {
            "border-line"
        }
    );
    html! {
        <div class="space-y-3">
            <div class={FlowStyle::WrappingRow.class()}>
                <Button
                    class={hsk_classes}
                    pressed={(setup.source == "hsk").to_string()}
                    on_click={on_hsk}
                >{"HSK vocabulary"}</Button>
                <Button
                    class={sets_classes}
                    pressed={(setup.source == "sets").to_string()}
                    on_click={on_sets}
                >{"My Word Sets"}</Button>
            </div>
            {if setup.source == "hsk" {
                html! { <HskSelector setup={setup.clone()} /> }
            } else {
                html! {
                    <div class="space-y-2">
                        <label
                            for="cloud-match-word-set"
                            class="font-semibold"
                        >{"Word Set"}</label>
                        <SelectField
                            id="cloud-match-word-set"
                            label="Word Set"
                            style={FieldStyle::RaisedPadded}
                            value={if setup.selected_set.is_empty() { props.sets.first().map(|set| AttrValue::from(set.id.to_string())) } else { Some(AttrValue::from(setup.selected_set.clone())) }}
                            on_change={on_word_set}
                            options={props.sets.iter().map(|set| SelectOption::new(set.id.clone(), format!("{} ({} words)", set.name, set.word_ids.len()))).collect::<Vec<_>>()}
                        />
                    </div>
                }
            }}
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct HskSelectorProps {
    setup: UseReducerHandle<CloudSetupState>,
}

#[function_component(HskSelector)]
fn hsk_selector(props: &HskSelectorProps) -> Html {
    let setup = props.setup.clone();
    html! {
        <div class="space-y-3">
            <p class={Typography::Heading.class()}>{"HSK standard"}</p>
            <div class="flex gap-2">
                {for [2u8, 3u8].into_iter().map(|standard| {
                    let selected = setup.standard == standard;
                    let on_select = {
                        let setup = setup.clone();
                        Callback::from(move |_| setup.dispatch(SetupAction::Standard(standard)))
                    };
                    let standard_classes = classes!("rounded-lg", "px-4", "py-2", if selected {"bg-brand-action"} else {"border"}, if selected {"text-white"} else {"border-line"});
                    html! {
                        <Segment
                            selected={selected}
                            class={standard_classes}
                            on_select={on_select}
                        >
                            <>
                                {format!("HSK {standard}.0")}
                            </>
                        </Segment>
                    }
                })}
            </div>
            <p class={Typography::Heading.class()}>{"Level"}</p>
            <div class={FlowStyle::WrappingRow.class()}>
                {for (1..=if setup.standard == 2 {6} else {7}).map(|level| {
                    let selected = setup.level == level;
                    let on_select = {
                        let setup = setup.clone();
                        Callback::from(move |_| setup.dispatch(SetupAction::Level(level)))
                    };
                    let level_classes = classes!("min-w-10", "rounded-lg", "border", "px-3", "py-2", if selected {"border-blue-500"} else {"border-line"}, if selected {"bg-brand-action"} else {""}, if selected {"text-white"} else {""});
                    html! {
                        <Segment
                            selected={selected}
                            class={level_classes}
                            on_select={on_select}
                        >
                            <>
                                {if level == 7 {"7–9".to_owned()} else {level.to_string()}}
                            </>
                        </Segment>
                    }
                })}
            </div>
        </div>
    }
}
