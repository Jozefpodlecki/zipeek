use yew::prelude::*;
use zipeek_core::material::*;
use zipeek_plugin_web::speech::ListenButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct DetailsProps {
    pub draft: SentenceDraft,
    pub assessment: Option<MandarinSentenceAssessment>,
    pub profile: DictionaryWritingProfile,
}

#[function_component(SentenceDetails)]
pub fn sentence_details(props: &DetailsProps) -> Html {
    html! {
        <div class="min-w-0 space-y-3" data-sentence-bank-details="">
            {for props.draft.forms().iter().enumerate().map(|(position, form)| {
                let label = if form.language_code() == &props.profile.language_code {
                    props.profile.orthographies.iter().find(|item| &item.code == form.orthography_code()).map(|item| item.label.clone()).unwrap_or_else(|| form.orthography_code().to_string())
                } else { form.orthography_code().to_string() };
                html! {
                    <div data-written-form-position={position.to_string()}>
                        <p class={Typography::Caption.class()}>
                            {format!("{} / {}", form.language_code(), label)}
                        </p>
                        <div class="flex items-center gap-2">
                            <p
                                lang={form.language_code().to_string()}
                                class="min-w-0 flex-1 break-words text-2xl font-semibold"
                            >
                                {form.text()}
                            </p>
                            if position == 0 && props.assessment.is_some() {
                                <ListenButton hanzi={form.text().to_owned()} compact=true />
                            }
                        </div>
                    </div>
                }
            })}
            if let Some(context) = props.draft.intended_meaning() {
                <p class={Typography::BodyMuted.class()}>
                    {format!("Intended meaning: {context}")}
                </p>
            }
            if let Some(assessment) = &props.assessment {
                <p lang="cmn-Latn" class={Typography::BodyMuted.class()}>
                    {&assessment.pinyin}
                </p>
                <p lang="en">{&assessment.analysis.translation}</p>
                <p class={Typography::BodyMuted.class()}>{&assessment.explanation}</p>
                if !assessment.analysis.vocabulary.is_empty() {
                    <section class="space-y-2 border-t border-line pt-3">
                        <h3 class={Typography::Heading.class()}>{"Vocabulary"}</h3>
                        {for assessment.analysis.vocabulary.iter().map(|word| html! {
                            <div key={format!("{}:{}", word.span.start(), word.span.end())} data-span-start={word.span.start().to_string()} data-span-end={word.span.end().to_string()} class="flex flex-wrap items-baseline gap-x-2 text-sm">
                                <span lang="cmn" class={Typography::Heading.class()}>
                                    {&word.hanzi}
                                </span>
                                <span lang="cmn-Latn" class="text-muted">
                                    {&word.pinyin}
                                </span>
                                <span>{&word.meaning}</span>
                            </div>
                        })}
                    </section>
                }
                if !assessment.analysis.grammar.is_empty() {
                    <section class="space-y-2 border-t border-line pt-3">
                        <h3 class={Typography::Heading.class()}>{"Grammar"}</h3>
                        {for assessment.analysis.grammar.iter().map(|item| html! {
                            <div class="space-y-1 text-sm">
                                <p class={Typography::Heading.class()}>{&item.pattern}</p>
                                <p lang="cmn" class="text-muted">
                                    {&item.example_fragment}
                                </p>
                                <p>{&item.explanation}</p>
                            </div>
                        })}
                    </section>
                }
            } else {
                <p class={Typography::BodyMuted.class()}>{"Not assessed"}</p>
            }
        </div>
    }
}
