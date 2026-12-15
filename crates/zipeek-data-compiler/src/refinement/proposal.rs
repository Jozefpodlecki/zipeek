use serde::de::DeserializeOwned;
use std::iter;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use zipeek_data_protocol::{Dictionary, ModelProvenance, ReviewStatus};
use zipeek_core::cedict::normalize_pronunciation;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zipeek_data_protocol::difficulty::{
    DifficultyAssessment, DifficultyAssessmentOrigin, DifficultyTarget, VocabularyDifficultyContext, VocabularyDifficultyInput,
};
use zipeek_data_protocol::{
    EntryExampleSentence, ExampleSentence, ExampleSentenceId, LexicalEntry, validate_dictionary,
};

use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    jsonl::io_error,
    lookup::{Baseline, SourceIndex, entry_sources, numeric},
};

use super::generation::{
    PreviousExamples,
    examples::{permitted_pairs, target_matches, validate_checkpoint},
};
use super::revisions::EnrichmentRevision;
use super::workflow::Enrichment;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Batch {
    pub(super) baseline: Baseline,
    pub(super) entries: Vec<Proposal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Proposal {
    pub(super) entry: Value,
    pub(super) difficulty: Enrichment<Assessment>,
    pub(super) examples: Enrichment<Vec<Example>>,
    pub(super) editorial_note: String,
}

impl Proposal {
    pub(super) fn examples(&self) -> &[Example] {
        self.examples
            .retained()
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub(super) fn pending_enrichment(&self) -> bool {
        self.difficulty.is_pending() || self.examples.is_pending()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assessment {
    pub(super) framework_id: String,
    pub(super) version: u32,
    pub(super) scores: BTreeMap<String, Option<u8>>,
    pub(super) rationale: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) model_provenance: Option<ModelProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) input_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Example {
    pub(super) sense_index: usize,
    pub(super) chinese: String,
    pub(super) traditional: String,
    pub(super) pinyin: String,
    pub(super) english: String,
    pub(super) provider: String,
    pub(super) model: String,
}

#[derive(Debug, Serialize)]
struct AssessmentSummary {
    simplified: String,
    assessed_weight: u8,
    hundredths: Option<u16>,
    level: Option<u8>,
}

pub(super) fn invalid(reason: impl Into<String>) -> CompilerError {
    CompilerError::RefinementInvariant(reason.into())
}

fn next(value: &mut u32) -> Result<u32> {
    *value = value
        .checked_add(1)
        .ok_or_else(|| invalid("temporary identity overflow"))?;
    Ok(*value)
}

fn decode<T: DeserializeOwned>(value: Value) -> Result<T> {
    serde_json::from_value(value).map_err(CompilerError::ProposalDecode)
}

pub(super) fn materialize_entry(
    mut draft: Value,
    entry_id: &mut u32,
    sense_id: &mut u32,
) -> Result<LexicalEntry> {
    let object = draft
        .as_object_mut()
        .ok_or_else(|| invalid("entry must be an object"))?;
    if object.contains_key("id") || object.contains_key("review_status") {
        return Err(invalid(
            "proposal must not assign entry identity or review status",
        ));
    }
    object.insert("id".into(), json!(next(entry_id)?));
    object.insert("review_status".into(), json!("pending"));
    let senses = object
        .get_mut("senses")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| invalid("proposal requires senses"))?;
    if senses.is_empty() {
        return Err(invalid("proposal requires at least one sense"));
    }
    for sense in senses {
        let sense = sense
            .as_object_mut()
            .ok_or_else(|| invalid("sense must be an object"))?;
        if sense.contains_key("id") {
            return Err(invalid("proposal must not assign sense identity"));
        }
        sense.insert("id".into(), json!(next(sense_id)?));
    }

    if object
        .get("forms")
        .and_then(Value::as_array)
        .is_some_and(|forms| forms.iter().any(|form| form.get("sense_ids").is_some()))
    {
        return Err(invalid(
            "form sense links are not supported in new-entry proposals",
        ));
    }
    decode(draft)
}

fn validate_hsk(
    index: &SourceIndex,
    form: (&str, &str, &str),
    membership: Option<&zipeek_data_protocol::HskMembership>,
    frequency_rank: Option<u32>,
    sources: &[zipeek_data_protocol::SourceReference],
) -> Result<()> {
    let (simplified, traditional, pinyin) = form;
    if membership.is_none() && frequency_rank.is_none() {
        return Ok(());
    }
    let evidence = index
        .hsk_evidence(simplified, traditional, pinyin)?
        .ok_or_else(|| {
            invalid(format!(
                "no exact HSK source evidence for {simplified} {pinyin}"
            ))
        })?;
    if membership.is_some_and(|claim| {
        claim
            .hsk2
            .is_some_and(|band| evidence.membership.hsk2 != Some(band))
            || claim
                .hsk3
                .is_some_and(|band| evidence.membership.hsk3 != Some(band))
            || (claim.hsk2.is_none() && claim.hsk3.is_none())
    }) || frequency_rank.is_some_and(|rank| evidence.frequency_rank != Some(rank))
    {
        return Err(invalid(format!(
            "unsupported HSK or frequency claim for {simplified} {pinyin}"
        )));
    }
    if !evidence.sources.iter().any(|expected| {
        sources.iter().any(|source| {
            source.snapshot_id == expected.snapshot_id && source.record_id == expected.record_id
        })
    }) {
        return Err(invalid(format!(
            "missing exact HSK provenance for {simplified} {pinyin}"
        )));
    }
    Ok(())
}

pub(super) struct Prepared {
    pub(super) dictionary: Dictionary,
    pub(super) assessments: Vec<DifficultyAssessment>,
    pub(super) summary: Value,
    pub(super) proposal_sha256: String,
    pub(super) pending_enrichment: usize,
}

pub(super) fn prepare(path: &Path, index: &SourceIndex) -> Result<Prepared> {
    let bytes = fs::read(path).map_err(|error| io_error(path, error))?;
    prepare_bytes(&bytes, index)
}

pub const MAX_PROPOSALS_PER_BATCH: usize = 50;

pub(super) struct ReviewedBatch {
    pub path: PathBuf,
    pub sha256: String,
    pub kind: BatchKind,
}

#[derive(Clone, Copy)]
pub(super) enum BatchKind {
    Base,
    Enrichment,
}

pub(super) fn decode_batch(bytes: &[u8], kind: BatchKind) -> Result<Batch> {
    match kind {
        BatchKind::Base => serde_json::from_slice(bytes).map_err(CompilerError::ProposalDecode),
        BatchKind::Enrichment => serde_json::from_slice::<EnrichmentRevision>(bytes)
            .map(|revision| revision.batch)
            .map_err(CompilerError::ProposalDecode),
    }
}

pub(super) fn prepare_bytes(bytes: &[u8], index: &SourceIndex) -> Result<Prepared> {
    let digest = sha256_hex(bytes);
    let batch: Batch = serde_json::from_slice(bytes).map_err(CompilerError::ProposalDecode)?;
    prepare_batches(iter::once(Ok((batch, digest.clone()))), index, digest, true)
}

pub(super) fn prepare_collection(
    files: &[ReviewedBatch],
    index: &SourceIndex,
    digest: &str,
) -> Result<Prepared> {
    let batches = files.iter().map(|file| {
        let bytes = fs::read(&file.path).map_err(|error| io_error(&file.path, error))?;
        if sha256_hex(&bytes) != file.sha256 {
            return Err(super::CorpusError::ChangedBatch {
                path: file.path.clone(),
            }
            .into());
        }
        let batch = decode_batch(&bytes, file.kind)?;
        Ok((batch, file.sha256.clone()))
    });
    prepare_batches(batches, index, digest.to_owned(), false)
}

fn prepare_batches(
    batches: impl IntoIterator<Item = Result<(Batch, String)>>,
    index: &SourceIndex,
    proposal_sha256: String,
    include_difficulty_details: bool,
) -> Result<Prepared> {
    let mut candidate = index.dictionary.clone();
    let mut covered = index.accounted_cedict().clone();
    let mut spellings = BTreeSet::new();
    for entry in &candidate.entries {
        spellings.insert((entry.simplified.clone(), numeric(&entry.pinyin)));
        for form in &entry.forms {
            spellings.insert((form.simplified.clone(), numeric(&form.pinyin)));
        }
    }
    let mut sentences: BTreeSet<_> = candidate
        .example_sentences
        .iter()
        .map(|s| s.content.chinese.clone())
        .collect();
    let mut summaries = Vec::new();
    let mut assessments = Vec::new();
    let mut proposed_count = 0usize;
    let mut pending_enrichment = 0usize;
    for result in batches {
        let (batch, batch_sha256) = result?;
        if batch.baseline != index.baseline {
            return Err(invalid(
                "stale proposal baseline; regenerate or explicitly re-review",
            ));
        }
        if batch.entries.is_empty() || batch.entries.len() > MAX_PROPOSALS_PER_BATCH {
            return Err(invalid(format!(
                "expected 1–{MAX_PROPOSALS_PER_BATCH} proposed entries"
            )));
        }
        for proposal in batch.entries {
            proposed_count += 1;
            pending_enrichment += usize::from(proposal.pending_enrichment());
            validate_checkpoint(
                index,
                &proposal.entry,
                &[],
                PreviousExamples::default().history(),
                proposal.examples(),
            )?;
            let pairs = permitted_pairs(&proposal.entry)?;
            if proposal.editorial_note.trim().is_empty() {
                return Err(invalid("editorial note required"));
            }
            let entry = materialize_entry(
                proposal.entry,
                &mut candidate.entry_id_high_water,
                &mut candidate.sense_id_high_water,
            )?;
            let local_spellings = iter::once((&entry.simplified, &entry.pinyin))
                .chain(
                    entry
                        .forms
                        .iter()
                        .map(|form| (&form.simplified, &form.pinyin)),
                )
                .map(|(form, reading)| (form.clone(), numeric(reading)))
                .collect::<BTreeSet<_>>();
            if let Some((form, reading)) =
                local_spellings.iter().find(|key| spellings.contains(*key))
            {
                return Err(invalid(format!(
                    "existing or duplicate headword/reading: {form} {reading}"
                )));
            }
            spellings.extend(local_spellings);
            let mut new_source = false;
            let mut local_sources = BTreeSet::new();
            for source in entry_sources(&entry) {
                let snapshot = source.snapshot_id.get();
                let ordinal = source.record_id.get();
                let record = index
                    .record(snapshot, ordinal)
                    .ok_or_else(|| invalid("unknown source reference"))?;
                if !record.forms.iter().any(|form| {
                    form == &entry.simplified
                        || form == &entry.traditional
                        || entry.forms.iter().any(|variant| {
                            form == &variant.simplified || form == &variant.traditional
                        })
                }) {
                    return Err(invalid(format!(
                        "source {snapshot}:{ordinal} does not match proposed forms"
                    )));
                }
                if snapshot == 1 {
                    let exact = iter::once((&entry.simplified, &entry.traditional, &entry.pinyin))
                        .chain(
                            entry
                                .forms
                                .iter()
                                .map(|form| (&form.simplified, &form.traditional, &form.pinyin)),
                        )
                        .any(|(simplified, traditional, pinyin)| {
                            record.value["simplified"].as_str() == Some(simplified.as_str())
                                && record.value["traditional"].as_str()
                                    == Some(traditional.as_str())
                                && record
                                    .pinyin
                                    .iter()
                                    .any(|source| numeric(source) == numeric(pinyin))
                        });
                    if !exact {
                        return Err(invalid(format!(
                            "CEDICT record {ordinal} does not match any proposed form and reading"
                        )));
                    }
                }
                if snapshot == 1 && local_sources.insert(ordinal) {
                    if !covered.insert(ordinal) {
                        return Err(invalid(format!(
                            "CEDICT record {ordinal} already accounted for"
                        )));
                    }
                    new_source = true;
                }
            }
            if !new_source {
                return Err(invalid("new entry requires unaccounted CEDICT evidence"));
            }
            validate_hsk(
                index,
                (&entry.simplified, &entry.traditional, &entry.pinyin),
                entry.hsk.as_ref(),
                entry.frequency_rank,
                &entry.sources,
            )?;
            for form in &entry.forms {
                validate_hsk(
                    index,
                    (&form.simplified, &form.traditional, &form.pinyin),
                    form.hsk.as_ref(),
                    None,
                    &form.sources,
                )?;
            }
            if let Enrichment::Complete { value: assessment } = proposal.difficulty {
                if assessment
                    .scores
                    .get("frequency")
                    .is_some_and(Option::is_some)
                {
                    return Err(invalid(
                        "frequency band requires a verified corpus population",
                    ));
                }
                let methodology = candidate.difficulty.as_ref()
                    .ok_or_else(|| invalid("canonical difficulty methodology unavailable"))?
                    .vocabulary_methodology()?;
                let context = VocabularyDifficultyContext {
                    methodology,
                    input: VocabularyDifficultyInput::from_entry(&entry, None, normalize_pronunciation)?,
                };
                let input_sha256 = sha256_hex(&serde_json::to_vec(&context.fingerprint_input())
                    .map_err(CompilerError::Serialization)?);
                if assessment.input_sha256.as_ref().is_some_and(|digest| digest != &input_sha256) {
                    return Err(invalid("difficulty assessment input no longer matches lexical meaning or methodology"));
                }
                let assessment = DifficultyAssessment {
                    target: DifficultyTarget::Vocabulary {
                        entry_id: entry.id,
                        sense_id: None,
                    },
                    framework_id: assessment.framework_id,
                    version: assessment.version,
                    scores: assessment.scores,
                    rationale: assessment.rationale,
                    origin: DifficultyAssessmentOrigin::AiAssisted,
                    model_provenance: assessment.model_provenance,
                    proposal_sha256: Some(batch_sha256.clone()),
                    input_sha256: assessment.input_sha256,
                    editorial_note: proposal.editorial_note,
                    review_status: ReviewStatus::Pending,
                };
                let difficulty = candidate
                    .difficulty
                    .as_mut()
                    .ok_or_else(|| invalid("canonical difficulty methodology unavailable"))?;
                let score = difficulty.assessment_score(&assessment)?;
                if include_difficulty_details {
                    summaries.push(AssessmentSummary {
                        simplified: entry.simplified.clone(),
                        assessed_weight: score.assessed_weight,
                        hundredths: score.hundredths,
                        level: score.level,
                    });
                }
                difficulty.assessments.push(assessment.clone());
                assessments.push(assessment);
            }
            let examples = match proposal.examples {
                Enrichment::Complete { value } | Enrichment::Partial { value, .. } => value,
                Enrichment::Pending { .. } => Vec::new(),
            };
            if examples.len() > 3 {
                return Err(invalid("maximum three proposed examples per entry"));
            }
            for (order, example) in examples.into_iter().enumerate() {
                let sense = entry
                    .senses
                    .get(example.sense_index)
                    .ok_or_else(|| invalid("example sense index out of range"))?;
                if !target_matches(&pairs, &example.chinese, &example.traditional)
                    || !sentences.insert(example.chinese.clone())
                {
                    return Err(invalid("example must contain the target and be unique"));
                }
                let id = ExampleSentenceId::new(next(&mut candidate.sentence_id_high_water)?)?;
                let sentence: ExampleSentence = decode(
                    json!({"id":id,"content":{"chinese":example.chinese,"english":example.english,"pinyin":example.pinyin},"traditional":example.traditional,"source_kind":"ai_generated","model_provenance":{"provider":example.provider,"model":example.model},"review_status":"pending"}),
                )?;
                candidate.example_sentences.push(sentence);
                candidate
                    .entry_example_sentences
                    .push(EntryExampleSentence {
                        entry_id: entry.id,
                        sentence_id: id,
                        sense_id: Some(sense.id),
                        display_order: order as u32 + 1,
                    });
            }
            candidate.entries.push(entry);
        }
    }
    if proposed_count == 0 {
        return Err(invalid("no proposed entries to validate"));
    }
    candidate.canonicalize();
    validate_dictionary(&candidate)?;
    let summary = json!({"status":"structurally_valid_pending_editorial_review","new_entries":candidate.entries.len()-index.dictionary.entries.len(),"new_sentences":candidate.example_sentences.len()-index.dictionary.example_sentences.len(),"difficulty":summaries,"new_difficulty_assessments":assessments.len(),"pending_enrichment_entries":pending_enrichment,"canonical_written":false,"proposal_sha256":proposal_sha256});
    Ok(Prepared {
        dictionary: candidate,
        assessments,
        summary,
        proposal_sha256,
        pending_enrichment,
    })
}

pub fn validate(path: &Path, index: &SourceIndex) -> Result<Value> {
    Ok(prepare(path, index)?.summary)
}

#[cfg(test)]
mod tests {
    use super::{materialize_entry, prepare_bytes};
    use crate::lookup::SourceIndex;
    use crate::refinement::upgrade::upgrade_batch;
    use serde_json::{Value, json};
    use std::{fs, path::Path};
    #[test]
    fn staged_lexical_batch_is_read_only() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let index =
            SourceIndex::load(&root.join("data"), &root.join("../zipeek-db-gen/data")).unwrap();
        let mut batch: Value = serde_json::from_slice(
            &fs::read(root.join("data/proposals/cedict-2941-2960.json")).unwrap(),
        )
        .unwrap();
        upgrade_batch(&mut batch).unwrap();
        let result = prepare_bytes(&serde_json::to_vec(&batch).unwrap(), &index)
            .unwrap()
            .summary;
        assert_eq!(result["new_entries"], 19);
        assert_eq!(result["new_sentences"], 15);
        assert_eq!(result["canonical_written"], false);
        assert!(result["difficulty"][0]["hundredths"].is_null());
    }

    #[test]
    fn rejects_model_identities() {
        let mut entry = 10;
        let mut sense = 20;
        assert!(materialize_entry(json!({"id":11,"senses":[]}), &mut entry, &mut sense).is_err());
        assert!(materialize_entry(json!({"senses":[{"id":21}]}), &mut entry, &mut sense).is_err());
        assert!(
            materialize_entry(
                json!({"review_status":"reviewed","senses":[]}),
                &mut entry,
                &mut sense
            )
            .is_err()
        );
    }

    #[test]
    fn valid_lexical_candidates_survive_independently_pending_enrichment() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let index =
            SourceIndex::load(&root.join("data"), &root.join("../zipeek-db-gen/data")).unwrap();
        let mut batch: Value = serde_json::from_slice(
            &fs::read(root.join("data/proposals/cedict-2941-2960.json")).unwrap(),
        )
        .unwrap();
        upgrade_batch(&mut batch).unwrap();
        let original = prepare_bytes(&serde_json::to_vec(&batch).unwrap(), &index).unwrap();
        batch["entries"][0]["examples"] =
            json!({"status":"pending","reason":"model_repair_exhausted","attempts":2});
        batch["entries"][1]["difficulty"] =
            json!({"status":"pending","reason":"provider_transient","attempts":1});
        let retained = prepare_bytes(&serde_json::to_vec(&batch).unwrap(), &index).unwrap();
        assert_eq!(retained.dictionary.entries, original.dictionary.entries);
        assert_eq!(retained.pending_enrichment, 2);
        assert_eq!(retained.assessments.len() + 1, original.assessments.len());
        assert_eq!(
            retained.summary["new_entries"],
            original.summary["new_entries"]
        );
    }
}
