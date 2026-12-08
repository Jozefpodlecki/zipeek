use super::dto::{ExampleDto, RecordDto, RelationDto};
use crate::evidence::{bounded_optional, bounded_strings, bounded_text};
use crate::{
    ExampleEvidence, KaikkiEvidence, KaikkiSenseEvidence, LanguageScope, MatchKind,
    ReadingEvidence, RelationEvidence, SourceError,
};

const RECORD_BUDGET: usize = 12 * 1024;

fn has_mandarin_tag(tags: &[String]) -> bool {
    tags.iter().any(|tag| {
        let tag = tag.to_ascii_lowercase();
        tag == "mandarin" || tag == "standard-chinese" || tag.ends_with("-mandarin")
    })
}

fn non_mandarin_tag(tags: &[String]) -> bool {
    tags.iter().any(|tag| {
        let tag = tag.to_ascii_lowercase();
        tag.split(['-', ' ', '_']).any(|part| {
            matches!(
                part,
                "cantonese"
                    | "hokkien"
                    | "hakka"
                    | "wu"
                    | "min"
                    | "teochew"
                    | "hainanese"
                    | "xiang"
                    | "gan"
                    | "jin"
                    | "pinghua"
                    | "dungan"
                    | "quanzhou"
                    | "zhangzhou"
                    | "xiamen"
                    | "puxian"
                    | "fuzhou"
                    | "taishanese"
                    | "shanghainese"
                    | "wenzhounese"
                    | "yue"
            )
        })
    })
}

fn relations(values: &[RelationDto]) -> Vec<RelationEvidence> {
    values
        .iter()
        .filter_map(|item| {
            if non_mandarin_tag(&item.tags) {
                return None;
            }
            Some(RelationEvidence {
                word: bounded_text(item.word.as_deref()?),
                roman: bounded_optional(item.roman.as_deref()),
                tags: bounded_strings(&item.tags, 32),
            })
        })
        .take(12)
        .collect()
}

fn examples(values: &[ExampleDto]) -> Vec<ExampleEvidence> {
    values
        .iter()
        .filter_map(|item| {
            if non_mandarin_tag(&item.tags) {
                return None;
            }
            Some(ExampleEvidence {
                text: bounded_text(item.text.as_deref()?),
                english: bounded_optional(item.english.as_deref()),
                roman: bounded_optional(item.roman.as_deref()),
                tags: bounded_strings(&item.tags, 32),
            })
        })
        .take(3)
        .collect()
}

pub fn project(
    record: &RecordDto,
    query: &str,
    offset: u64,
) -> Result<Option<KaikkiEvidence>, SourceError> {
    if non_mandarin_tag(&record.tags) && !has_mandarin_tag(&record.tags) {
        return Ok(None);
    }
    let mut readings = record
        .sounds
        .iter()
        .filter_map(|sound| {
            if !has_mandarin_tag(&sound.tags)
                || non_mandarin_tag(&sound.tags)
                || !sound.tags.iter().any(|tag| tag == "Pinyin")
            {
                return None;
            }
            Some(ReadingEvidence {
                pinyin: bounded_text(sound.zh_pron.as_deref()?),
                tags: bounded_strings(&sound.tags, 64),
            })
        })
        .collect::<Vec<_>>();
    readings.sort_by_key(|reading| !reading.tags.iter().any(|tag| tag == "Standard-Chinese"));
    readings.dedup();
    let mut truncated = readings.len() > 8;
    readings.truncate(8);
    let mut senses = Vec::new();
    for sense in &record.senses {
        if non_mandarin_tag(&sense.tags) {
            continue;
        }
        let explicit = record.lang_code == "cmn"
            || has_mandarin_tag(&sense.tags)
            || has_mandarin_tag(&record.tags);
        if !explicit && (readings.is_empty() || sense.tags.iter().any(|tag| tag == "dialectal")) {
            continue;
        }
        let glosses = bounded_strings(&sense.glosses, 8);
        if glosses.is_empty() || sense.tags.iter().any(|tag| tag == "no-gloss") {
            continue;
        }
        if senses.len() >= 8 {
            truncated = true;
            break;
        }
        senses.push(KaikkiSenseEvidence {
            id: bounded_optional(sense.id.as_deref()),
            language_scope: if explicit {
                LanguageScope::ExplicitMandarin
            } else {
                LanguageScope::UnqualifiedMandarinCandidate
            },
            glosses,
            raw_glosses: bounded_strings(&sense.raw_glosses, 8),
            tags: bounded_strings(&sense.tags, 64),
            topics: bounded_strings(&sense.topics, 16),
            synonyms: relations(&sense.synonyms),
            antonyms: relations(&sense.antonyms),
            examples: examples(&sense.examples),
        });
    }
    if senses.is_empty() {
        return Ok(None);
    }
    let mut entry = KaikkiEvidence {
        word: record.word.clone(),
        match_kind: if record.word == query {
            MatchKind::Headword
        } else {
            MatchKind::OrthographicCandidate
        },
        lang_code: record.lang_code.clone(),
        pos: bounded_optional(record.pos.as_deref()),
        source_byte_offset: offset,
        readings,
        senses,
        projection_truncated: truncated,
    };
    bound_projection(&mut entry)?;
    Ok(Some(entry))
}

fn bound_projection(entry: &mut KaikkiEvidence) -> Result<(), SourceError> {
    if serde_json::to_vec(entry)?.len() <= RECORD_BUDGET {
        return Ok(());
    }
    entry.projection_truncated = true;
    for sense in &mut entry.senses {
        sense.raw_glosses.clear();
        sense.synonyms.clear();
        sense.antonyms.clear();
        sense.examples.clear();
    }
    while entry.senses.len() > 1 && serde_json::to_vec(entry)?.len() > RECORD_BUDGET {
        entry.senses.pop();
    }
    if serde_json::to_vec(entry)?.len() > RECORD_BUDGET {
        entry.readings.truncate(2);
        if let Some(sense) = entry.senses.first_mut() {
            sense.glosses.truncate(2);
            sense.tags.truncate(8);
            sense.topics.truncate(4);
        }
    }
    while serde_json::to_vec(entry)?.len() > RECORD_BUDGET && !entry.readings.is_empty() {
        entry.readings.pop();
    }
    if serde_json::to_vec(entry)?.len() > RECORD_BUDGET {
        if let Some(sense) = entry.senses.first_mut() {
            sense.tags.clear();
            sense.topics.clear();
        }
    }
    if serde_json::to_vec(entry)?.len() > RECORD_BUDGET {
        return Err(SourceError::Limit("Kaikki projected record"));
    }
    Ok(())
}
