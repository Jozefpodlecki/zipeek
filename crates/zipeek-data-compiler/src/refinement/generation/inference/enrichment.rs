use std::{collections::BTreeMap, future::Future};

use serde_json::{Value, json};
use zipeek_ai_client::{ToolMessage, ToolRole};
use zipeek_ai_protocol::prompts::difficulty_assessment;
use zipeek_data_protocol::ModelProvenance;
use zipeek_data_protocol::difficulty::*;
use zipeek_core::cedict::normalize_pronunciation;

use super::super::super::{
    proposal::{Assessment, Example, Proposal, invalid, materialize_entry},
    workflow::{Enrichment, PendingReason, Stage, pending_reason},
};
use super::super::{
    checkpoint::{RecordStages, fingerprint},
    examples,
    schema::{self, ExampleDraft, ExamplesDraft},
};
use super::Inference;
use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    lookup::SourceIndex,
};

impl Inference {
    pub async fn enrich(
        &self,
        index: &SourceIndex,
        stages: &RecordStages<'_>,
        prior: &[Proposal],
        previous: examples::ExampleHistory<'_>,
        proposal: &mut Proposal,
    ) -> Result<()> {
        self.enrich_difficulty(index, stages, proposal).await?;
        self.enrich_examples(index, stages, prior, previous, proposal)
            .await
    }

    pub async fn enrich_difficulty(
        &self,
        index: &SourceIndex,
        stages: &RecordStages<'_>,
        proposal: &mut Proposal,
    ) -> Result<()> {
        if proposal.difficulty.is_pending() {
            tracing::info!(
                stage = Stage::Difficulty.name(),
                "Assessing vocabulary metrics"
            );
            let methodology = index
                .dictionary
                .difficulty
                .as_ref()
                .ok_or_else(|| invalid("difficulty methodology unavailable"))?;
            let mut entry_id = 0;
            let mut sense_id = 0;
            let entry = materialize_entry(proposal.entry.clone(), &mut entry_id, &mut sense_id)?;
            let context = VocabularyDifficultyContext {
                methodology: methodology.vocabulary_methodology()?,
                input: VocabularyDifficultyInput::from_entry(&entry, None, normalize_pronunciation)?,
            };
            let difficulty_key = sha256_hex(&serde_json::to_vec(&context.fingerprint_input())
                .map_err(CompilerError::Serialization)?);
            let mut assessment = if let Some(value) =
                stages.read::<Assessment>(Stage::Difficulty, &difficulty_key)?
            {
                if value.input_sha256.as_deref() != Some(difficulty_key.as_str()) {
                    return Err(invalid("difficulty checkpoint input fingerprint mismatch"));
                }
                Enrichment::Complete { value }
            } else {
                let result = self
                    .enrichment(Stage::Difficulty, self.assess(&context, &difficulty_key))
                    .await?;
                if let Some(value) = result.complete() {
                    stages.write(Stage::Difficulty, &difficulty_key, value)?;
                }
                result
            };
            assessment.add_previous_attempts(proposal.difficulty.attempts());
            proposal.difficulty = assessment;
        }
        Ok(())
    }

