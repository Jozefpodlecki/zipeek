mod transformation;
mod translation;

pub use transformation::{
    TransformationError, TransformationPreparation, TransformationRequest, parse_transformation,
    transformation_json_schema, transformation_messages,
};
pub use translation::{SavedTranslationError, prepare_translation};

use zipeek_core::material::*;

fn mandarin_readings(content: &ValidatedSentence) -> Option<(&str, &str)> {
    if content.draft().primary_form().language_code().as_str() != "cmn" { return None; }
    let analysis = &content.assessment()?.analysis;
    let pinyin = analysis.pronunciations.iter().find(|item| item.form_position == 0 && item.transcription.notation_code.as_str() == "pinyin")?;
    let english = analysis.translations.iter().find(|item| item.language_code.as_str() == "eng" && item.kind == TranslationKind::Natural)?;
    Some((&pinyin.transcription.text, &english.text))
}
