use serde_json::json;
use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::*;
use zipeek_data_protocol::visual::*;

use crate::dictionary::VisualFamilySearch;
use crate::native::*;
use crate::refinement::*;
use super::super::{NativeRefinementError, RefinementRepository, tests::{attribution, changes, fixture}};
use super::VisualResearch;

fn seed_visual_methodology(repository: &RefinementRepository<'_>) {
    let method: VisualMethodology = serde_json::from_str(include_str!(
        "../../../../../zipeek-data-compiler/data/visual/methodology.json"
    )).unwrap();
    repository.execute("INSERT INTO visual_representation_kinds VALUES (1,'object'),(2,'action'),(3,'attribute'),(4,'scene'),(5,'metaphor')", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO visual_interpretation_types VALUES (1,'standalone'),(2,'contextual')", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO visual_assessment_outcomes VALUES (1,'representable'),(2,'not_representable')", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO visual_methodologies VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)", QueryParameters::new(&[
        &method.methodology_id, &method.version, &method.description, &method.max_subject_chars,
        &method.max_rationale_chars, &method.max_family_memberships, &method.max_representations,
        &method.fingerprint_contract, &method.definition_sha256,
    ])).unwrap();
    for definition in method.classifications {
        repository.execute("INSERT INTO visual_methodology_kinds VALUES ($1,$2,$3,$4)", QueryParameters::new(&[
            &method.methodology_id, &method.version, &(definition.kind as u32), &definition.description,
        ])).unwrap();
    }
}

fn proposal(repository: &RefinementRepository<'_>, research: &VisualResearch) -> VisualProposal {
    let draft = VisualAssessmentDraft {
        outcome: VisualAssessmentOutcome::Representable,
        rationale: "A written character can be illustrated in context.".into(),
        representations: vec![VisualDraft {
            representation_kind: RepresentationKind::Scene,
            interpretation: VisualInterpretation::Contextual,
            visual_subject: "A hand writing with a brush".into(),
            existing_family_ids: vec![],
            proposed_families: vec![VisualFamilyDraft {
                label: "Brush writing".into(),
                definition: "Visually similar scenes of a hand writing with a brush.".into(),
            }],
            rationale: "A contextual depiction of writing.".into(),
        }],
    };
    let mut bytes = serde_json::to_vec_pretty(&draft).unwrap();
    bytes.push(b'\n');
    VisualProposal {
        entry_id: research.entry.id,
        sense_id: research.entry.senses[0].id,
        input_sha256: research.input_sha256.clone(),
        proposal_sha256: repository.visual_digest(&bytes).unwrap(),
        model_provenance: ModelProvenance { provider: "fixture".into(), model: "fixture".into() },
        draft,
    }
}

#[test]
fn visual_native_input_matches_compiler_and_reuses_shared_records() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_visual_methodology(&repository);
    repository.execute("INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (2,1,2)", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO lexical_glosses VALUES (2,1,'written symbol')", QueryParameters::EMPTY).unwrap();
    let entry_id = LexicalEntryId::new(1).unwrap();
    let sense_id = SenseId::new(1).unwrap();
    let research = repository.visual_research(entry_id, sense_id).unwrap();
    let canonical: LexicalEntry = serde_json::from_value(json!({
        "id":1,"simplified":"字","traditional":"字","pinyin":"zì","kind":"word",
        "review_status":"pending","senses":[{"id":1,"glosses":["character"]}]
    })).unwrap();
    let expected = VisualInput::from_entry(&canonical, sense_id, &research.methodology, normalize_pronunciation).unwrap();
    assert_eq!(research.input_sha256, repository.visual_digest(&expected.fingerprint_bytes()).unwrap());
    let first = repository.commit_visual_proposal(research.revision, &proposal(&repository, &research)).unwrap();
    let second = repository.visual_research(entry_id, SenseId::new(2).unwrap()).unwrap();
    let second = repository.commit_visual_proposal(second.revision, &proposal(&repository, &second)).unwrap();
    assert_eq!(first.representations[0].representation_id, second.representations[0].representation_id);
    let session = DatabaseSession::new(database.connection());
    let assessments = session.visual_assessments(entry_id, None).unwrap();
    assert_eq!(assessments.len(), 2);
    assert!(assessments.iter().all(|assessment| assessment.input_current && assessment.review_status == ReviewStatus::Pending));
    let family = session.visual_families(&VisualFamilySearch::new("brush").unwrap()).unwrap();
    assert_eq!(family.len(), 1);
    let counts = repository.one("SELECT (SELECT count(*) FROM visual_representations) AS subjects, (SELECT count(*) FROM visual_family_members) AS families, (SELECT count(*) FROM visual_assessment_representations) AS links", QueryParameters::EMPTY).unwrap();
    assert_eq!(counts, json!({"subjects":1,"families":1,"links":2}));
    assert_eq!(session.visual_coverage().unwrap().unwrap().current_pending, 2);
}

