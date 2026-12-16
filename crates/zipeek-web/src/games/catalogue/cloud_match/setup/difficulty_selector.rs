use super::state::{CloudSetupState, SetupAction};
use yew::prelude::*;
use zipeek_exercises::cloud_match::Difficulty;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct DifficultySelectorProps {
    pub setup: UseReducerHandle<CloudSetupState>,
}

#[function_component(DifficultySelector)]
pub fn difficulty_selector(props: &DifficultySelectorProps) -> Html {
    let setup = props.setup.clone();
    html! {
        <div class="space-y-2">
            <p class={Typography::Heading.class()}>{"Difficulty"}</p>
            <div class="grid grid-cols-3 gap-2">
                {for [(Difficulty::Calm, "Calm"), (Difficulty::Normal, "Normal"), (Difficulty::Storm, "Storm")].into_iter().map(|(difficulty, label)| {
                    let selected = setup.difficulty == difficulty;
                    let on_select = {
                        let setup = setup.clone();
                        Callback::from(move |_| setup.dispatch(SetupAction::Difficulty(difficulty)))
                    };
                    let difficulty_classes = classes!("rounded-lg", "border", "px-3", "py-3", if selected {"border-brand-action"} else {"border-line"}, if selected {"bg-brand-action"} else {""}, if selected {"text-white"} else {""});
                    html! {
                        <Segment
                            selected={selected}
                            class={difficulty_classes}
                            on_select={on_select}
                        >
                            <>
                                {label}
                            </>
                        </Segment>
                    }
                })}
            </div>
        </div>
    }
}
