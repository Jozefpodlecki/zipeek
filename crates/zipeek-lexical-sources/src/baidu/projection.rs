use super::dto::{DetailDefinitionDto, NamedItemDto, RawResponse};
use crate::evidence::{bounded_optional, bounded_strings, bounded_text};
use crate::{BaiduEvidence, Evidence, EvidenceEntry, LookupOrigin, Provider, SourceError};

fn names(items: &[NamedItemDto], limit: usize) -> Vec<String> {
    items
        .iter()
        .filter_map(NamedItemDto::text)
        .take(limit)
        .map(bounded_text)
        .collect()
}

pub fn project_response(
    raw: &RawResponse,
    query: &str,
    fetched: u64,
    origin: LookupOrigin,
) -> Result<Evidence, SourceError> {
    let response = raw.decode()?;
    if response.errno != 0 {
        return Err(SourceError::Provider(response.errno));
    }
    let data = response
        .data
        .ok_or_else(|| SourceError::InvalidData("Baidu response missing term".into()))?;
    if data.name.trim().is_empty() {
        return Err(SourceError::InvalidData(
            "Baidu response missing headword".into(),
        ));
    }
    let word = bounded_text(&data.name);
    let mut evidence = Evidence::new(Provider::BaiduHanyu, query, origin);
    evidence.fetched_at_unix_seconds = Some(fetched);
    evidence.source_sha256 = Some(raw.fingerprint()?);
    for (pronunciation_index, group) in data.comprehensive_definition.iter().enumerate() {
        let pinyin = bounded_optional(group.pinyin.as_deref());
        for (sense_index, sense) in group.basic_definition.iter().enumerate() {
            let Some(definition) = sense
                .definition
                .as_deref()
                .filter(|value| !value.trim().is_empty())
            else {
                continue;
            };
            let entry = BaiduEvidence::BasicSense {
                word: word.clone(),
                pinyin: pinyin.clone(),
                pronunciation_index,
                sense_index,
                definition_zh: bounded_text(definition),
                parts_of_speech_zh: bounded_strings(sense.cixing.as_slice(), 8),
                syntactic_functions_zh: bounded_strings(sense.grammar_struct.as_slice(), 8),
                synonyms: names(&sense.synonyms, 12),
                antonyms: names(&sense.antonym, 12),
                collocations: names(&sense.zuci, 12),
                examples: names(&sense.liju, 4),
                headword_modifiers: names(&data.modifier, 12),
            };
            if !push_entry(&mut evidence, entry)? {
                return Ok(evidence);
            }
        }
        if group.detail_definition.len() > 8 {
            evidence.truncated = true;
        }
        for detail in group.detail_definition.iter().take(8) {
            let (definition, citations) = match detail {
                DetailDefinitionDto::Structured(detail) => {
                    (detail.definition.as_deref(), names(&detail.cite_list, 4))
                }
                DetailDefinitionDto::Text(value) => (Some(value.as_str()), Vec::new()),
            };
            let Some(definition) = definition.filter(|value| !value.trim().is_empty()) else {
                continue;
            };
            let entry = BaiduEvidence::PronunciationDetail {
                word: word.clone(),
                pinyin: pinyin.clone(),
                pronunciation_index,
                definition_zh: bounded_text(definition),
                citations,
            };
            if !push_entry(&mut evidence, entry)? {
                return Ok(evidence);
            }
        }
    }
    if evidence.entries.is_empty() {
        return Err(SourceError::InvalidData(
            "Baidu response contains no supported definitions".into(),
        ));
    }
    Ok(evidence)
}

fn push_entry(evidence: &mut Evidence, mut entry: BaiduEvidence) -> Result<bool, SourceError> {
    const RECORD_BUDGET: usize = 12 * 1024;
    if serde_json::to_vec(&entry)?.len() > RECORD_BUDGET {
        evidence.truncated = true;
        match &mut entry {
            BaiduEvidence::BasicSense {
                parts_of_speech_zh,
                syntactic_functions_zh,
                synonyms,
                antonyms,
                collocations,
                examples,
                headword_modifiers,
                ..
            } => {
                synonyms.clear();
                antonyms.clear();
                collocations.clear();
                examples.clear();
                headword_modifiers.clear();
                parts_of_speech_zh.truncate(4);
                syntactic_functions_zh.truncate(4);
            }
            BaiduEvidence::PronunciationDetail { citations, .. } => citations.clear(),
        }
    }
    if serde_json::to_vec(&entry)?.len() > RECORD_BUDGET {
        if let BaiduEvidence::BasicSense {
            parts_of_speech_zh,
            syntactic_functions_zh,
            ..
        } = &mut entry
        {
            parts_of_speech_zh.truncate(1);
            syntactic_functions_zh.truncate(1);
        }
    }
    evidence.push(EvidenceEntry::Baidu(entry))
}