#[test]
fn visual_lexical_change_marks_only_affected_assessment_and_protects_review() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_visual_methodology(&repository);
    repository.execute("INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (2,1,2)", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO lexical_glosses VALUES (2,1,'written symbol')", QueryParameters::EMPTY).unwrap();
    let entry_id = LexicalEntryId::new(1).unwrap();
    let sense_id = SenseId::new(1).unwrap();
    let second = repository.visual_research(entry_id, SenseId::new(2).unwrap()).unwrap();
    repository.commit_visual_proposal(second.revision, &proposal(&repository, &second)).unwrap();
    let research = repository.visual_research(entry_id, sense_id).unwrap();
    let original = proposal(&repository, &research);
    repository.commit_visual_proposal(research.revision, &original).unwrap();
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    repository.commit(&claim, changes(database.connection()), attribution(), 10).unwrap();
    let session = DatabaseSession::new(database.connection());
    let after = session.visual_assessments(entry_id, Some(sense_id)).unwrap();
    assert!(!after[0].input_current);
    assert!(session.visual_assessments(entry_id, Some(SenseId::new(2).unwrap())).unwrap()[0].input_current);
    assert!(matches!(repository.commit_visual_proposal(research.revision, &original), Err(NativeRefinementError::Conflict)));
    let research = repository.visual_research(entry_id, sense_id).unwrap();
    let revised = proposal(&repository, &research);
    repository.commit_visual_proposal(research.revision, &revised).unwrap();
    assert!(session.visual_assessments(entry_id, Some(sense_id)).unwrap()[0].input_current);
    repository.execute("UPDATE visual_assessment_representations SET review_status = 'reviewed' WHERE sense_id = 1", QueryParameters::EMPTY).unwrap();
    repository.execute("UPDATE lexical_glosses SET gloss = 'edited meaning' WHERE sense_id = 1", QueryParameters::EMPTY).unwrap();
    repository.transaction(|| repository.invalidate_visual(1)).unwrap();
    let research = repository.visual_research(entry_id, sense_id).unwrap();
    assert!(matches!(repository.commit_visual_proposal(research.revision, &proposal(&repository, &research)), Err(NativeRefinementError::Protected)));
    assert_eq!(session.visual_assessments(entry_id, Some(sense_id)).unwrap()[0].representations[0].association.review_status, ReviewStatus::Reviewed);
}

#[test]
fn visual_failed_association_rolls_back_new_family_and_subject() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_visual_methodology(&repository);
    repository.execute("DELETE FROM visual_interpretation_types WHERE code = 'contextual'", QueryParameters::EMPTY).unwrap();
    let research = repository.visual_research(LexicalEntryId::new(1).unwrap(), SenseId::new(1).unwrap()).unwrap();
    assert!(repository.commit_visual_proposal(research.revision, &proposal(&repository, &research)).is_err());
    let counts = repository.one("SELECT (SELECT count(*) FROM visual_families) AS families, (SELECT count(*) FROM visual_representations) AS subjects, (SELECT count(*) FROM visual_assessments) AS assessments, (SELECT count(*) FROM visual_family_members) AS memberships", QueryParameters::EMPTY).unwrap();
    assert_eq!(counts, json!({"families":0,"subjects":0,"assessments":0,"memberships":0}));
}

