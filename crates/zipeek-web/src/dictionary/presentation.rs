use crate::dictionary::PartOfSpeechBadges;
use yew::prelude::*;
use zipeek_application::dictionary::LexicalEntryDescriptor;
use zipeek_application::preferences::{LexicalPresentationField, LexicalPresentationProfile};
use zipeek_ui::display::Badge;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct LexicalEntryFieldsProps {
    pub descriptor: LexicalEntryDescriptor,
    pub profile: LexicalPresentationProfile,
}

impl LexicalEntryFieldsProps {
    fn render_field(&self, field: LexicalPresentationField) -> Html {
        let descriptor = &self.descriptor;
        let key = field.key();
        match field {
            LexicalPresentationField::PrimaryForm => html! {
                <span data-presentation-field={key} data-browse-headword=""
                    class="break-words text-lg font-semibold leading-snug"
                    lang={descriptor.primary_form.language_tag.clone()}>
                    {&descriptor.primary_form.text}
                </span>
            },
            LexicalPresentationField::AlternativeForm => html! {
                <>
                if let Some(form) = &descriptor.alternative_form {
                    <span data-presentation-field={key} class="break-words text-xs leading-tight text-muted"
                        title="Alternative written form" lang={form.language_tag.clone()}>
                        {&form.text}
                    </span>
                }
                </>
            },
            LexicalPresentationField::Pronunciation => html! {
                <>
                if let Some(pronunciation) = &descriptor.pronunciation {
                    <span data-presentation-field={key} class="break-words text-xs text-muted">{pronunciation}</span>
                }
                </>
            },
            LexicalPresentationField::Meaning => html! {
                <>
                if let Some(meaning) = &descriptor.meaning {
                    <span data-presentation-field={key} class="break-words text-sm text-ink">{meaning}</span>
                }
                </>
            },
            LexicalPresentationField::EntryType => html! {
                <>
                if descriptor.entry_type.is_some() || descriptor.expression_subtype.is_some() {
                    <div data-presentation-field={key} class={FlowStyle::ActionRow.class()}>
                        if let Some(kind) = &descriptor.entry_type {
                            <span class="text-xs capitalize text-muted">{kind}</span>
                        }
                        if let Some(subtype) = &descriptor.expression_subtype {
                            <span class={Typography::Caption.class()}>{subtype}</span>
                        }
                    </div>
                }
                </>
            },
            LexicalPresentationField::PartOfSpeech => html! {
                <>
                if !descriptor.parts_of_speech.is_empty() {
                    <div data-presentation-field={key} class={FlowStyle::ActionRow.class()}>
                        <PartOfSpeechBadges codes={descriptor.parts_of_speech.clone()} />
                    </div>
                }
                </>
            },
            LexicalPresentationField::Proficiency => html! {
                <>
                if !descriptor.proficiency.is_empty() {
                    <div data-presentation-field={key} class={FlowStyle::ActionRow.class()}>
                        {for descriptor.proficiency.iter().map(|level| html! { <Badge>{level.label()}</Badge> })}
                    </div>
                }
                </>
            },
        }
    }
}

#[function_component(LexicalEntryFields)]
pub fn lexical_entry_fields(props: &LexicalEntryFieldsProps) -> Html {
    html! {
        <div data-component="lexical-entry-fields" class="flex min-w-0 flex-col gap-1">
            {for props.profile.fields().iter().filter(|setting| setting.visible()).map(|setting| {
                props.render_field(setting.field())
            })}
        </div>
    }
}
