use zipeek_plugin_web::speech::ListenButton;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::province_quest::{
    AnswerMode, LearningSupport, MapRegion, QuestionKind, reading,
};
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ProvincePromptProps {
    pub region: MapRegion,
    pub kind: QuestionKind,
    pub answer_mode: AnswerMode,
    pub support: LearningSupport,
    pub revealed: bool,
    pub reviewing: bool,
    pub on_reveal: Callback<MouseEvent>,
}

#[function_component(ProvincePrompt)]
pub fn province_prompt(props: &ProvincePromptProps) -> Html {
    let prompt = reading(
        &props.region,
        props.kind,
        props.support,
        props.revealed,
        props.reviewing,
    );
    let choice_round = props.answer_mode == AnswerMode::SelectHanzi;
    let outline = props.kind == QuestionKind::FindOutline && !choice_round;
    let [x, y, width, height] = props.region.bbox;
    let margin = width.max(height) * 0.1;
    let outline_view_box = format!(
        "{} {} {} {}",
        x - margin,
        y - margin,
        width + 2.0 * margin,
        height + 2.0 * margin
    );
    html! {
        <div
            class="space-y-1.5 rounded-lg bg-raised px-2 py-2 text-center"
            data-province-prompt=""
        >
            <p class="flex items-center justify-center gap-2 text-sm text-muted"><Icon data={if choice_round { IconData::LUCIDE_TARGET } else { IconData::LUCIDE_MAP_PIN }} width="17px" height="17px" />{if choice_round { "Identify the highlighted region" } else { prompt.title }}</p>
            if outline {
                <svg
                    viewBox={outline_view_box}
                    class="mx-auto h-24 w-full max-w-xs"
                    role="img"
                    aria-label="Silhouette of the region to identify"
                >
                    <path
                        d={props.region.path.clone()}
                        fill="var(--province-map-fill)"
                        stroke="var(--province-map-stroke)"
                        stroke-width="1.5"
                    />
                </svg>
            }
            if !choice_round && prompt.show_hanzi {
                <div class="flex items-center justify-center gap-2"><h2 class={Typography::PageTitleCompact.class()} lang="zh-Hans">{prompt.hanzi}</h2>
                    <ListenButton hanzi={AttrValue::from(prompt.hanzi.to_owned())} compact=true />
                </div>
            }
            if !choice_round && prompt.show_pinyin && prompt.show_hanzi {
                <p class="text-accent">{prompt.pinyin}</p>
            }
            if let Some(english) = prompt.english.filter(|_| !choice_round && prompt.show_hanzi) {
                <p class={Typography::BodyMuted.class()}>{english}</p>
            }
            if !props.reviewing && ((!choice_round && (!prompt.show_pinyin || !prompt.show_hanzi))
                || (choice_round && props.support != LearningSupport::Guided && !props.revealed)) {
                <IconButton
                    label="Reveal help"
                    title="Reveal help"
                    class="mx-auto grid size-9 place-items-center rounded-lg border border-line text-accent"
                    on_click={props.on_reveal.clone()}
                    icon={IconData::LUCIDE_EYE}
                    width="18px"
                    height="18px"
                />
            }
        </div>
    }
}
