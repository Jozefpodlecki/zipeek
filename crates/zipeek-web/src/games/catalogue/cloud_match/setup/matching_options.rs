use super::state::{CloudSetupState, SetupAction};
use yew::prelude::*;
use zipeek_exercises::cloud_match::MatchMode;
use zipeek_ui::layout::GridStyle;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MatchingOptionsProps {
    pub setup: UseReducerHandle<CloudSetupState>,
}

#[function_component(MatchingOptions)]
pub fn matching_options(props: &MatchingOptionsProps) -> Html {
    let setup = props.setup.clone();
    html! {
        <div class="space-y-2">
            <p class={Typography::Heading.class()}>{"Matching mode"}</p>
            <div class={GridStyle::CompactThreeColumns.class()}>
                {for [
                    (MatchMode::HanziMeaning, "Hanzi ↔ Meaning"),
                    (MatchMode::HanziPinyin, "Hanzi ↔ Pinyin"),
                    (MatchMode::PinyinMeaning, "Pinyin ↔ Meaning"),
                ].into_iter().map(|(mode, label)| {
                    let selected = setup.mode == mode;
                    let on_select = {
                        let setup = setup.clone();
                        Callback::from(move |_| setup.dispatch(SetupAction::Mode(mode)))
                    };
                    let mode_classes = classes!("rounded-lg", "border", "px-3", "py-3", "text-sm", if selected {"border-brand-action"} else {"border-line"}, if selected {"bg-brand-action"} else {""}, if selected {"text-white"} else {""});
                    html! {
                        <Segment
                            selected={selected}
                            class={mode_classes}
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
