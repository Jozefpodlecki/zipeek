use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

use super::SentenceMode;

#[derive(Properties, PartialEq)]
pub struct SentenceToolNavigationProps {
    pub mode: SentenceMode,
    pub model_ready: bool,
    pub on_mode: Callback<SentenceMode>,
}

#[function_component(SentenceToolNavigation)]
pub fn sentence_tool_navigation(props: &SentenceToolNavigationProps) -> Html {
    let modes = [
        (
            SentenceMode::Translate,
            "Translate",
            IconData::LUCIDE_LANGUAGES,
        ),
        (SentenceMode::Generate, "Generate", IconData::LUCIDE_WAND_2),
        (SentenceMode::Analyse, "Analyse", IconData::LUCIDE_SEARCH),
    ];
    html! {
        <>
            <header class="flex items-center justify-between gap-2">
                <h1 class={Typography::Subheading.class()}>{"Sentences"}</h1>
                if !props.model_ready {
                    <details
                        class="relative"
                        data-sentence-model-warning=""
                    >
                        <summary
                            aria-label="AI model not configured"
                            title="AI model not configured"
                            class="flex size-9 cursor-theme-pointer list-none items-center justify-center rounded-lg text-amber-600 hover:bg-raised dark:text-amber-300 [&::-webkit-details-marker]:hidden"
                        >
                            <Icon
                                data={IconData::LUCIDE_ALERT_TRIANGLE}
                                width="20px"
                            />
                        </summary>
                        <div class="absolute right-0 z-40 mt-1 w-64 max-w-[80vw] space-y-2 rounded-lg border border-line bg-canvas p-3 text-sm shadow-lg">
                            <p>{"Configure an AI model to enable sentence tools."}</p>
                            <a
                                href="#/settings?section=ai"
                                class="text-accent underline"
                            >{"Open AI settings"}</a>
                        </div>
                    </details>
                }
            </header>
            <nav
                aria-label="Sentence tools"
                class="flex flex-wrap gap-x-5 border-b border-line"
            >
                {for modes.into_iter().map(|(value, label, icon)| {
                    let selected = props.mode == value;
                    let on_select = props.on_mode.reform(move |_: MouseEvent| value);
                    let class = classes!(
                        "flex", "min-h-10", "items-center", "justify-center", "gap-2",
                        "border-b-2", "px-1", "text-sm",
                        if selected { "border-accent text-ink" } else { "border-transparent text-muted hover:text-ink" },
                    );
                    html! {
                        <Segment
                            {on_select}
                            {selected}
                            {class}
                        >
                            <Icon
                                data={icon}
                                width="17px"
                            />
                            {label}
                        </Segment>
                    }
                })}
            </nav>
        </>
    }
}
