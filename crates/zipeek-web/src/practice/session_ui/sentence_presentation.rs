use crate::settings::use_preferences_service;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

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
    let typography = cap_preferences.read().exercise_typography();
    html! {
        <div class="rounded-xl border border-line p-4 text-center sm:p-5" data-generated-translation-prompt={props.translation.then_some("")}>
            <div class="flex flex-wrap items-center justify-center gap-3">
                <p class={classes!("min-w-0", "font-semibold", "leading-relaxed", if props.source_is_chinese { typography.prompt() } else { classes!("text-xl") })}
                    data-generated-translation-source={props.translation.then_some("")} lang={if props.source_is_chinese { "zh-Hans" } else { "en" }}>{&props.source}</p>
                if let Some(audio) = &props.audio {
                    <button type="button" class="inline-flex size-10 shrink-0 items-center justify-center rounded-lg border border-line text-ui-secondary hover:bg-raised hover:text-ink" aria-label="Play Chinese sentence audio" title="Play Chinese sentence audio" onclick={audio.clone()}>
                        <Icon data={IconData::LUCIDE_VOLUME_2} width="18" height="18" />
                    </button>
                }
            </div>
            if props.source_is_chinese && !props.pinyin.is_empty() {
                <p class="mt-2 text-sm text-muted" lang="zh-Latn" data-generated-translation-pinyin={props.translation.then_some("")}>{&props.pinyin}</p>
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
        <div class="flex justify-end gap-3" data-sentence-builder-actions={builder.then_some("")}>
            if let Some(undo) = &props.undo {
                <button type="button" class={secondary} data-transformation-undo={transformation.then_some("")} disabled={!props.has_selection} onclick={undo.clone()} aria-label="Undo" title="Undo">
                    <Icon data={IconData::LUCIDE_UNDO_2} width="20" height="20" />
                </button>
            }
            if let Some(reset) = &props.reset {
                <button type="button" class={secondary} data-transformation-reset={transformation.then_some("")} disabled={!translation && !props.has_selection && !props.evaluating} onclick={reset.clone()} aria-label={reset_label} title={reset_label}>
                    <Icon data={if props.evaluating { IconData::LUCIDE_X } else { IconData::LUCIDE_ROTATE_CCW }} width="20" height="20" />
                </button>
            }
            if let Some(check) = &props.check {
                <button type="button" class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white transition-colors hover:bg-brand-hover disabled:cursor-theme-disabled disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent motion-reduce:transition-none"
                    data-sentence-transformation-check={transformation.then_some("")} data-practice-primary-action={transformation.then_some("")} data-generated-translation-submit={translation.then_some("")} data-sentence-builder-check={builder.then_some("")}
                    disabled={!props.can_check || props.evaluating} onclick={check.clone()} aria-label="Check answer" title="Check answer">
                    <Icon data={IconData::LUCIDE_CHECK} width="20" height="20" />
                </button>
            }
        </div>
    }
}
