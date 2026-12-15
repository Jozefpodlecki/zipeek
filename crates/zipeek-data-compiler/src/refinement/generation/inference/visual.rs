use zipeek_core::cedict::normalize_pronunciation;
use serde::Deserialize;
use zipeek_ai_client::{ToolMessage, ToolRole};
use zipeek_ai_protocol::prompts::visual_representation as prompt;
use zipeek_data_protocol::{LexicalEntry, SenseId};
use zipeek_data_protocol::visual::*;

use super::Inference;
use super::super::checkpoint::fingerprint;
use super::super::super::workflow::{Enrichment, PendingReason, Stage};
use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    visual,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VisualResponse {
    assessment: Option<VisualAssessmentDraft>,
}

impl Inference {
    pub async fn propose_visual(
        &self,
        dataset: &VisualDataset,
        discovery: &VisualDiscovery<'_>,
        entry: &LexicalEntry,
        sense_id: SenseId,
        input: &VisualInput,
        input_sha256: &str,
    ) -> Result<Enrichment<VisualProposal>> {
        let stage = Stage::VisualRepresentation;
        let request = prompt::user(&dataset.methodology, discovery, input);
        let schema = visual::response_schema(&dataset.methodology);
        let make_proposal = |draft: VisualAssessmentDraft| -> Result<VisualProposal> {
            Ok(VisualProposal {
                entry_id: entry.id,
                sense_id,
                input_sha256: input_sha256.to_owned(),
                proposal_sha256: fingerprint(&draft)?,
                model_provenance: self.config.provenance_for(stage),
                draft,
            })
        };
        let result = self.enrichment(stage, self.structured_with_recovery(
            stage,
            schema,
            vec![
                ToolMessage::text(ToolRole::System, prompt::SYSTEM),
                ToolMessage::text(ToolRole::User, request.to_string()),
            ],
            4096,
            (
                |response: &mut VisualResponse| {
                    if let Some(draft) = &mut response.assessment {
                        draft.canonicalize();
                    }
                },
                |response: &VisualResponse| {
                    if let Some(draft) = &response.assessment {
                        discovery.validate_references(draft).map_err(CompilerError::VisualDraft)?;
                        let proposal = make_proposal(draft.clone())?;
                        dataset.validate_proposal(entry, &proposal, sha256_hex, normalize_pronunciation)
                            .map_err(CompilerError::VisualDraft)?;
                    }
                    Ok(())
                },
            ),
            |_| Ok(()),
        )).await?;
        match result {
            Enrichment::Complete { value } => {
                let Some(draft) = value.assessment else {
                    return Ok(Enrichment::Pending {
                        reason: PendingReason::VisualUnresolved,
                        attempts: 1,
                    });
                };
                Ok(Enrichment::Complete { value: make_proposal(draft)? })
            }
            Enrichment::Pending { reason, attempts } => {
                Ok(Enrichment::Pending { reason, attempts })
            }
            Enrichment::Partial { .. } => Err(CompilerError::RefinementInvariant(
                "visual inference cannot produce a partial sense assessment".into(),
            )),
        }
    }
}
