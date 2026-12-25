use super::state::*;
use yew::prelude::*;
use zipeek_exercises::cloud_match::SpawnMode;
use zipeek_ui::input::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct SpawnSelectorProps {
    pub setup: UseReducerHandle<CloudSetupState>,
}

#[function_component(SpawnSelector)]
pub fn spawn_selector(props: &SpawnSelectorProps) -> Html {
    let setup = props.setup.clone();
    let on_hint = {
        let setup = setup.clone();
        Callback::from(move |checked: bool| {
            setup.dispatch(SetupAction::HighlightPartner(checked));
        })
    };
    html! {
        <>
            <div
                class="space-y-2"
                data-cloud-match-spawn-mode=""
            >
                <p class={Typography::Heading.class()}>{"Cloud arrival"}</p>
                <div class="grid grid-cols-2 gap-2">
                    {for [(SpawnMode::Waves, "Waves"), (SpawnMode::Continuous, "Continuous")].into_iter().map(|(spawn, label)| {
                        let selected = setup.spawn == spawn;
                        let on_select = {
                            let setup = setup.clone();
                            Callback::from(move |_| setup.dispatch(SetupAction::Spawn(spawn)))
                        };
                        let spawn_classes = classes!("rounded-lg", "border", "px-3", "py-3", if selected {"border-brand-action"} else {"border-line"}, if selected {"bg-brand-action"} else {""}, if selected {"text-white"} else {""});
                        html! {
                            <Segment
                                selected={selected}
                                class={spawn_classes}
                                on_select={on_select}
                            >
                                <>
                                    {label}
                                </>
                            </Segment>
                        }
                    })}
                </div>
                <p class={Typography::Caption.class()}>
                    {if setup.spawn == SpawnMode::Continuous {
                        "A new pair enters when you match one. Existing clouds continue drifting."
                    } else {
                        "Match three pairs before the next wave enters."
                    }}
                </p>
            </div>
            <div
                class="space-y-2"
                data-cloud-match-hint-option=""
            >
                <label class="flex cursor-theme-pointer items-start gap-3 rounded-lg border border-line bg-raised px-4 py-3">
                    <Checkbox
                        state={CheckState::from(setup.highlight_partner)}
                        on_change={on_hint}
                    />
                    <span class="space-y-1">
                        <span class="block font-semibold">{"Highlight matching cloud"}</span>
                        <span class="block text-xs text-muted">{"When you select a cloud, its matching partner glows until your next choice. A learner aid; no automatic match."}</span>
                    </span>
                </label>
            </div>
        </>
    }
}