#[test]
fn visual_digest_preserves_binary_bytes() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    assert_eq!(repository.visual_digest(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(repository.visual_digest(&[0, 255, 128]).unwrap(), "f742b965f156c10374bc23aea96e3a8aff8facd6fc079defeaa30219ad86f211");
}

#[test]
fn assessed_image_query_requires_current_reviewed_exact_sense_dependencies() {
    use super::super::tests::{seed_vocabulary_methodology, difficulty_drafts, difficulty_attribution};
    use crate::dictionary::assessed_visual_candidates_sql;
    let database=fixture();
    let repository=RefinementRepository::new(database.connection());
    seed_visual_methodology(&repository);
    seed_vocabulary_methodology(&repository);
    repository.prepare_difficulty().unwrap();
    for _ in 0..2 {
        let claim: Claim=serde_json::from_value(repository.claim(RefinementCapability::Difficulty,3).unwrap()).unwrap();
        let research=repository.difficulty_research(&claim).unwrap();
        repository.commit_difficulty(&claim,&research.input_sha256,difficulty_drafts(&research),difficulty_attribution(),1).unwrap();
    }
    let research=repository.visual_research(LexicalEntryId::new(1).unwrap(),SenseId::new(1).unwrap()).unwrap();
    let mut candidate=proposal(&repository,&research);
    candidate.draft.representations[0].interpretation=VisualInterpretation::Standalone;
    candidate.draft.representations[0].representation_kind=RepresentationKind::Object;
    candidate.draft.representations[0].visual_subject="A brush".into();
    let mut bytes=serde_json::to_vec_pretty(&candidate.draft).unwrap();bytes.push(b'\n');
    candidate.proposal_sha256=repository.visual_digest(&bytes).unwrap();
    repository.commit_visual_proposal(research.revision,&candidate).unwrap();
    let query=|| repository.rows(&assessed_visual_candidates_sql(),QueryParameters::new(&[&"[1]"])).unwrap();
    assert!(query().is_empty());
    for sql in ["UPDATE visual_assessments SET review_status='reviewed'",
        "UPDATE visual_representations SET review_status='reviewed'",
        "UPDATE visual_families SET review_status='reviewed'",
        "UPDATE visual_assessment_representations SET review_status='reviewed'",
        "UPDATE difficulty_assessment_results SET review_status='reviewed'"] {
        repository.execute(sql,QueryParameters::EMPTY).unwrap();
    }
    let admitted=query();assert_eq!(admitted.len(),1);assert_eq!(admitted[0]["sense_id"],1);
    assert_eq!(admitted[0]["subject"],"A brush");
    let membership=crate::dictionary::assessed_visual_entry_membership_sql();
    let sql=format!("SELECT w.id FROM lexical_entry_proficiency_projection w WHERE {membership} LIMIT 1");
    assert_eq!(repository.rows(&sql,QueryParameters::new(&[&"[]",&"[]",&"[]",&"[]"])).unwrap().len(),1);
    assert!(repository.rows(&sql,QueryParameters::new(&[&"[\"unmatched\"]",&"[\"unmatched\"]",&"[]",&"[]"])).unwrap().is_empty());
    repository.execute("UPDATE visual_assessments SET input_current=false",QueryParameters::EMPTY).unwrap();
    assert!(query().is_empty());
    repository.execute("UPDATE visual_assessments SET input_current=true",QueryParameters::EMPTY).unwrap();
    repository.execute("UPDATE difficulty_assessment_values SET score=4 WHERE metric_id='visual'",QueryParameters::EMPTY).unwrap();
    assert!(query().is_empty());
}

#[test]
fn visual_capability_jobs_commit_and_retain_current_assessments() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_visual_methodology(&repository);
    repository.handle(RefinementRequest::PrepareVisual).unwrap();
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::VisualRepresentation, 3).unwrap()).unwrap();
    assert_eq!(claim.target, "visual:sense:1:1");
    let research = repository.visual_claim_research(&claim).unwrap();
    let mut attribution = attribution();
    attribution.contract = VISUAL_INPUT_CONTRACT.into();
    repository.handle(RefinementRequest::CommitVisual {
        claim: claim.clone(), input_sha256: research.input_sha256.clone(),
        draft: proposal(&repository, &research).draft, attribution, latency_ms: 10,
    }).unwrap();
    assert!(repository.claim(RefinementCapability::VisualRepresentation, 3).unwrap().is_null());
    repository.execute("UPDATE refinement_jobs SET state='pending' WHERE target=$1", QueryParameters::new(&[&claim.target])).unwrap();
    let retained: Claim = serde_json::from_value(repository.claim(RefinementCapability::VisualRepresentation, 3).unwrap()).unwrap();
    repository.handle(RefinementRequest::Finish { claim: retained, state: JobOutcome::Completed, decision: None, error: None, retry_after_ms: 0, latency_ms: 1 }).unwrap();
    assert!(repository.visual_research(research.entry.id, research.entry.senses[0].id).unwrap().existing.unwrap().input_current);
}

#[test]
fn visual_reassessment_can_change_representability() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_visual_methodology(&repository);
    let entry_id = LexicalEntryId::new(1).unwrap();
    let sense_id = SenseId::new(1).unwrap();
    let research = repository.visual_research(entry_id, sense_id).unwrap();
    repository.commit_visual_proposal(research.revision, &proposal(&repository, &research)).unwrap();
    repository.execute("UPDATE lexical_glosses SET gloss = 'an abstract concept' WHERE sense_id = 1", QueryParameters::EMPTY).unwrap();
    repository.transaction(|| repository.invalidate_visual(1)).unwrap();
    let research = repository.visual_research(entry_id, sense_id).unwrap();
    let mut revised = proposal(&repository, &research);
    revised.draft.outcome = VisualAssessmentOutcome::NotRepresentable;
    revised.draft.rationale = "No unambiguous depiction establishes this abstract meaning.".into();
    revised.draft.representations.clear();
    let mut bytes = serde_json::to_vec_pretty(&revised.draft).unwrap();
    bytes.push(b'\n');
    revised.proposal_sha256 = repository.visual_digest(&bytes).unwrap();
    repository.commit_visual_proposal(research.revision, &revised).unwrap();
    let after = repository.visual_research(entry_id, sense_id).unwrap().existing.unwrap();
    assert!(after.input_current);
    assert_eq!(after.outcome, VisualAssessmentOutcome::NotRepresentable);
    assert!(after.representations.is_empty());
}
