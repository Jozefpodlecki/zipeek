use yew::prelude::*;
use zipeek_core::material::*;
use zipeek_plugin_web::speech::ListenButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct DetailsProps {
    pub draft: SentenceDraft,
    pub assessment: Option<LinguisticAssessment>,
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
                            if position == 0 && form.language_code().as_str() == "cmn" && props.assessment.is_some() {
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
                {for assessment.analysis.pronunciations.iter().enumerate().map(|(position, item)| {
                    let label = props.profile.notations.iter().find(|entry| entry.code == item.transcription.notation_code).map(|entry| entry.label.as_str()).unwrap_or(item.transcription.notation_code.as_str());
                    html! {
                        <p key={position} data-pronunciation-form={item.form_position.to_string()} class={Typography::BodyMuted.class()}>
                            {format!("{}: {}", label, item.transcription.text)}
                            if let Some(variety) = &item.transcription.variety_code { <span>{format!(" ({variety})")}</span> }
                        </p>
                    }
                })}
                {for assessment.analysis.translations.iter().enumerate().map(|(position, item)| html! {
                    <p key={position} lang={item.language_code.to_string()}>{format!("{} / {}: {}", item.language_code, item.kind.code(), item.text)}</p>
                })}
                {for assessment.analysis.proficiency.iter().map(|item| html! {
                    <p class={Typography::BodyMuted.class()}>{format!("{} {}", item.framework_code, item.level_code)}</p>
                })}
                <p lang={assessment.explanation.language_code.to_string()} class={Typography::BodyMuted.class()}>{&assessment.explanation.text}</p>
                if let Some(provenance) = &assessment.provenance {
                    <p class={Typography::Caption.class()}>{format!("Assessment: {} / {}", provenance.provider, provenance.model)}</p>
                }
                if !assessment.analysis.vocabulary.is_empty() {
                    <section class="space-y-2 border-t border-line pt-3">
                        <h3 class={Typography::Heading.class()}>{"Vocabulary"}</h3>
                        {for assessment.analysis.vocabulary.iter().map(|word| html! {
                            <div key={format!("{}:{}:{}", word.form_position, word.span.start(), word.span.end())} data-span-start={word.span.start().to_string()} data-span-end={word.span.end().to_string()} class="flex flex-wrap items-baseline gap-x-2 text-sm">
                                <span lang={props.draft.forms().get(word.form_position as usize).map(|form| form.language_code().to_string())} class={Typography::Heading.class()}>
                                    {&word.surface_text}
                                </span>
                                if let Some(pronunciation) = &word.pronunciation { <span class="text-muted">{format!("{}: {}", pronunciation.notation_code, pronunciation.text)}</span> }
                                if let Some(meaning) = &word.meaning { <span lang={meaning.language_code.to_string()}>{&meaning.text}</span> }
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
                                <p lang={props.draft.forms().get(item.form_position as usize).map(|form| form.language_code().to_string())} class="text-muted">
                                    {&item.example_fragment}
                                </p>
                                <p lang={item.explanation.language_code.to_string()}>{&item.explanation.text}</p>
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
