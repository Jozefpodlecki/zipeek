const DEFINITION_PROJECTION: &str = r#"
SELECT to_json(struct_pack(
    exercise_code := v.exercise_code,
    implementation_code := i.code,
    implementation_version := i.contract_version,
    category := c.code,
    category_title := c.title,
    category_order := c.ordinal,
    material_capability := m.code,
    verdict_authority := a.code,
    title := v.title,
    presentation_description := v.presentation_description,
    icon_code := v.icon_code,
    configuration_tab := v.configuration_tab,
    quick := v.quick,
    configuration_order := v.configuration_order,
    playlist_order := v.playlist_order,
    description := v.description,
    visible_input_contract := v.visible_input_contract,
    learner_output_contract := v.learner_output_contract,
    enabled := v.enabled,
    stimuli := coalesce((
        SELECT list(struct_pack(role := x.role, kind := k.code, ordinal := x.ordinal,
            optional := x.optional, repeated := x.repeated) ORDER BY x.ordinal)
        FROM exercise_stimuli x JOIN exercise_stimulus_types k ON k.id = x.type_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    presentations := coalesce((
        SELECT list(struct_pack(role := x.role, kind := k.code, ordinal := x.ordinal,
            optional := x.optional, repeated := x.repeated) ORDER BY x.ordinal)
        FROM exercise_presentations x JOIN exercise_presentation_types k ON k.id = x.type_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    responses := coalesce((
        SELECT list(struct_pack(role := x.role, kind := k.code, ordinal := x.ordinal,
            optional := x.optional, repeated := x.repeated) ORDER BY x.ordinal)
        FROM exercise_responses x JOIN exercise_response_types k ON k.id = x.type_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    interactions := coalesce((
        SELECT list(struct_pack(role := x.role, kind := k.code, response_role := x.response_role,
            ordinal := x.ordinal, alternative_group := x.alternative_group) ORDER BY x.ordinal)
        FROM exercise_interactions x JOIN exercise_interaction_types k ON k.id = x.mechanic_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    capabilities := coalesce((
        SELECT list(k.code ORDER BY k.code)
        FROM exercise_capability_requirements x JOIN exercise_capability_types k ON k.id = x.type_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    feedback := coalesce((
        SELECT list(k.code ORDER BY k.code)
        FROM exercise_feedback x JOIN exercise_feedback_types k ON k.id = x.type_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    assessment_services := coalesce((
        SELECT list(k.code ORDER BY k.code)
        FROM exercise_assessment_services x JOIN exercise_external_services k ON k.id = x.type_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    variants := coalesce((
        SELECT list(struct_pack(code := a.code, ordinal := a.ordinal,
            stimuli := a.stimuli) ORDER BY a.ordinal)
        FROM (
            SELECT x.exercise_code, x.code, x.ordinal,
                coalesce(list(struct_pack(role := vs.stimulus_role, modality := m.code)
                    ORDER BY sr.ordinal) FILTER (WHERE m.code IS NOT NULL), []) AS stimuli
            FROM exercise_variants x
            LEFT JOIN exercise_variant_stimuli vs
                ON vs.exercise_code = x.exercise_code AND vs.variant_code = x.code
            LEFT JOIN exercise_stimuli sr
                ON sr.exercise_code = vs.exercise_code AND sr.role = vs.stimulus_role
            LEFT JOIN exercise_modalities m ON m.id = vs.modality_id
            GROUP BY x.exercise_code, x.code, x.ordinal
        ) a
        WHERE a.exercise_code = v.exercise_code
    ), []),
    mechanics := coalesce((
        SELECT list(DISTINCT k.code ORDER BY k.code)
        FROM exercise_interactions x
        JOIN exercise_interaction_types k ON k.id = x.mechanic_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    session_hosts := coalesce((
        SELECT list(h.code ORDER BY h.code)
        FROM exercise_hosts x
        JOIN exercise_session_hosts h ON h.id = x.host_id
        WHERE x.exercise_code = v.exercise_code
    ), []),
    preparations := coalesce((
        SELECT list(struct_pack(kind := p.kind, is_default := p.is_default,
            required_services := p.required_services) ORDER BY p.is_default DESC, p.kind)
        FROM (
            SELECT x.exercise_code, k.code AS kind, x.is_default,
                coalesce(list(s.code ORDER BY s.code) FILTER (WHERE s.code IS NOT NULL), [])
                    AS required_services
            FROM exercise_preparations x
            JOIN exercise_preparation_kinds k ON k.id = x.preparation_id
            LEFT JOIN exercise_preparation_services ps
                ON ps.exercise_code = x.exercise_code
                AND ps.preparation_id = x.preparation_id
            LEFT JOIN exercise_external_services s ON s.id = ps.service_id
            GROUP BY x.exercise_code, k.code, x.is_default
        ) p
        WHERE p.exercise_code = v.exercise_code
    ), [])
))::VARCHAR AS payload
FROM exercise_definitions v
JOIN exercise_implementations i ON i.id = v.implementation_id
JOIN exercise_categories c ON c.id = v.category_id
JOIN exercise_material_capabilities m ON m.id = v.material_capability_id
JOIN exercise_verdict_authorities a ON a.id = v.verdict_authority_id
"#;

pub fn exercise_catalogue_sql() -> String {
    format!("{DEFINITION_PROJECTION}\nWHERE v.enabled\nORDER BY v.playlist_order, v.exercise_code")
}

pub fn exercise_definition_sql() -> String {
    format!("{DEFINITION_PROJECTION}\nWHERE v.exercise_code = $1")
}
