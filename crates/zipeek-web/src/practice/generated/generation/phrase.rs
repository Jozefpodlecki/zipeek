use crate::platform::ai::ai_failure_message;
use std::iter::once;
use zipeek_ai_protocol::prompts::phrase_builder::{messages, parse, schema};
use zipeek_core::Word;
use zipeek_exercises::phrase_builder::{PhraseChallenge, PhraseOptions, is_hanzi};

use crate::dictionary::{TextReadingCandidates, resolve_segment_readings};
use crate::platform::ai::AiRuntime;
use crate::practice::PracticeRepository;

use super::GeneratedInstance;
use zipeek_application::practice::GenerationTrace;

fn grouped_readings(
    segments: &[String],
    groups: &[Vec<String>],
    candidates: &TextReadingCandidates,
) -> Vec<Option<String>> {
    let mut readings = Vec::new();
    for (segment, group) in segments.iter().zip(groups) {
        let syllables = resolve_segment_readings(segment, candidates);
        let mut offset = 0;
        for tile in group {
            let end = offset + tile.chars().count();
            let reading = syllables.get(offset..end).and_then(|parts| {
                parts
                    .iter()
                    .map(Option::as_deref)
                    .collect::<Option<Vec<_>>>()
                    .map(|parts| parts.join(" "))
            });
            readings.push(reading);
            offset = end;
        }
    }
    readings
}

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    repository: &PracticeRepository,
    words: &[Word],
    seed: u64,
    options: PhraseOptions,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    if !options.valid() {
        return Err("Invalid Phrase Builder options".to_owned());
    }
    let mut eligible = words
        .iter()
        .filter(|word| {
            is_hanzi(&word.simplified)
                && word.simplified.chars().count() <= 5
                && word
                    .english
                    .as_ref()
                    .is_some_and(|meaning| !meaning.trim().is_empty())
        })
        .collect::<Vec<_>>();
    eligible.sort_by_key(|word| word.id);
    if eligible.is_empty() {
        return Err("The selected vocabulary contains no phrase targets".to_owned());
    }
    let word = eligible[(seed % eligible.len() as u64) as usize];
    let target = word.simplified.clone();
    let meaning = word.english.as_deref().unwrap_or_default();
    trace.requesting();
    let raw = ai
        .complete_exercise_json(
            url,
            model,
            messages(&target, meaning, options),
            "phrase_builder",
            schema(options),
            1024,
        )
        .await
        .map_err(|error| {
            trace.request_failed(error.class);
            ai_failure_message(error)
        })?;
    trace.received(&raw);
    let draft = parse(&raw, &target, options)?;
    let lookup_text = once(draft.phrase.as_str())
        .chain(draft.distractors.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");
    trace.preparing();
    let candidates = repository
        .text_reading_candidates(&lookup_text)
        .await
        .map_err(|error| error.to_string())?;
    let groups = draft.answer_groups(options);
    let mut readings = grouped_readings(&draft.segments, &groups, &candidates);
    let distractor_groups = draft
        .distractors
        .iter()
        .map(|tile| vec![tile.clone()])
        .collect::<Vec<_>>();
    readings.extend(grouped_readings(
        &draft.distractors,
        &distractor_groups,
        &candidates,
    ));
    let content = PhraseChallenge {
        target,
        draft,
        options,
        readings,
    };
    content.validate().map_err(str::to_owned)?;
    Ok(GeneratedInstance::PhraseBuilder { content })
}
