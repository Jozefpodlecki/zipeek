use super::state::*;
use yew::prelude::*;
use zipeek_exercises::cloud_match::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct SessionOptionsProps {
    pub setup: UseReducerHandle<CloudSetupState>,
}

#[function_component(SessionOptions)]
pub fn session_options(props: &SessionOptionsProps) -> Html {
    let setup = props.setup.clone();
    html! {
        <>
            <div
                class="space-y-2"
                data-cloud-match-game-length=""
            >
                <p class={Typography::Heading.class()}>{"Game length"}</p>
                <div class="grid grid-cols-4 gap-2">
                    {for [(GameLength::Fixed(10), "10"), (GameLength::Fixed(20), "20"), (GameLength::Fixed(30), "30"), (GameLength::Endless, "Endless")].into_iter().map(|(length, label)| {
                        let selected = setup.length == length;
                        let on_select = {
                            let setup = setup.clone();
                            Callback::from(move |_| setup.dispatch(SetupAction::Length(length)))
                        };
                        let length_classes = classes!("rounded-lg", "border", "px-2", "py-3", "text-sm", if selected {"border-brand-action"} else {"border-line"}, if selected {"bg-brand-action"} else {""}, if selected {"text-white"} else {""});
                        html! {
                            <Segment
                                selected={selected}
                                class={length_classes}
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
            <div
                class="space-y-2"
                data-cloud-match-life-limit=""
            >
                <p class={Typography::Heading.class()}>{"Lives"}</p>
                <div class="grid grid-cols-4 gap-2">
                    {for [(LifeLimit::Fixed(1), "1"), (LifeLimit::Fixed(2), "2"), (LifeLimit::Fixed(3), "3"), (LifeLimit::Endless, "Endless")].into_iter().map(|(lives, label)| {
                        let selected = setup.lives == lives;
                        let on_select = {
                            let setup = setup.clone();
                            Callback::from(move |_| setup.dispatch(SetupAction::Lives(lives)))
                        };
                        let lives_classes = classes!("rounded-lg", "border", "px-2", "py-3", "text-sm", if selected {"border-brand-action"} else {"border-line"}, if selected {"bg-brand-action"} else {""}, if selected {"text-white"} else {""});
                        html! {
                            <Segment
                                selected={selected}
                                class={lives_classes}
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
        </>
    }
}
