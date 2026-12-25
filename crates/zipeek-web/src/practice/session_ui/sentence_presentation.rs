use crate::settings::use_preferences_service;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;

#[derive(Properties, PartialEq)]
pub struct SentencePromptProps {
    pub source: String,
    pub source_is_chinese: bool,
    #[prop_or_default]
    pub pinyin: String,
    #[prop_or_default]
    pub audio: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub translation: bool,
}

#[function_component(SentencePrompt)]
pub fn sentence_prompt(props: &SentencePromptProps) -> Html {
    let cap_preferences = use_preferences_service();
    let typography = cap_preferences.exercise_typography();
    html! {
        <div
            class="rounded-xl border border-line p-4 text-center sm:p-5"
            data-generated-translation-prompt={props.translation.then_some("")}
        >
            <div class="flex flex-wrap items-center justify-center gap-3">
                <p
                    class={classes!("min-w-0", "font-semibold", "leading-relaxed", if props.source_is_chinese { typography.prompt() } else { classes!("text-xl") })}
                    data-generated-translation-source={props.translation.then_some("")}
                    lang={if props.source_is_chinese { "zh-Hans" } else { "en" }}
                >{&props.source}</p>
                if let Some(audio) = &props.audio {
                    <IconButton
                        class="inline-flex size-10 shrink-0 items-center justify-center rounded-lg border border-line text-ui-secondary hover:bg-raised hover:text-ink"
                        label="Play Chinese sentence audio"
                        title="Play Chinese sentence audio"
                        on_click={audio.clone()}
                        icon={IconData::LUCIDE_VOLUME_2}
                        width="18"
                        height="18"
                    />
                }
            </div>
            if props.source_is_chinese && !props.pinyin.is_empty() {
                <p
                    class="mt-2 text-sm text-muted"
                    lang="zh-Latn"
                    data-generated-translation-pinyin={props.translation.then_some("")}
                >{&props.pinyin}</p>
            }
        </div>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SentenceActionKind {
    Translation,
    Transformation,
    Builder,
}

#[derive(Properties, PartialEq)]
pub struct SentenceActionsProps {
    pub kind: SentenceActionKind,
    #[prop_or_default]
    pub undo: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub reset: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub check: Option<Callback<MouseEvent>>,
    pub has_selection: bool,
    pub can_check: bool,
    #[prop_or_default]
    pub evaluating: bool,
}

#[function_component(SentenceActions)]
pub fn sentence_actions(props: &SentenceActionsProps) -> Html {
    let transformation = props.kind == SentenceActionKind::Transformation;
    let translation = props.kind == SentenceActionKind::Translation;
    let builder = props.kind == SentenceActionKind::Builder;
    let secondary = "inline-flex size-11 items-center justify-center rounded-lg border border-line bg-surface text-ink transition-colors hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent motion-reduce:transition-none";
    let reset_label = if props.evaluating {
        "Cancel evaluation"
    } else if translation || builder {
        "Clear answer"
    } else {
        "Reset"
    };
    html! {
        <div
            class="flex flex-wrap justify-end gap-3"
            data-practice-action-row=""
            data-sentence-builder-actions={builder.then_some("")}
        >
            if let Some(undo) = &props.undo {
                <IconButton
                    class={secondary}
                    disabled={!props.has_selection}
                    on_click={undo.clone()}
                    label="Undo"
                    title="Undo"
                    data={DataAttributes::default().with("data-transformation-undo", transformation.then_some(""))}
                    icon={IconData::LUCIDE_UNDO_2}
                    width="20"
                    height="20"
                />
            }
            if let Some(reset) = &props.reset {
                <IconButton
                    class={secondary}
                    disabled={!translation && !props.has_selection && !props.evaluating}
                    on_click={reset.clone()}
                    label={reset_label}
                    title={reset_label}
                    data={DataAttributes::default().with("data-transformation-reset", transformation.then_some(""))}
                    icon={if props.evaluating { IconData::LUCIDE_X } else { IconData::LUCIDE_ROTATE_CCW }}
                    width="20"
                    height="20"
                />
            }
            if let Some(check) = &props.check {
                <IconButton
                    class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white transition-colors hover:bg-brand-hover disabled:cursor-theme-disabled disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent motion-reduce:transition-none"
                    disabled={!props.can_check || props.evaluating}
                    on_click={check.clone()}
                    label="Check answer"
                    title="Check answer"
                    data={DataAttributes::default().with("data-sentence-transformation-check", transformation.then_some("")).with("data-practice-primary-action", "").with("data-generated-translation-submit", translation.then_some("")).with("data-sentence-builder-check", builder.then_some(""))}
                    icon={IconData::LUCIDE_CHECK}
                    width="20"
                    height="20"
                />
            }
        </div>
    }
}
