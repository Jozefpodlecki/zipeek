use super::{batch::insert_rows, value::{cell, row, Row}};
use crate::bulk::BULK_ROWS;
use crate::lexical::LexicalImportError;
use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::*;
use zipeek_data_protocol::visual::*;
use zipeek_db::native::Connection;
use zipeek_assets::sha256_hex;

fn provenance_fields(provenance: &VisualProvenance, review: ReviewStatus) -> Result<Row, LexicalImportError> {
    let origin = match provenance.origin {
        VisualOrigin::Editorial => "editorial",
        VisualOrigin::AiAssisted => "ai_assisted",
    };
    Ok(row![origin,
        provenance.model_provenance.as_ref().map(|model| model.provider.as_str()),
        provenance.model_provenance.as_ref().map(|model| model.model.as_str()),
        &provenance.proposal_sha256, review])
}

pub fn insert(connection: &Connection, dictionary: &Dictionary) -> Result<(), LexicalImportError> {
    let kinds = [RepresentationKind::Object, RepresentationKind::Action,
        RepresentationKind::Attribute, RepresentationKind::Scene, RepresentationKind::Metaphor];
    let rows = kinds.into_iter().map(|kind| Ok(row![kind as u32, kind.code()]))
        .collect::<Result<Vec<_>, LexicalImportError>>()?;
    insert_rows(connection, "visual_representation_kinds", &rows)?;
    insert_rows(connection, "visual_interpretation_types", &[
        row![VisualInterpretation::Standalone as u32, "standalone"],
        row![VisualInterpretation::Contextual as u32, "contextual"],
    ])?;
    insert_rows(connection, "visual_assessment_outcomes", &[
        row![VisualAssessmentOutcome::Representable as u32, "representable"],
        row![VisualAssessmentOutcome::NotRepresentable as u32, "not_representable"],
    ])?;
    let Some(data) = &dictionary.visual else { return Ok(()); };
    let stale = data.stale_senses(&dictionary.entries, sha256_hex, normalize_pronunciation)
        .map_err(|error| LexicalImportError::Source(error.to_string()))?;
    let method = &data.methodology;
    let id = &method.methodology_id;
    let version = method.version;
    insert_rows(connection, "visual_methodologies", &[row![id, version, &method.description,
        method.max_subject_chars, method.max_rationale_chars, method.max_family_memberships,
        method.max_representations, &method.fingerprint_contract, &method.definition_sha256]])?;
    let definitions = method.classifications.iter().map(|definition| {
        Ok(row![id, version, definition.kind as u32, &definition.description])
    }).collect::<Result<Vec<_>, LexicalImportError>>()?;
    insert_rows(connection, "visual_methodology_kinds", &definitions)?;
    for chunk in data.families.chunks(BULK_ROWS) {
        let mut families = Vec::new();
        let mut aliases = Vec::new();
        for family in chunk {
            let mut fields = row![&family.family_id, &family.label, VisualFamily::normalized_label(&family.label), &family.definition];
            fields.extend(provenance_fields(&family.provenance, family.review_status)?);
            families.push(fields);
            for alias in &family.aliases {
                aliases.push(row![VisualFamily::normalized_label(alias), &family.family_id, alias]);
            }
        }
        insert_rows(connection, "visual_families", &families)?;
        insert_rows(connection, "visual_family_aliases", &aliases)?;
    }
    for chunk in data.representations.chunks(BULK_ROWS) {
        let mut subjects = Vec::new();
        let mut memberships = Vec::new();
        for record in chunk {
            let mut fields = row![&record.representation_id, record.representation_kind as u32, &record.visual_subject];
            fields.extend(provenance_fields(&record.provenance, record.review_status)?);
            subjects.push(fields);
            for family_id in &record.family_ids {
                memberships.push(row![&record.representation_id, family_id]);
            }
        }
        insert_rows(connection, "visual_representations", &subjects)?;
        insert_rows(connection, "visual_family_members", &memberships)?;
    }
    for chunk in data.assessments.chunks(BULK_ROWS) {
        let mut assessments = Vec::new();
        let mut results = Vec::new();
        let mut links = Vec::new();
        for assessment in chunk {
            let mut fields = row![id, version, assessment.entry_id.get(), assessment.sense_id.get(),
                &assessment.rationale, &assessment.input_sha256,
                !stale.contains(&assessment.sense_id)];
            fields.extend(provenance_fields(&assessment.provenance, assessment.review_status)?);
            assessments.push(fields);
            results.push(row![id, version, assessment.sense_id.get(), assessment.outcome as u32]);
            for link in &assessment.representations {
                links.push(row![id, version, assessment.sense_id.get(), &link.representation_id,
                    link.interpretation as u32, &link.rationale, link.rank, link.review_status]);
            }
        }
        insert_rows(connection, "visual_assessments", &assessments)?;
        insert_rows(connection, "visual_assessment_results", &results)?;
        insert_rows(connection, "visual_assessment_representations", &links)?;
    }
    Ok(())
}
