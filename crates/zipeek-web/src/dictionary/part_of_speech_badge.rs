use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PartOfSpeechBadgesProps {
    pub codes: Vec<String>,
}

#[function_component(PartOfSpeechBadges)]
pub fn part_of_speech_badges(props: &PartOfSpeechBadgesProps) -> Html {
    if props.codes.is_empty() {
        return Html::default();
    }
    html! {
        <span class="mt-1 flex flex-wrap justify-center gap-1" aria-label="Part of speech">
            {for props.codes.iter().map(|code| html! {
                <span class="rounded-md border border-line bg-raised px-2 py-0.5 text-xs font-medium text-muted capitalize">
                    {code.replace('_', " ")}
                </span>
            })}
        </span>
    }
}
