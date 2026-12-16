use yew::prelude::*;
use zipeek_ui::{
    attributes::DataAttributes,
    layout::{ActivityFrame, ActivityFrameSize, ActivityVisual},
};

use super::instruction::{ExerciseInstruction, InstructionIcon};

#[derive(Properties, PartialEq)]
pub struct ExerciseSurfaceProps {
    pub icon: InstructionIcon,
    pub instruction: AttrValue,
    #[prop_or_default]
    pub stimulus: Html,
    #[prop_or_default]
    pub visual: Option<ActivityVisual>,
    #[prop_or_default]
    pub size: ActivityFrameSize,
    #[prop_or_default]
    pub translucent: bool,
    #[prop_or_default]
    pub embedded: bool,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ExerciseSurface)]
pub fn exercise_surface(props: &ExerciseSurfaceProps) -> Html {
    let heading = if props.instruction.trim().is_empty() {
        Html::default()
    } else {
        html! {
            <ExerciseInstruction
                icon={props.icon}
                text={props.instruction.clone()}
            />
        }
    };
    html! {
        <ActivityFrame heading={heading} stimulus={props.stimulus.clone()} visual={props.visual.clone()} size={props.size} embedded={props.embedded} translucent={props.translucent}
            data={DataAttributes::default().with("data-practice-exercise-surface", "")}>
            {for props.children.iter()}
        </ActivityFrame>
    }
}