    pub async fn enrich_examples(
        &self,
        index: &SourceIndex,
        stages: &RecordStages<'_>,
        prior: &[Proposal],
        previous: examples::ExampleHistory<'_>,
        proposal: &mut Proposal,
    ) -> Result<()> {
        if proposal.examples.is_pending() {
            tracing::info!(
                stage = Stage::Examples.name(),
                "Generating canonical example proposals"
            );
            let key = example_checkpoint_key(&proposal.entry, prior, previous)?;
            let mut result = if let Some(saved) =
                stages.read::<Vec<Example>>(Stage::Examples, &key)?
            {
                examples::validate_checkpoint(index, &proposal.entry, prior, previous, &saved)?;
                Enrichment::Complete { value: saved }
            } else {
                let mut retained = stages
                    .read::<Vec<Example>>(Stage::ExamplesProgress, &key)?
                    .unwrap_or_else(|| proposal.examples().to_vec());
                if !retained.starts_with(proposal.examples()) {
                    return Err(CompilerError::CheckpointCorrupt {
                        path: stages.path(Stage::ExamplesProgress),
                    });
                }
                examples::validate_checkpoint(index, &proposal.entry, prior, previous, &retained)?;
                let generated = self
                    .enrichment(
                        Stage::Examples,
                        self.examples(
                            index,
                            &proposal.entry,
                            prior,
                            previous,
                            &mut retained,
                            stages,
                            &key,
                        ),
                    )
                    .await?;
                match generated {
                    Enrichment::Complete { value } => {
                        stages.write(Stage::Examples, &key, &value)?;
                        Enrichment::Complete { value }
                    }
                    Enrichment::Pending { reason, attempts } if !retained.is_empty() => {
                        Enrichment::Partial {
                            value: retained,
                            reason,
                            attempts,
                        }
                    }
                    other => other,
                }
            };
            if !result
                .retained()
                .map_or(&[][..], Vec::as_slice)
                .starts_with(proposal.examples())
            {
                return Err(CompilerError::CheckpointCorrupt {
                    path: stages.path(Stage::Examples),
                });
            }
            result.add_previous_attempts(proposal.examples.attempts());
            proposal.examples = result;
        }
        Ok(())
    }

    pub(super) async fn enrichment<T>(
        &self,
        stage: Stage,
        operation: impl Future<Output = Result<T>>,
    ) -> Result<Enrichment<T>> {
        if self
            .enrichment_failures
            .borrow()
            .get(&stage)
            .copied()
            .unwrap_or(0)
            >= 3
        {
            return Ok(Enrichment::Pending {
                reason: PendingReason::CircuitOpen,
                attempts: 0,
            });
        }
        match operation.await {
            Ok(value) => {
                let mut failures = self.enrichment_failures.borrow_mut();
                let count = failures.entry(stage).or_default();
                if *count < 3 {
                    *count = 0;
                }
                Ok(Enrichment::Complete { value })
            }
            Err(error) => {
                let Some(reason) = pending_reason(stage, &error) else {
                    return Err(error);
                };
                let mut failures = self.enrichment_failures.borrow_mut();
                let count = failures.entry(stage).or_default();
                *count = count.saturating_add(1);
                tracing::warn!(stage = stage.name(), failure = ?reason, consecutive_failures = *count,
                    error = %error, "Enrichment pending; lexical acquisition can continue");
                Ok(Enrichment::Pending {
                    reason,
                    attempts: 1,
                })
            }
        }
    }

    async fn assess(&self, context: &VocabularyDifficultyContext, input_sha256: &str) -> Result<Assessment> {
        let methodology = &context.methodology;
        let definition = &methodology.definition;
        let mut scores = BTreeMap::new();
        let mut rationale = BTreeMap::new();
        for metric in &definition.metrics {
            scores.insert(metric.id.clone(), None);
        }
        let subjective = definition.metrics.iter()
            .filter(|metric| metric.assessment_method == AssessmentMethod::EditorialOrAi)
            .collect::<Vec<_>>();
        for metrics in subjective.chunks(6) {
            let ids = metrics.iter().map(|metric| metric.id.as_str()).collect::<Vec<_>>();
            tracing::info!(metrics = ?ids, "Difficulty rubric group");
            let request = difficulty_assessment::user(
                &methodology.framework.reference_population,
                &methodology.levels,
                &methodology.calibration,
                &context.input,
                &metrics,
            );
            let drafts: DifficultyMetricDrafts = self.structured_validated(Stage::Difficulty, schema::metrics(metrics), vec![
                ToolMessage::text(ToolRole::System, difficulty_assessment::SYSTEM),
                ToolMessage::text(ToolRole::User, request.to_string()),
            ], 1700, |drafts: &DifficultyMetricDrafts| {
                validate_subjective_drafts(metrics, drafts).map_err(|error| CompilerError::DifficultyDraft { metric: error.to_string() })
            }).await?;
            for (id, draft) in drafts {
                scores.insert(id.clone(), draft.score);
                rationale.insert(id, draft.rationale);
            }
        }
        Ok(Assessment {
            framework_id: methodology.framework.id.clone(),
            version: methodology.framework.version,
            scores,
            rationale,
            model_provenance: Some(self.config.provenance_for(Stage::Difficulty)),
            input_sha256: Some(input_sha256.to_owned()),
        })
    }

