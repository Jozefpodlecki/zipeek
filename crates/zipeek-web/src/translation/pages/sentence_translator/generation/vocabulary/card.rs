use super::super::model::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::Word;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct VocabularyCardProps {
    pub word: Word,
    pub selected: bool,
    pub busy: bool,
    pub on_select: Callback<TargetWord>,
}

#[function_component(VocabularyCard)]
pub fn vocabulary_card(props: &VocabularyCardProps) -> Html {
    let target = TargetWord::from(props.word.clone());
    let onclick = props.on_select.reform(move |_: MouseEvent| target.clone());
    let class = classes!(
        "w-full",
        "min-w-0",
        "rounded-lg",
        "border",
        "border-line",
        "p-3",
        "text-left",
        "hover:bg-raised",
        "focus-visible:outline-accent",
        props
            .selected
            .then(|| classes!("bg-accent-soft", "ring-1", "ring-accent"))
    );
    html! {
        <Button
            id={format!("sentence-word-{}", props.word.id)}
            pressed={props.selected.to_string()}
            disabled={props.busy}
            on_click={onclick}
            class={class}
            data={DataAttributes::default().with("data-sentence-word-id", props.word.id.to_string())}
        >
            <span class="flex items-center gap-2">
                <strong
                    lang="zh-Hans"
                    class="text-lg"
                >{&props.word.simplified}</strong>
                <span class={Typography::Caption.class()}>{&props.word.pinyin}</span>
                <span class="flex-1" />
                <Icon
                    data={if props.selected { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_PLUS }}
                    width="18px"
                    class="text-accent"
                />
            </span>
            <span class="mt-1 block text-sm text-muted">{display_meaning(props.word.english.as_deref().unwrap_or_default())}</span>
        </Button>
    }
}
