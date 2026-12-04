use crate::speech::ListenButton;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct WordSpotlightHeaderProps {
    pub simplified: String,
    pub traditional: Option<String>,
    pub pinyin: String,
    pub on_copy: Callback<MouseEvent>,
    #[prop_or_default]
    pub compact: bool,
}

#[function_component(WordSpotlightHeader)]
pub fn word_spotlight_header(props: &WordSpotlightHeaderProps) -> Html {
    let traditional = props
        .traditional
        .as_ref()
        .filter(|variant| *variant != &props.simplified);

    html! {
        <div
            data-component="word-spotlight-header"
            class="flex flex-col items-center gap-3"
        >
            <div class="flex items-center justify-center gap-4">
                <strong
                    class={classes!(
                        "font-semibold",
                        "tracking-wide",
                        if props.compact {
                            classes!("text-3xl", "sm:text-4xl")
                        } else {
                            classes!("text-5xl", "sm:text-6xl")
                        },
                    )}
                    lang="zh-Hans"
                >
                    {&props.simplified}
                </strong>
                <div
                    class="inline-flex items-center gap-1"
                    role="group"
                    aria-label="Word actions"
                >
                    <ListenButton hanzi={props.simplified.clone()} pinyin={Some(AttrValue::from(props.pinyin.clone()))} />
                    <button
                        type="button"
                        data-copy-hanzi=""
                        data-action="copy-spotlight-hanzi"
                        onclick={props.on_copy.clone()}
                        title="Copy Chinese characters"
                        aria-label="Copy Chinese characters"
                        class="inline-flex min-h-10 min-w-10 items-center justify-center rounded-lg border border-line bg-raised text-accent hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                    >
                        <Icon
                            data={IconData::LUCIDE_COPY}
                            width="19px"
                            height="19px"
                        />
                    </button>
                </div>
            </div>
            if let Some(traditional) = traditional {
                <span
                    class="text-sm text-muted"
                    lang="zh-Hant"
                >
                    {traditional}
                </span>
            }
            <span class="text-lg font-semibold text-accent">
                {&props.pinyin}
            </span>
        </div>
    }
}