    async fn examples(
        &self,
        index: &SourceIndex,
        entry: &Value,
        prior: &[Proposal],
        previous: examples::ExampleHistory<'_>,
        retained: &mut Vec<Example>,
        stages: &RecordStages<'_>,
        key: &str,
    ) -> Result<Vec<Example>> {
        let provenance = self.config.provenance_for(Stage::Examples);
        let pairs = examples::permitted_pairs(entry)?;
        let request = json!({
            "entry": entry,
            "permitted_target_pairs": &pairs,
            "retained_examples": &*retained,
            "task": "Retain the supplied examples without changing them. Return only additional original examples when needed, or an empty array when no further examples are appropriate. The total retained set is limited to three."
        });
        let draft: ExamplesDraft = self
            .structured_with_recovery(
                Stage::Examples,
                schema::examples(),
                vec![
                    ToolMessage::text(ToolRole::System, examples::SYSTEM_PROMPT),
                    ToolMessage::text(ToolRole::User, request.to_string()),
                ],
                1200,
                (
                    |draft: &mut ExamplesDraft| examples::normalise_draft_readings(&pairs, draft),
                    |draft: &ExamplesDraft| {
                        examples::validate_draft(index, entry, prior, previous, draft)
                    },
                ),
                |draft: &ExamplesDraft| {
                    let valid = examples::valid_subset(index, entry, prior, previous, draft)?;
                    retain_examples(retained, valid, &provenance, stages, key)
                },
            )
            .await?;
        retain_examples(retained, draft.examples.iter(), &provenance, stages, key)?;
        examples::validate_checkpoint(index, entry, prior, previous, retained)?;
        Ok(retained.clone())
    }
}

fn example_checkpoint_key(
    entry: &Value,
    prior: &[Proposal],
    previous: examples::ExampleHistory<'_>,
) -> Result<String> {
    let prior_sentences = prior
        .iter()
        .flat_map(|proposal| {
            proposal
                .examples()
                .iter()
                .map(|example| example.chinese.as_str())
        })
        .collect::<Vec<_>>();
    if let Some(prefix) = previous.prefix_sha256() {
        fingerprint(&(
            "numeric-examples-corpus-v1",
            entry,
            examples::SYSTEM_PROMPT,
            schema::examples(),
            prior_sentences,
            prefix,
        ))
    } else {
        fingerprint(&(
            "numeric-examples-v1",
            entry,
            examples::SYSTEM_PROMPT,
            schema::examples(),
            prior_sentences,
        ))
    }
}

fn retain_examples<'a>(
    retained: &mut Vec<Example>,
    valid: impl IntoIterator<Item = &'a ExampleDraft>,
    provenance: &ModelProvenance,
    stages: &RecordStages<'_>,
    key: &str,
) -> Result<()> {
    let original_len = retained.len();
    for example in valid {
        if retained.len() >= 3 {
            break;
        }
        if retained
            .iter()
            .any(|previous| previous.chinese == example.chinese)
        {
            continue;
        }
        retained.push(Example {
            sense_index: example.sense_index,
            chinese: example.chinese.clone(),
            traditional: example.traditional.clone(),
            pinyin: example.pinyin.clone(),
            english: example.english.clone(),
            provider: provenance.provider.clone(),
            model: provenance.model.clone(),
        });
    }
    if retained.len() != original_len {
        stages.save_examples_progress(key, retained)?;
    }
    Ok(())
}
