const FAMILY_RECORD: &str = r#"struct_pack(
    family_id := f.family_id, label := f.label, definition := f.definition,
    aliases := coalesce((SELECT list(a.alias ORDER BY a.alias) FROM visual_family_aliases a
                         WHERE a.family_id = f.family_id), []),
    provenance := struct_pack(origin := f.origin,
        model_provenance := CASE WHEN f.model_provider IS NOT NULL
            THEN struct_pack(provider := f.model_provider, model := f.model_name) END,
        proposal_sha256 := f.proposal_sha256),
    review_status := f.review_status
)"#;

const REPRESENTATION_RECORD: &str = r#"struct_pack(
    representation_id := r.representation_id, representation_kind := k.code,
    visual_subject := r.visual_subject,
    family_ids := coalesce((SELECT list(m.family_id ORDER BY m.family_id) FROM visual_family_members m
                            WHERE m.representation_id = r.representation_id), []),
    provenance := struct_pack(origin := r.origin,
        model_provenance := CASE WHEN r.model_provider IS NOT NULL
            THEN struct_pack(provider := r.model_provider, model := r.model_name) END,
        proposal_sha256 := r.proposal_sha256),
    review_status := r.review_status
)"#;

pub fn visual_assessments_sql() -> String {
    format!(r#"
WITH selected AS (
    SELECT a.*, o.code AS outcome
    FROM visual_assessments a JOIN visual_assessment_results result USING (methodology_id, version, sense_id) JOIN visual_assessment_outcomes o ON o.id = result.outcome_id
    WHERE a.methodology_id = $1 AND a.version = $2 AND a.entry_id = $3
        AND ($4 IS NULL OR a.sense_id = $4)
), selected_links AS (
    SELECT l.* FROM visual_assessment_representations l
    JOIN selected s USING (methodology_id, version, sense_id)
), selected_subjects AS (
    SELECT DISTINCT representation_id FROM selected_links
), selected_members AS (
    SELECT m.* FROM visual_family_members m JOIN selected_subjects s USING (representation_id)
), family_records AS (
    SELECT f.family_id, {FAMILY_RECORD} AS family_record FROM visual_families f
    WHERE f.family_id IN (SELECT family_id FROM selected_members)
), family_groups AS (
    SELECT m.representation_id, list(f.family_record ORDER BY m.family_id) AS families
    FROM selected_members m JOIN family_records f USING (family_id) GROUP BY m.representation_id
), representation_records AS (
    SELECT r.representation_id, {REPRESENTATION_RECORD} AS representation_record,
        coalesce(f.families, []) AS families
    FROM visual_representations r JOIN selected_subjects s USING (representation_id)
    JOIN visual_representation_kinds k ON k.id = r.kind_id
    LEFT JOIN family_groups f USING (representation_id)
), link_groups AS (
    SELECT l.methodology_id, l.version, l.sense_id,
        list(struct_pack(
            association := struct_pack(representation_id := l.representation_id,
                interpretation := i.code, rationale := l.rationale, rank := l.rank,
                review_status := l.review_status),
            representation := r.representation_record, families := r.families
        ) ORDER BY l.rank) AS representations
    FROM selected_links l JOIN representation_records r USING (representation_id)
    JOIN visual_interpretation_types i ON i.id = l.interpretation_id
    GROUP BY l.methodology_id, l.version, l.sense_id
)
SELECT to_json(struct_pack(
    methodology_id := a.methodology_id, version := a.version, entry_id := a.entry_id,
    sense_id := a.sense_id, outcome := a.outcome, rationale := a.rationale,
    input_sha256 := a.input_sha256, input_current := a.input_current,
    provenance := struct_pack(origin := a.origin,
        model_provenance := CASE WHEN a.model_provider IS NOT NULL
            THEN struct_pack(provider := a.model_provider, model := a.model_name) END,
        proposal_sha256 := a.proposal_sha256),
    review_status := a.review_status, representations := coalesce(l.representations, [])
))::VARCHAR AS payload
FROM selected a LEFT JOIN link_groups l USING (methodology_id, version, sense_id)
ORDER BY a.sense_id
"#)
}

pub fn visual_family_search_sql() -> String {
    format!(r#"
SELECT to_json({FAMILY_RECORD})::VARCHAR AS payload FROM visual_families f
WHERE contains(f.normalized_label, $1) OR contains(lower(f.definition), $1)
    OR EXISTS (SELECT 1 FROM visual_family_aliases a WHERE a.family_id = f.family_id
               AND contains(a.normalized_alias, $1))
ORDER BY (f.normalized_label = $1) DESC,
    starts_with(f.normalized_label, $1) DESC, f.normalized_label, f.family_id
LIMIT $2
"#)
}

pub fn visual_families_for_proposal_sql() -> String {
    format!(r#"
WITH requested_ids AS (SELECT unnest(json_extract_string($1, '$[*]')) AS id),
requested_names AS (SELECT unnest(json_extract_string($2, '$[*]')) AS name)
SELECT to_json({FAMILY_RECORD})::VARCHAR AS payload FROM visual_families f
WHERE f.family_id IN (SELECT id FROM requested_ids)
    OR f.normalized_label IN (SELECT name FROM requested_names)
    OR EXISTS (SELECT 1 FROM visual_family_aliases a WHERE a.family_id = f.family_id
        AND a.normalized_alias IN (SELECT name FROM requested_names))
ORDER BY f.family_id
"#)
}

pub fn visual_representations_by_id_sql() -> String {
    format!(r#"
SELECT to_json({REPRESENTATION_RECORD})::VARCHAR AS payload
FROM visual_representations r JOIN visual_representation_kinds k ON k.id = r.kind_id
WHERE r.representation_id IN (SELECT unnest(json_extract_string($1, '$[*]')))
ORDER BY r.representation_id
"#)
}

pub const VISUAL_METHODOLOGY_SQL: &str = r#"
SELECT to_json(struct_pack(methodology_id := m.methodology_id, version := m.version,
    description := m.description, max_subject_chars := m.max_subject_chars,
    max_rationale_chars := m.max_rationale_chars, max_family_memberships := m.max_family_memberships,
    max_representations := m.max_representations, fingerprint_contract := m.fingerprint_contract,
    definition_sha256 := m.definition_sha256,
    classifications := coalesce((SELECT list(struct_pack(kind := k.code, description := d.description)
        ORDER BY d.kind_id) FROM visual_methodology_kinds d
        JOIN visual_representation_kinds k ON k.id = d.kind_id
        WHERE d.methodology_id = m.methodology_id AND d.version = m.version), [])
))::VARCHAR AS payload
FROM visual_methodologies m WHERE m.methodology_id = $1 AND m.version = $2
"#;

pub const VISUAL_COVERAGE_SQL: &str = r#"
WITH selected AS (
    SELECT a.*, result.outcome_id FROM visual_assessments a JOIN visual_assessment_results result USING (methodology_id, version, sense_id) WHERE a.methodology_id = $1 AND a.version = $2
), totals AS (
    SELECT (SELECT count(*) FROM lexical_senses) AS sense_targets,
        count(*) FILTER (WHERE input_current AND review_status = 'pending') AS current_pending,
        count(*) FILTER (WHERE input_current AND review_status = 'reviewed') AS current_reviewed,
        count(*) FILTER (WHERE NOT input_current) AS stale,
        count(*) FILTER (WHERE input_current AND outcome_id=1) AS current_representable,
        count(*) FILTER (WHERE input_current AND outcome_id=2) AS current_not_representable,
        count(*) FILTER (WHERE NOT input_current AND review_status='reviewed') AS stale_reviewed,
        count(*) AS assessment_count
    FROM selected
), usable_links AS (
    SELECT count(*) AS reviewed_representation_links
    FROM selected a JOIN visual_assessment_representations l USING (methodology_id, version, sense_id)
    JOIN visual_representations r USING (representation_id)
    JOIN visual_assessment_outcomes o ON o.id = a.outcome_id
    WHERE a.input_current AND a.review_status = 'reviewed' AND o.code = 'representable'
        AND l.review_status = 'reviewed' AND r.review_status = 'reviewed'
        AND NOT EXISTS (SELECT 1 FROM visual_family_members m JOIN visual_families f USING (family_id)
                        WHERE m.representation_id = r.representation_id AND f.review_status <> 'reviewed')
)
SELECT to_json(struct_pack(sense_targets := t.sense_targets, current_pending := t.current_pending,
    current_reviewed := t.current_reviewed, stale := t.stale,
    missing := t.sense_targets - t.assessment_count,
    reviewed_representation_links := u.reviewed_representation_links,
    current_representable := t.current_representable,
    current_not_representable := t.current_not_representable,
    stale_reviewed := t.stale_reviewed))::VARCHAR AS payload
FROM totals t CROSS JOIN usable_links u
WHERE EXISTS (SELECT 1 FROM visual_methodologies WHERE methodology_id = $1 AND version = $2)
"#;

/// Strict standalone image admission. Entry/source filters precede this query;
/// no row limit is applied before assessment and dependency checks.
const ASSESSED_VISUAL_ROWS_SQL: &str = r#"
SELECT a.entry_id,a.sense_id,r.representation_id,r.visual_subject AS subject,
    list_sort((SELECT list(m.family_id) FROM visual_family_members m
        WHERE m.representation_id=r.representation_id)) AS family_ids,
    false AS contextual
FROM visual_assessments a
JOIN visual_assessment_results result USING(methodology_id,version,sense_id)
JOIN visual_assessment_outcomes o ON o.id=result.outcome_id
JOIN visual_assessment_representations l USING(methodology_id,version,sense_id)
JOIN visual_interpretation_types i ON i.id=l.interpretation_id
JOIN visual_representations r USING(representation_id)
JOIN visual_representation_kinds k ON k.id=r.kind_id
JOIN difficulty_assessment_details d ON d.entry_id=a.entry_id AND d.sense_id=a.sense_id
    AND d.framework_id='zipeek-difficulty' AND d.version=1 AND d.entity_type='vocabulary'
JOIN difficulty_assessment_values v ON v.framework_id=d.framework_id AND v.version=d.version
    AND v.entity_type=d.entity_type AND v.target_key=d.target_key AND v.metric_id='visual'
WHERE a.methodology_id='zipeek-visual-representation' AND a.version=3
    AND a.input_current AND a.review_status='reviewed' AND o.code='representable'
    AND l.review_status='reviewed' AND i.code='standalone' AND r.review_status='reviewed'
    AND k.code IN ('object','action','attribute','scene')
    AND d.input_current AND d.review_status='reviewed' AND v.score BETWEEN 1 AND 3
    AND EXISTS (SELECT 1 FROM visual_family_members m WHERE m.representation_id=r.representation_id)
    AND NOT EXISTS (SELECT 1 FROM visual_family_members m JOIN visual_families f USING(family_id)
        WHERE m.representation_id=r.representation_id AND f.review_status <> 'reviewed')
    AND EXISTS (SELECT 1 FROM lexical_glosses g WHERE g.sense_id=a.sense_id AND length(trim(g.gloss)) BETWEEN 1 AND 160)
"#;

pub fn assessed_visual_candidates_sql() -> String {
    format!("{ASSESSED_VISUAL_ROWS_SQL} AND a.entry_id IN (SELECT unnest(json_extract_string($1,'$[*]'))::UINTEGER) ORDER BY a.entry_id,a.sense_id,l.rank,r.representation_id")
}

pub fn assessed_visual_entry_membership_sql() -> String {
    format!(r#"EXISTS ({ASSESSED_VISUAL_ROWS_SQL} AND a.entry_id=w.id
        AND (json_array_length(?)=0 OR EXISTS (SELECT 1 FROM lexical_sense_categories sc
            JOIN categories c ON c.id=sc.category_id JOIN category_ancestry ancestry ON ancestry.descendant_slug=c.slug
            WHERE sc.sense_id=a.sense_id AND ancestry.ancestor_slug IN (SELECT unnest(json_extract_string(?,'$[*]')))))
        AND (json_array_length(?)=0 OR EXISTS (SELECT 1 FROM lexical_sense_pos pos
            WHERE pos.sense_id=a.sense_id AND pos.code IN (SELECT unnest(json_extract_string(?,'$[*]'))))))"#)
}
