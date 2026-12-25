use zipeek_plugin_web::speech::ListenButton;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct WordSpotlightHeaderProps {
    pub simplified: String,
    pub traditional: Option<String>,
    pub pinyin: String,
    pub on_copy: Callback<MouseEvent>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or(true)]
    pub show_listen: bool,
    #[prop_or_default]
    pub hide_actions: bool,
    #[prop_or(true)]
    pub show_pinyin: bool,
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
                if !props.hide_actions {
                <div
                    class="inline-flex items-center gap-1"
                    role="group"
                    aria-label="Word actions"
                >
                    if props.show_listen {
                        <ListenButton
                            hanzi={props.simplified.clone()}
                            pinyin={Some(AttrValue::from(props.pinyin.clone()))}
                        />
                    }
                    <IconButton
                        on_click={props.on_copy.clone()}
                        title="Copy Chinese characters"
                        label="Copy Chinese characters"
                        class="inline-flex min-h-10 min-w-10 items-center justify-center rounded-lg border border-line bg-raised text-accent hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-copy-hanzi", "").with("data-action", "copy-spotlight-hanzi")}
                        icon={IconData::LUCIDE_COPY}
                        width="19px"
                        height="19px"
                    />
                </div>
                }
            </div>
            if let Some(traditional) = traditional {
                <span
                    class={Typography::BodyMuted.class()}
                    lang="zh-Hant"
                >
                    {traditional}
                </span>
            }
            if props.show_pinyin {
                <span class="text-lg font-semibold text-accent">{&props.pinyin}</span>
            }
        </div>
    }
}
