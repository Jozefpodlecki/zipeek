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
    let analysis = props
        .assessment
        .as_ref()
        .map(|assessment| &assessment.analysis);
    html! {
        <div
            class="min-w-0 space-y-3"
            data-sentence-bank-details=""
        >
            {for props.draft.forms().iter().enumerate().map(|(position, form)| {
                let label = if form.language_code() == &props.profile.language_code {
                    props.profile.orthographies.iter().find(|item| &item.code == form.orthography_code()).map(|item| item.label.as_str()).unwrap_or(form.orthography_code().as_str())
                } else { form.orthography_code().as_str() };
                html! {
                    <section
                        key={position}
                        data-written-form-position={position.to_string()}
                        class="space-y-2"
                    >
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
                            if form.language_code().as_str() == "cmn" && props.assessment.is_some() {
                                <ListenButton hanzi={form.text().to_owned()} compact=true />
                            }
                        </div>
                        if let Some(analysis) = analysis {
                            {for analysis.pronunciations.iter().filter(|item| item.form_position as usize == position).enumerate().map(|(index, item)| {
                                let label = props.profile.notations.iter().find(|entry| entry.code == item.transcription.notation_code).map(|entry| entry.label.as_str()).unwrap_or(item.transcription.notation_code.as_str());
                                let variety = item.transcription.variety_code.as_ref().map(|code| {
                                    props.profile.varieties.iter().find(|entry| &entry.code == code).map(|entry| entry.label.as_str()).unwrap_or(code.as_str())
                                });
                                html! {
                                    <p
                                        key={index}
                                        data-pronunciation-form={position.to_string()}
                                        class={Typography::BodyMuted.class()}
                                    >
                                        {format!("{}: {}", label, item.transcription.text)}
                                        if let Some(variety) = variety { <span>{format!(" ({variety})")}</span> }
                                    </p>
                                }
                            })}
                            if analysis.vocabulary.iter().any(|word| word.form_position as usize == position) {
                                <div class="space-y-2 border-t border-line pt-3">
                                    <h3 class={Typography::Heading.class()}>{"Vocabulary"}</h3>
                                    {for analysis.vocabulary.iter().filter(|word| word.form_position as usize == position).map(|word| html! {
                                        <div
                                            key={format!("{}:{}", word.span.start(), word.span.end())}
                                            data-vocabulary-form={position.to_string()}
                                            data-span-start={word.span.start().to_string()}
                                            data-span-end={word.span.end().to_string()}
                                            class="flex flex-wrap items-baseline gap-x-2 break-words text-sm"
                                        >
                                            <span
                                                lang={form.language_code().to_string()}
                                                class={Typography::Heading.class()}
                                            >{&word.surface_text}</span>
                                            if let Some(pronunciation) = &word.pronunciation {
                                                <span class="text-muted">{format!("{}: {}", pronunciation.notation_code, pronunciation.text)}</span>
                                            }
                                            if let Some(meaning) = &word.meaning { <span lang={meaning.language_code.to_string()}>{&meaning.text}</span> }
                                        </div>
                                    })}
                                </div>
                            }
                            if analysis.grammar.iter().any(|item| item.form_position as usize == position) {
                                <div class="space-y-2 border-t border-line pt-3">
                                    <h3 class={Typography::Heading.class()}>{"Grammar"}</h3>
                                    {for analysis.grammar.iter().filter(|item| item.form_position as usize == position).enumerate().map(|(index, item)| html! {
                                        <div
                                            key={index}
                                            data-grammar-form={position.to_string()}
                                            data-span-start={item.span.start().to_string()}
                                            data-span-end={item.span.end().to_string()}
                                            class="space-y-1 break-words text-sm"
                                        >
                                            <p class={Typography::Heading.class()}>{&item.pattern}</p>
                                            <p
                                                lang={form.language_code().to_string()}
                                                class="text-muted"
                                            >{&item.example_fragment}</p>
                                            <p lang={item.explanation.language_code.to_string()}>{&item.explanation.text}</p>
                                        </div>
                                    })}
                                </div>
                            }
                        }
                    </section>
                }
            })}
            if let Some(context) = props.draft.intended_meaning() {
                <p class={Typography::BodyMuted.class()}>{format!("Intended meaning: {context}")}</p>
            }
            if let Some(assessment) = &props.assessment {
                {for assessment.analysis.translations.iter().enumerate().map(|(position, item)| html! {
                    <p
                        key={position}
                        lang={item.language_code.to_string()}
                        class="break-words"
                    >
                        {format!("{} / {}: {}", item.language_code, item.kind.code(), item.text)}
                    </p>
                })}
                {for assessment.analysis.proficiency.iter().map(|item| {
                    let framework = props.profile.proficiency_frameworks.iter().find(|entry| entry.code == item.framework_code);
                    let label = framework.map(|entry| entry.label.as_str()).unwrap_or(item.framework_code.as_str());
                    let level = framework.and_then(|entry| entry.levels.iter().find(|level| level.code == item.level_code))
                        .map(|entry| entry.label.as_str()).unwrap_or(item.level_code.as_str());
                    html! { <p class={Typography::BodyMuted.class()}>{format!("{label} {level}")}</p> }
                })}
                <p
                    lang={assessment.explanation.language_code.to_string()}
                    class={Typography::BodyMuted.class()}
                >{&assessment.explanation.text}</p>
                if let Some(provenance) = &assessment.provenance {
                    <p class={Typography::Caption.class()}>{format!("Assessment: {} / {}", provenance.provider, provenance.model)}</p>
                }
            } else {
                <p class={Typography::BodyMuted.class()}>{"Not assessed"}</p>
            }
        </div>
    }
}
