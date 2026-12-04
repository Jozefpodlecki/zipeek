use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstructionIcon {
    Exercise(&'static str),
    Speak,
}

#[derive(Properties, PartialEq)]
pub struct ExerciseInstructionProps {
    pub icon: InstructionIcon,
    pub text: AttrValue,
}

#[function_component(ExerciseInstruction)]
pub(super) fn exercise_instruction(props: &ExerciseInstructionProps) -> Html {
    use crate::practice::components::descriptor::descriptor;
    let icon = match props.icon {
        InstructionIcon::Exercise(id) => {
            descriptor(id).map_or(IconData::LUCIDE_LIST, |entry| entry.icon)
        }
        InstructionIcon::Speak => IconData::LUCIDE_MIC,
    };
    html! {
        <div class="flex items-center gap-3" data-practice-instruction="">
            <span class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent" aria-hidden="true">
                <Icon data={icon} width="22" height="22" />
            </span>
            <p class="font-medium text-ink">{&props.text}</p>
        </div>
    }
}
