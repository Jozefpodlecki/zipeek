CREATE TABLE linguistic_property_types (
    code VARCHAR PRIMARY KEY NOT NULL,
    domain_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE language_property_assertions (
    property_code VARCHAR NOT NULL REFERENCES linguistic_property_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    state VARCHAR NOT NULL CHECK (state IN ('present', 'absent', 'unknown')),
    PRIMARY KEY (property_code, source_id)
);

CREATE TABLE variety_property_assertions (
    variety_code VARCHAR NOT NULL REFERENCES language_varieties(code),
    property_code VARCHAR NOT NULL REFERENCES linguistic_property_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    state VARCHAR NOT NULL CHECK (state IN ('present', 'absent', 'unknown')),
    PRIMARY KEY (variety_code, property_code, source_id)
);

CREATE TABLE dictionary_capability_types (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE dictionary_capabilities (
    capability_code VARCHAR PRIMARY KEY NOT NULL REFERENCES dictionary_capability_types(code),
    coverage VARCHAR NOT NULL CHECK (coverage IN ('available', 'partial', 'absent', 'unknown'))
);

CREATE TABLE graphic_unit_types (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE graphic_units (
    id UINTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    label VARCHAR NOT NULL
);

CREATE TABLE graphic_unit_classifications (
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    type_code VARCHAR NOT NULL REFERENCES graphic_unit_types(code),
    PRIMARY KEY (unit_id, type_code)
);

CREATE TABLE graphic_unit_scripts (
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    script_code VARCHAR NOT NULL REFERENCES scripts(code),
    PRIMARY KEY (unit_id, script_code)
);

CREATE TABLE graphic_unit_representations (
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(text) > 0),
    PRIMARY KEY (unit_id, ordinal)
);

CREATE TABLE graphic_relation_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE graphic_unit_relations (
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    related_unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    relation_code VARCHAR NOT NULL REFERENCES graphic_relation_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (unit_id, related_unit_id, relation_code, source_id),
    CHECK (unit_id <> related_unit_id)
);

CREATE TABLE graphic_layout_operators (
    code VARCHAR PRIMARY KEY NOT NULL,
    minimum_children UINTEGER NOT NULL CHECK (minimum_children > 0),
    maximum_children UINTEGER CHECK (maximum_children >= minimum_children)
);

CREATE TABLE graphic_component_roles (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE graphic_decompositions (
    id UINTEGER PRIMARY KEY NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE graphic_decomposition_nodes (
    decomposition_id UINTEGER NOT NULL REFERENCES graphic_decompositions(id),
    node_id UINTEGER NOT NULL CHECK (node_id > 0),
    operator_code VARCHAR REFERENCES graphic_layout_operators(code),
    unit_id UINTEGER REFERENCES graphic_units(id),
    role_code VARCHAR REFERENCES graphic_component_roles(code),
    PRIMARY KEY (decomposition_id, node_id),
    CHECK ((operator_code IS NULL) <> (unit_id IS NULL))
);

CREATE TABLE graphic_decomposition_edges (
    decomposition_id UINTEGER NOT NULL,
    parent_node_id UINTEGER NOT NULL,
    child_node_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (decomposition_id, child_node_id),
    UNIQUE (decomposition_id, parent_node_id, ordinal),
    FOREIGN KEY (decomposition_id, parent_node_id) REFERENCES graphic_decomposition_nodes(decomposition_id, node_id),
    FOREIGN KEY (decomposition_id, child_node_id) REFERENCES graphic_decomposition_nodes(decomposition_id, node_id),
    CHECK (parent_node_id <> child_node_id)
);

CREATE TABLE graphic_indexing_schemes (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE graphic_index_categories (
    id UINTEGER PRIMARY KEY NOT NULL,
    scheme_code VARCHAR NOT NULL REFERENCES graphic_indexing_schemes(code),
    category_key VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    UNIQUE (scheme_code, category_key)
);

CREATE TABLE graphic_index_category_units (
    category_id UINTEGER NOT NULL REFERENCES graphic_index_categories(id),
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    role_code VARCHAR NOT NULL CHECK (role_code IN ('canonical', 'variant')),
    PRIMARY KEY (category_id, unit_id)
);

CREATE TABLE graphic_index_assignments (
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    category_id UINTEGER NOT NULL REFERENCES graphic_index_categories(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    residual_strokes UINTEGER,
    PRIMARY KEY (unit_id, category_id, source_id)
);

CREATE TABLE graphic_glyphs (
    id UINTEGER PRIMARY KEY NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    style_code VARCHAR NOT NULL,
    context_code VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    asset_key VARCHAR NOT NULL
);

CREATE TABLE graphic_strokes (
    glyph_id UINTEGER NOT NULL REFERENCES graphic_glyphs(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    geometry_asset_key VARCHAR NOT NULL,
    PRIMARY KEY (glyph_id, ordinal)
);

CREATE TABLE orthographic_features (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE orthographic_feature_values (
    feature_code VARCHAR NOT NULL REFERENCES orthographic_features(code),
    value_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    PRIMARY KEY (feature_code, value_code)
);

CREATE TABLE orthography_features (
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    feature_code VARCHAR NOT NULL REFERENCES orthographic_features(code),
    PRIMARY KEY (orthography_code, feature_code)
);

CREATE TABLE orthographic_unit_features (
    orthography_code VARCHAR NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    feature_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (orthography_code, unit_id, feature_code, value_code, source_id),
    FOREIGN KEY (orthography_code, feature_code) REFERENCES orthography_features(orthography_code, feature_code),
    FOREIGN KEY (feature_code, value_code) REFERENCES orthographic_feature_values(feature_code, value_code)
);

CREATE TABLE lexical_entry_types (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE grammatical_categories (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE lexical_entries (
    id UINTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    review_status VARCHAR NOT NULL
);

CREATE TABLE lexical_entry_type_assignments (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    type_code VARCHAR NOT NULL REFERENCES lexical_entry_types(code),
    PRIMARY KEY (entry_id, type_code)
);

CREATE TABLE lexical_entry_pos (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    category_code VARCHAR NOT NULL REFERENCES grammatical_categories(code),
    PRIMARY KEY (entry_id, category_code)
);

CREATE TABLE lexical_forms (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    form_id UINTEGER NOT NULL CHECK (form_id > 0),
    PRIMARY KEY (entry_id, form_id)
);

CREATE TABLE lexical_form_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE lexical_form_classifications (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    type_code VARCHAR NOT NULL REFERENCES lexical_form_types(code),
    PRIMARY KEY (entry_id, form_id, type_code),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_lemmas (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (entry_id, form_id),
    UNIQUE (entry_id, ordinal),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_form_representations (
    id UINTEGER PRIMARY KEY NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(text) > 0),
    UNIQUE (entry_id, form_id, id),
    UNIQUE (id, orthography_code),
    UNIQUE (entry_id, form_id, orthography_code, ordinal),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_representation_features (
    representation_id UINTEGER NOT NULL,
    orthography_code VARCHAR NOT NULL,
    feature_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (representation_id, feature_code, value_code),
    FOREIGN KEY (representation_id, orthography_code) REFERENCES lexical_form_representations(id, orthography_code),
    FOREIGN KEY (orthography_code, feature_code) REFERENCES orthography_features(orthography_code, feature_code),
    FOREIGN KEY (feature_code, value_code) REFERENCES orthographic_feature_values(feature_code, value_code)
);

CREATE TABLE lexical_representation_segmentations (
    id UINTEGER PRIMARY KEY NOT NULL,
    representation_id UINTEGER NOT NULL REFERENCES lexical_form_representations(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (id, representation_id)
);

CREATE TABLE lexical_representation_segments (
    segmentation_id UINTEGER NOT NULL REFERENCES lexical_representation_segmentations(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    start_scalar UINTEGER NOT NULL CHECK (start_scalar >= 0),
    end_scalar UINTEGER NOT NULL CHECK (end_scalar > start_scalar),
    PRIMARY KEY (segmentation_id, ordinal)
);

CREATE TABLE lexical_senses (
    id UINTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    review_status VARCHAR NOT NULL,
    UNIQUE (entry_id, id),
    UNIQUE (entry_id, ordinal)
);

CREATE TABLE lexical_sense_pos (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    category_code VARCHAR NOT NULL REFERENCES grammatical_categories(code),
    PRIMARY KEY (sense_id, category_code)
);

CREATE TABLE lexical_sense_definitions (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    definition VARCHAR NOT NULL,
    PRIMARY KEY (sense_id, language_code, ordinal)
);

CREATE TABLE lexical_sense_glosses (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    gloss VARCHAR NOT NULL,
    PRIMARY KEY (sense_id, language_code, ordinal)
);

CREATE TABLE lexical_usage_labels (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE lexical_sense_usage_labels (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    label_code VARCHAR NOT NULL REFERENCES lexical_usage_labels(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (sense_id, label_code, source_id)
);

CREATE TABLE lexical_form_usage_labels (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    label_code VARCHAR NOT NULL REFERENCES lexical_usage_labels(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (entry_id, form_id, label_code, source_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_sense_varieties (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    variety_code VARCHAR NOT NULL REFERENCES language_varieties(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (sense_id, variety_code, source_id)
);

CREATE TABLE lexical_sense_form_restrictions (
    entry_id UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    PRIMARY KEY (entry_id, sense_id, form_id),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_relation_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE lexical_entry_relations (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    related_entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    relation_code VARCHAR NOT NULL REFERENCES lexical_relation_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (entry_id, related_entry_id, relation_code, source_id),
    CHECK (entry_id <> related_entry_id)
);

CREATE TABLE lexical_form_relations (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    related_form_id UINTEGER NOT NULL,
    relation_code VARCHAR NOT NULL REFERENCES lexical_relation_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (entry_id, form_id, related_form_id, relation_code, source_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id),
    FOREIGN KEY (entry_id, related_form_id) REFERENCES lexical_forms(entry_id, form_id),
    CHECK (form_id <> related_form_id)
);

CREATE TABLE lexical_sense_relations (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    related_sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    relation_code VARCHAR NOT NULL REFERENCES lexical_relation_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (sense_id, related_sense_id, relation_code, source_id),
    CHECK (sense_id <> related_sense_id)
);

CREATE TABLE grammatical_features (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE grammatical_feature_values (
    feature_code VARCHAR NOT NULL REFERENCES grammatical_features(code),
    value_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    PRIMARY KEY (feature_code, value_code)
);

CREATE TABLE grammatical_feature_scopes (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE grammatical_feature_applicability (
    feature_code VARCHAR NOT NULL REFERENCES grammatical_features(code),
    scope_code VARCHAR NOT NULL REFERENCES grammatical_feature_scopes(code),
    category_code VARCHAR NOT NULL REFERENCES grammatical_categories(code),
    PRIMARY KEY (feature_code, scope_code, category_code)
);

CREATE TABLE grammatical_feature_roles (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE grammatical_feature_bundles (
    id UINTEGER PRIMARY KEY NOT NULL
);

CREATE TABLE grammatical_feature_bundle_members (
    bundle_id UINTEGER NOT NULL REFERENCES grammatical_feature_bundles(id),
    role_code VARCHAR NOT NULL REFERENCES grammatical_feature_roles(code),
    feature_code VARCHAR NOT NULL REFERENCES grammatical_features(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    state VARCHAR NOT NULL CHECK (state IN ('known', 'unknown', 'not_applicable')),
    value_code VARCHAR,
    PRIMARY KEY (bundle_id, role_code, feature_code, ordinal),
    FOREIGN KEY (feature_code, value_code) REFERENCES grammatical_feature_values(feature_code, value_code),
    CHECK ((state = 'known') = (value_code IS NOT NULL))
);

CREATE TABLE lexical_entry_feature_bundles (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    bundle_id UINTEGER NOT NULL REFERENCES grammatical_feature_bundles(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (entry_id, bundle_id, source_id)
);

CREATE TABLE lexical_sense_feature_bundles (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    bundle_id UINTEGER NOT NULL REFERENCES grammatical_feature_bundles(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (sense_id, bundle_id, source_id)
);

CREATE TABLE morphological_paradigms (
    id UINTEGER PRIMARY KEY NOT NULL,
    code VARCHAR NOT NULL UNIQUE,
    category_code VARCHAR NOT NULL REFERENCES grammatical_categories(code),
    kind VARCHAR NOT NULL CHECK (kind IN ('conjugation', 'declension', 'other')),
    label VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE morphological_paradigm_slots (
    paradigm_id UINTEGER NOT NULL REFERENCES morphological_paradigms(id),
    slot_id UINTEGER NOT NULL CHECK (slot_id > 0),
    feature_bundle_id UINTEGER NOT NULL REFERENCES grammatical_feature_bundles(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (paradigm_id, slot_id),
    UNIQUE (paradigm_id, ordinal)
);

CREATE TABLE lexical_entry_paradigms (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    paradigm_id UINTEGER NOT NULL REFERENCES morphological_paradigms(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    PRIMARY KEY (entry_id, paradigm_id)
);

CREATE TABLE lexical_slot_overrides (
    entry_id UINTEGER NOT NULL,
    paradigm_id UINTEGER NOT NULL,
    slot_id UINTEGER NOT NULL,
    state VARCHAR NOT NULL CHECK (state IN ('replace', 'supplement', 'unknown', 'defective', 'not_applicable')),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    PRIMARY KEY (entry_id, paradigm_id, slot_id),
    UNIQUE (entry_id, paradigm_id, slot_id, state),
    FOREIGN KEY (entry_id, paradigm_id) REFERENCES lexical_entry_paradigms(entry_id, paradigm_id),
    FOREIGN KEY (paradigm_id, slot_id) REFERENCES morphological_paradigm_slots(paradigm_id, slot_id)
);

CREATE TABLE lexical_inflections (
    entry_id UINTEGER NOT NULL,
    paradigm_id UINTEGER NOT NULL,
    slot_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    slot_state VARCHAR NOT NULL CHECK (slot_state IN ('replace', 'supplement')),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (entry_id, paradigm_id, slot_id, form_id),
    UNIQUE (entry_id, paradigm_id, slot_id, ordinal),
    FOREIGN KEY (entry_id, paradigm_id, slot_id, slot_state) REFERENCES lexical_slot_overrides(entry_id, paradigm_id, slot_id, state),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE morpheme_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE morphemes (
    id UINTEGER PRIMARY KEY NOT NULL,
    type_code VARCHAR NOT NULL REFERENCES morpheme_types(code),
    label VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE morpheme_realizations (
    morpheme_id UINTEGER NOT NULL REFERENCES morphemes(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    text VARCHAR NOT NULL,
    PRIMARY KEY (morpheme_id, ordinal)
);

CREATE TABLE morphological_patterns (
    id UINTEGER PRIMARY KEY NOT NULL,
    code VARCHAR NOT NULL UNIQUE,
    description VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE morphological_pattern_variables (
    pattern_id UINTEGER NOT NULL REFERENCES morphological_patterns(id),
    variable_code VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (pattern_id, variable_code),
    UNIQUE (pattern_id, ordinal)
);

CREATE TABLE morphological_pattern_representations (
    id UINTEGER PRIMARY KEY NOT NULL,
    pattern_id UINTEGER NOT NULL REFERENCES morphological_patterns(id),
    orthography_code VARCHAR REFERENCES orthographies(code),
    transcription_code VARCHAR REFERENCES transcription_systems(code),
    UNIQUE (id, pattern_id),
    CHECK ((orthography_code IS NULL) <> (transcription_code IS NULL))
);

CREATE TABLE morphological_pattern_slots (
    representation_id UINTEGER NOT NULL,
    pattern_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    variable_code VARCHAR,
    literal_text VARCHAR,
    PRIMARY KEY (representation_id, ordinal),
    FOREIGN KEY (representation_id, pattern_id) REFERENCES morphological_pattern_representations(id, pattern_id),
    FOREIGN KEY (pattern_id, variable_code) REFERENCES morphological_pattern_variables(pattern_id, variable_code),
    CHECK ((variable_code IS NULL) <> (literal_text IS NULL))
);

CREATE TABLE morphological_member_roles (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE morphological_analyses (
    id UINTEGER PRIMARY KEY NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    pattern_id UINTEGER REFERENCES morphological_patterns(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (id, entry_id, form_id),
    UNIQUE (id, pattern_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE morphological_analysis_members (
    analysis_id UINTEGER NOT NULL REFERENCES morphological_analyses(id),
    member_id UINTEGER NOT NULL CHECK (member_id > 0),
    morpheme_id UINTEGER NOT NULL REFERENCES morphemes(id),
    role_code VARCHAR NOT NULL REFERENCES morphological_member_roles(code),
    PRIMARY KEY (analysis_id, member_id)
);

CREATE TABLE morphological_alignment_spans (
    analysis_id UINTEGER NOT NULL,
    member_id UINTEGER NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    representation_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    start_scalar UINTEGER NOT NULL CHECK (start_scalar >= 0),
    end_scalar UINTEGER NOT NULL CHECK (end_scalar > start_scalar),
    PRIMARY KEY (analysis_id, member_id, representation_id, ordinal),
    FOREIGN KEY (analysis_id, member_id) REFERENCES morphological_analysis_members(analysis_id, member_id),
    FOREIGN KEY (analysis_id, entry_id, form_id) REFERENCES morphological_analyses(id, entry_id, form_id),
    FOREIGN KEY (entry_id, form_id, representation_id) REFERENCES lexical_form_representations(entry_id, form_id, id)
);

CREATE TABLE morphological_alignment_slot_bindings (
    analysis_id UINTEGER NOT NULL,
    member_id UINTEGER NOT NULL,
    representation_id UINTEGER NOT NULL,
    span_ordinal UINTEGER NOT NULL,
    pattern_id UINTEGER NOT NULL,
    variable_code VARCHAR NOT NULL,
    PRIMARY KEY (analysis_id, member_id, representation_id, span_ordinal, pattern_id, variable_code),
    FOREIGN KEY (analysis_id, member_id, representation_id, span_ordinal) REFERENCES morphological_alignment_spans(analysis_id, member_id, representation_id, ordinal),
    FOREIGN KEY (analysis_id, pattern_id) REFERENCES morphological_analyses(id, pattern_id),
    FOREIGN KEY (pattern_id, variable_code) REFERENCES morphological_pattern_variables(pattern_id, variable_code)
);

CREATE TABLE phonological_unit_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE phonological_units (
    id UINTEGER PRIMARY KEY NOT NULL,
    type_code VARCHAR NOT NULL REFERENCES phonological_unit_types(code),
    label VARCHAR NOT NULL,
    variety_code VARCHAR REFERENCES language_varieties(code)
);

CREATE TABLE phonological_features (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE phonological_feature_values (
    feature_code VARCHAR NOT NULL REFERENCES phonological_features(code),
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (feature_code, value_code)
);

CREATE TABLE phonological_unit_features (
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    feature_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (unit_id, feature_code, value_code),
    FOREIGN KEY (feature_code, value_code) REFERENCES phonological_feature_values(feature_code, value_code)
);

CREATE TABLE pronunciations (
    id UINTEGER PRIMARY KEY NOT NULL,
    variety_code VARCHAR REFERENCES language_varieties(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE pronunciation_segments (
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    position UINTEGER NOT NULL CHECK (position > 0),
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    PRIMARY KEY (pronunciation_id, position)
);

CREATE TABLE pronunciation_constituents (
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    id UINTEGER NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    start_position UINTEGER NOT NULL,
    end_position UINTEGER NOT NULL,
    PRIMARY KEY (pronunciation_id, id),
    FOREIGN KEY (pronunciation_id, start_position) REFERENCES pronunciation_segments(pronunciation_id, position),
    FOREIGN KEY (pronunciation_id, end_position) REFERENCES pronunciation_segments(pronunciation_id, position),
    CHECK (end_position >= start_position)
);

CREATE TABLE pronunciation_prosody (
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    id UINTEGER NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    start_position UINTEGER NOT NULL,
    end_position UINTEGER NOT NULL,
    PRIMARY KEY (pronunciation_id, id),
    FOREIGN KEY (pronunciation_id, start_position) REFERENCES pronunciation_segments(pronunciation_id, position),
    FOREIGN KEY (pronunciation_id, end_position) REFERENCES pronunciation_segments(pronunciation_id, position),
    CHECK (end_position >= start_position)
);

CREATE TABLE pronunciation_transcriptions (
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    system_code VARCHAR NOT NULL REFERENCES transcription_systems(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL,
    PRIMARY KEY (pronunciation_id, system_code, ordinal)
);

CREATE TABLE lexical_form_pronunciations (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    PRIMARY KEY (entry_id, form_id, pronunciation_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_form_pronunciation_senses (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    pronunciation_id UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    PRIMARY KEY (entry_id, form_id, pronunciation_id, sense_id),
    FOREIGN KEY (entry_id, form_id, pronunciation_id) REFERENCES lexical_form_pronunciations(entry_id, form_id, pronunciation_id),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE lexical_pronunciation_alignments (
    id UINTEGER PRIMARY KEY NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    representation_id UINTEGER NOT NULL,
    segmentation_id UINTEGER NOT NULL,
    pronunciation_id UINTEGER NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (id, segmentation_id, pronunciation_id),
    FOREIGN KEY (entry_id, form_id, representation_id) REFERENCES lexical_form_representations(entry_id, form_id, id),
    FOREIGN KEY (segmentation_id, representation_id) REFERENCES lexical_representation_segmentations(id, representation_id),
    FOREIGN KEY (entry_id, form_id, pronunciation_id) REFERENCES lexical_form_pronunciations(entry_id, form_id, pronunciation_id)
);

CREATE TABLE lexical_pronunciation_alignment_links (
    alignment_id UINTEGER NOT NULL,
    segmentation_id UINTEGER NOT NULL,
    pronunciation_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    graphic_segment_ordinal UINTEGER,
    phonological_position UINTEGER,
    PRIMARY KEY (alignment_id, ordinal),
    FOREIGN KEY (alignment_id, segmentation_id, pronunciation_id) REFERENCES lexical_pronunciation_alignments(id, segmentation_id, pronunciation_id),
    FOREIGN KEY (segmentation_id, graphic_segment_ordinal) REFERENCES lexical_representation_segments(segmentation_id, ordinal),
    FOREIGN KEY (pronunciation_id, phonological_position) REFERENCES pronunciation_segments(pronunciation_id, position),
    CHECK (graphic_segment_ordinal IS NOT NULL OR phonological_position IS NOT NULL)
);

CREATE TABLE graphic_unit_readings (
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    PRIMARY KEY (unit_id, pronunciation_id)
);

CREATE TABLE pronunciation_audio_assets (
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    asset_key VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (pronunciation_id, asset_key)
);

CREATE TABLE orthographic_rules (
    id UINTEGER PRIMARY KEY NOT NULL,
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    code VARCHAR NOT NULL,
    explanation VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (orthography_code, code),
    UNIQUE (id, orthography_code)
);

CREATE TABLE orthographic_rule_conditions (
    rule_id UINTEGER NOT NULL,
    orthography_code VARCHAR NOT NULL,
    role_code VARCHAR NOT NULL,
    feature_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (rule_id, role_code, feature_code, value_code),
    FOREIGN KEY (rule_id, orthography_code) REFERENCES orthographic_rules(id, orthography_code),
    FOREIGN KEY (orthography_code, feature_code) REFERENCES orthography_features(orthography_code, feature_code),
    FOREIGN KEY (feature_code, value_code) REFERENCES orthographic_feature_values(feature_code, value_code)
);

CREATE TABLE orthographic_rule_phonological_conditions (
    rule_id UINTEGER NOT NULL REFERENCES orthographic_rules(id),
    role_code VARCHAR NOT NULL,
    feature_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (rule_id, role_code, feature_code, value_code),
    FOREIGN KEY (feature_code, value_code) REFERENCES phonological_feature_values(feature_code, value_code)
);

CREATE TABLE orthographic_rule_pronunciation_results (
    rule_id UINTEGER NOT NULL REFERENCES orthographic_rules(id),
    role_code VARCHAR NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    PRIMARY KEY (rule_id, role_code, unit_id)
);

CREATE TABLE phonological_rules (
    id UINTEGER PRIMARY KEY NOT NULL,
    variety_code VARCHAR REFERENCES language_varieties(code),
    code VARCHAR NOT NULL,
    explanation VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE grammatical_constructions (
    id UINTEGER PRIMARY KEY NOT NULL,
    code VARCHAR NOT NULL UNIQUE,
    label VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE grammatical_construction_slots (
    construction_id UINTEGER NOT NULL REFERENCES grammatical_constructions(id),
    role_code VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    category_code VARCHAR REFERENCES grammatical_categories(code),
    feature_bundle_id UINTEGER REFERENCES grammatical_feature_bundles(id),
    PRIMARY KEY (construction_id, role_code),
    UNIQUE (construction_id, ordinal)
);

CREATE TABLE grammatical_construction_agreements (
    construction_id UINTEGER NOT NULL,
    controller_role VARCHAR NOT NULL,
    dependent_role VARCHAR NOT NULL,
    feature_code VARCHAR NOT NULL REFERENCES grammatical_features(code),
    PRIMARY KEY (construction_id, controller_role, dependent_role, feature_code),
    FOREIGN KEY (construction_id, controller_role) REFERENCES grammatical_construction_slots(construction_id, role_code),
    FOREIGN KEY (construction_id, dependent_role) REFERENCES grammatical_construction_slots(construction_id, role_code),
    CHECK (controller_role <> dependent_role)
);

CREATE TABLE sentences (
    id UINTEGER PRIMARY KEY NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE sentence_representations (
    id UINTEGER PRIMARY KEY NOT NULL,
    sentence_id UINTEGER NOT NULL REFERENCES sentences(id),
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    text VARCHAR NOT NULL
);

CREATE TABLE sentence_translations (
    sentence_id UINTEGER NOT NULL REFERENCES sentences(id),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL,
    PRIMARY KEY (sentence_id, language_code, ordinal)
);

CREATE TABLE sentence_analyses (
    id UINTEGER PRIMARY KEY NOT NULL,
    representation_id UINTEGER NOT NULL REFERENCES sentence_representations(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE sentence_tokens (
    analysis_id UINTEGER NOT NULL REFERENCES sentence_analyses(id),
    token_id UINTEGER NOT NULL CHECK (token_id > 0),
    start_scalar UINTEGER NOT NULL CHECK (start_scalar >= 0),
    end_scalar UINTEGER NOT NULL CHECK (end_scalar > start_scalar),
    PRIMARY KEY (analysis_id, token_id)
);

CREATE TABLE sentence_token_analyses (
    analysis_id UINTEGER NOT NULL,
    token_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    sense_id UINTEGER,
    feature_bundle_id UINTEGER REFERENCES grammatical_feature_bundles(id),
    PRIMARY KEY (analysis_id, token_id, ordinal),
    FOREIGN KEY (analysis_id, token_id) REFERENCES sentence_tokens(analysis_id, token_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE syntactic_relation_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE sentence_dependencies (
    analysis_id UINTEGER NOT NULL,
    dependent_id UINTEGER NOT NULL,
    head_id UINTEGER NOT NULL,
    relation_code VARCHAR NOT NULL REFERENCES syntactic_relation_types(code),
    PRIMARY KEY (analysis_id, dependent_id, head_id, relation_code),
    FOREIGN KEY (analysis_id, dependent_id) REFERENCES sentence_tokens(analysis_id, token_id),
    FOREIGN KEY (analysis_id, head_id) REFERENCES sentence_tokens(analysis_id, token_id),
    CHECK (dependent_id <> head_id)
);

CREATE TABLE grammatical_construction_examples (
    construction_id UINTEGER NOT NULL REFERENCES grammatical_constructions(id),
    sentence_id UINTEGER NOT NULL REFERENCES sentences(id),
    PRIMARY KEY (construction_id, sentence_id)
);

CREATE TABLE lexical_sense_examples (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    sentence_id UINTEGER NOT NULL REFERENCES sentences(id),
    PRIMARY KEY (sense_id, sentence_id)
);

CREATE TABLE semantic_concepts (
    id UINTEGER PRIMARY KEY NOT NULL,
    external_key VARCHAR UNIQUE
);

CREATE TABLE semantic_concept_labels (
    concept_id UINTEGER NOT NULL REFERENCES semantic_concepts(id),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    label VARCHAR NOT NULL,
    PRIMARY KEY (concept_id, language_code, ordinal)
);

CREATE TABLE lexical_sense_concepts (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    concept_id UINTEGER NOT NULL REFERENCES semantic_concepts(id),
    relation_code VARCHAR NOT NULL CHECK (relation_code IN ('exact', 'broader', 'narrower', 'related')),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (sense_id, concept_id, relation_code, source_id)
);

CREATE TABLE pronunciation_lessons (
    id VARCHAR PRIMARY KEY NOT NULL,
    title VARCHAR NOT NULL,
    explanation VARCHAR NOT NULL
);

CREATE TABLE pronunciation_lesson_units (
    lesson_id VARCHAR NOT NULL REFERENCES pronunciation_lessons(id),
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    PRIMARY KEY (lesson_id, unit_id)
);

CREATE TABLE pronunciation_lesson_examples (
    lesson_id VARCHAR NOT NULL REFERENCES pronunciation_lessons(id),
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    PRIMARY KEY (lesson_id, pronunciation_id)
);

CREATE TABLE pronunciation_lesson_rules (
    lesson_id VARCHAR NOT NULL REFERENCES pronunciation_lessons(id),
    rule_id UINTEGER NOT NULL REFERENCES orthographic_rules(id),
    PRIMARY KEY (lesson_id, rule_id)
);

CREATE TABLE learning_target_types (
    code VARCHAR PRIMARY KEY NOT NULL,
    recognition_domain VARCHAR NOT NULL
);

CREATE TABLE learning_targets (
    target_type VARCHAR NOT NULL REFERENCES learning_target_types(code),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    PRIMARY KEY (target_type, item_id)
);

CREATE TABLE lexical_entry_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'lexical_entry'),
    item_id VARCHAR NOT NULL,
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (entry_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE lexical_sense_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'lexical_sense'),
    item_id VARCHAR NOT NULL,
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (sense_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE lexical_form_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'lexical_form'),
    item_id VARCHAR NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    PRIMARY KEY (target_type, item_id),
    UNIQUE (entry_id, form_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE graphic_unit_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'graphic_unit'),
    item_id VARCHAR NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES graphic_units(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (unit_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE graphic_index_category_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'graphic_index_category'),
    item_id VARCHAR NOT NULL,
    category_id UINTEGER NOT NULL REFERENCES graphic_index_categories(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (category_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE graphic_decomposition_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'graphic_decomposition'),
    item_id VARCHAR NOT NULL,
    decomposition_id UINTEGER NOT NULL REFERENCES graphic_decompositions(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (decomposition_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE morpheme_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'morpheme'),
    item_id VARCHAR NOT NULL,
    morpheme_id UINTEGER NOT NULL REFERENCES morphemes(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (morpheme_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE morphological_paradigm_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'morphological_paradigm'),
    item_id VARCHAR NOT NULL,
    paradigm_id UINTEGER NOT NULL REFERENCES morphological_paradigms(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (paradigm_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE morphological_slot_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'morphological_slot'),
    item_id VARCHAR NOT NULL,
    entry_id UINTEGER NOT NULL,
    paradigm_id UINTEGER NOT NULL,
    slot_id UINTEGER NOT NULL,
    PRIMARY KEY (target_type, item_id),
    UNIQUE (entry_id, paradigm_id, slot_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    FOREIGN KEY (entry_id, paradigm_id) REFERENCES lexical_entry_paradigms(entry_id, paradigm_id),
    FOREIGN KEY (paradigm_id, slot_id) REFERENCES morphological_paradigm_slots(paradigm_id, slot_id)
);

CREATE TABLE pronunciation_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'pronunciation'),
    item_id VARCHAR NOT NULL,
    pronunciation_id UINTEGER NOT NULL REFERENCES pronunciations(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (pronunciation_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE phonological_unit_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'phonological_unit'),
    item_id VARCHAR NOT NULL,
    unit_id UINTEGER NOT NULL REFERENCES phonological_units(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (unit_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE orthographic_rule_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'orthographic_rule'),
    item_id VARCHAR NOT NULL,
    rule_id UINTEGER NOT NULL REFERENCES orthographic_rules(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (rule_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE phonological_rule_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'phonological_rule'),
    item_id VARCHAR NOT NULL,
    rule_id UINTEGER NOT NULL REFERENCES phonological_rules(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (rule_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE grammar_construction_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'grammar_construction'),
    item_id VARCHAR NOT NULL,
    construction_id UINTEGER NOT NULL REFERENCES grammatical_constructions(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (construction_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE sentence_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'sentence'),
    item_id VARCHAR NOT NULL,
    sentence_id UINTEGER NOT NULL REFERENCES sentences(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (sentence_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE pronunciation_lesson_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'pronunciation_lesson'),
    item_id VARCHAR NOT NULL,
    lesson_id VARCHAR NOT NULL REFERENCES pronunciation_lessons(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (lesson_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE VIEW resolved_learning_targets AS
SELECT target_type, item_id FROM lexical_entry_targets
UNION ALL
SELECT target_type, item_id FROM lexical_sense_targets
UNION ALL
SELECT target_type, item_id FROM lexical_form_targets
UNION ALL
SELECT target_type, item_id FROM graphic_unit_targets
UNION ALL
SELECT target_type, item_id FROM graphic_index_category_targets
UNION ALL
SELECT target_type, item_id FROM graphic_decomposition_targets
UNION ALL
SELECT target_type, item_id FROM morpheme_targets
UNION ALL
SELECT target_type, item_id FROM morphological_paradigm_targets
UNION ALL
SELECT target_type, item_id FROM morphological_slot_targets
UNION ALL
SELECT target_type, item_id FROM pronunciation_targets
UNION ALL
SELECT target_type, item_id FROM phonological_unit_targets
UNION ALL
SELECT target_type, item_id FROM orthographic_rule_targets
UNION ALL
SELECT target_type, item_id FROM phonological_rule_targets
UNION ALL
SELECT target_type, item_id FROM grammar_construction_targets
UNION ALL
SELECT target_type, item_id FROM sentence_targets
UNION ALL
SELECT target_type, item_id FROM pronunciation_lesson_targets;

CREATE VIEW unresolved_learning_targets AS
SELECT t.target_type, t.item_id
FROM learning_targets t
LEFT JOIN resolved_learning_targets r
    ON t.target_type = r.target_type AND t.item_id = r.item_id
GROUP BY t.target_type, t.item_id
HAVING count(r.item_id) <> 1;

CREATE TABLE collection_types (
    code VARCHAR PRIMARY KEY NOT NULL,
    title VARCHAR NOT NULL,
    display_order UINTEGER NOT NULL UNIQUE
);

CREATE TABLE collection_type_targets (
    collection_kind VARCHAR NOT NULL REFERENCES collection_types(code),
    target_type VARCHAR NOT NULL REFERENCES learning_target_types(code),
    PRIMARY KEY (collection_kind, target_type)
);

CREATE TABLE material_sets (
    id VARCHAR PRIMARY KEY NOT NULL,
    kind VARCHAR NOT NULL REFERENCES collection_types(code),
    title VARCHAR NOT NULL,
    UNIQUE (id, kind)
);

CREATE TABLE material_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL,
    position UINTEGER NOT NULL CHECK (position > 0),
    target_type VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, target_type, item_id),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind),
    FOREIGN KEY (kind, target_type) REFERENCES collection_type_targets(collection_kind, target_type),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE TABLE proficiency_frameworks (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL,
    edition VARCHAR NOT NULL
);

CREATE TABLE proficiency_levels (
    framework_code VARCHAR NOT NULL REFERENCES proficiency_frameworks(code),
    level_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (framework_code, level_code),
    UNIQUE (framework_code, ordinal)
);

CREATE TABLE learning_target_proficiency (
    target_type VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (target_type, item_id, framework_code, level_code, source_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    FOREIGN KEY (framework_code, level_code) REFERENCES proficiency_levels(framework_code, level_code)
);


CREATE TABLE source_lexical_records (
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    record_key VARCHAR NOT NULL,
    raw_record VARCHAR NOT NULL,
    PRIMARY KEY (source_id, record_key)
);

CREATE TABLE source_lexical_entry_links (
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    PRIMARY KEY (source_id, record_key, entry_id),
    FOREIGN KEY (source_id, record_key) REFERENCES source_lexical_records(source_id, record_key)
);

CREATE TABLE source_lexical_sense_links (
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    entry_id UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    PRIMARY KEY (source_id, record_key, sense_id),
    FOREIGN KEY (source_id, record_key, entry_id) REFERENCES source_lexical_entry_links(source_id, record_key, entry_id),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE expression_patterns (
    id UINTEGER PRIMARY KEY NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE lexical_entry_expression_patterns (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    pattern_id UINTEGER NOT NULL REFERENCES expression_patterns(id),
    PRIMARY KEY (entry_id, pattern_id)
);

CREATE TABLE grammatical_construction_expression_patterns (
    construction_id UINTEGER NOT NULL REFERENCES grammatical_constructions(id),
    pattern_id UINTEGER NOT NULL REFERENCES expression_patterns(id),
    PRIMARY KEY (construction_id, pattern_id)
);

CREATE TABLE expression_slot_types (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE expression_pattern_slots (
    pattern_id UINTEGER NOT NULL REFERENCES expression_patterns(id),
    role_code VARCHAR NOT NULL,
    slot_type VARCHAR NOT NULL REFERENCES expression_slot_types(code),
    category_code VARCHAR REFERENCES grammatical_categories(code),
    feature_bundle_id UINTEGER REFERENCES grammatical_feature_bundles(id),
    PRIMARY KEY (pattern_id, role_code)
);

CREATE TABLE expression_pattern_parts (
    pattern_id UINTEGER NOT NULL REFERENCES expression_patterns(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    literal_text VARCHAR,
    role_code VARCHAR,
    PRIMARY KEY (pattern_id, ordinal),
    FOREIGN KEY (pattern_id, role_code) REFERENCES expression_pattern_slots(pattern_id, role_code),
    CHECK ((literal_text IS NOT NULL AND length(literal_text) > 0 AND role_code IS NULL) OR (literal_text IS NULL AND role_code IS NOT NULL))
);

CREATE TABLE morphological_realizers (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL,
    strategy VARCHAR NOT NULL CHECK (strategy IN ('operations', 'compiled', 'transducer'))
);

CREATE TABLE morphological_stem_roles (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE lexical_stems (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    role_code VARCHAR NOT NULL REFERENCES morphological_stem_roles(code),
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    PRIMARY KEY (entry_id, role_code, orthography_code, ordinal)
);

CREATE TABLE morphological_rules (
    id UINTEGER PRIMARY KEY NOT NULL,
    realizer_code VARCHAR NOT NULL REFERENCES morphological_realizers(code),
    rule_key VARCHAR NOT NULL,
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    stem_role VARCHAR REFERENCES morphological_stem_roles(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    UNIQUE (realizer_code, rule_key, orthography_code)
);

CREATE TABLE morphological_rule_operations (
    rule_id UINTEGER NOT NULL REFERENCES morphological_rules(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    operation VARCHAR NOT NULL CHECK (operation IN ('append', 'prepend', 'replace_suffix')),
    match_text VARCHAR,
    output_text VARCHAR NOT NULL,
    PRIMARY KEY (rule_id, ordinal),
    CHECK ((operation = 'replace_suffix' AND match_text IS NOT NULL AND length(match_text) > 0) OR (operation <> 'replace_suffix' AND match_text IS NULL))
);

CREATE TABLE morphological_slot_rules (
    paradigm_id UINTEGER NOT NULL,
    slot_id UINTEGER NOT NULL,
    rule_id UINTEGER NOT NULL REFERENCES morphological_rules(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (paradigm_id, slot_id, rule_id),
    UNIQUE (paradigm_id, slot_id, ordinal),
    FOREIGN KEY (paradigm_id, slot_id) REFERENCES morphological_paradigm_slots(paradigm_id, slot_id)
);

CREATE TABLE morphological_rule_conditions (
    rule_id UINTEGER NOT NULL REFERENCES morphological_rules(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    scope_code VARCHAR NOT NULL CHECK (scope_code IN ('entry', 'slot')),
    required_bundle_id UINTEGER NOT NULL REFERENCES grammatical_feature_bundles(id),
    PRIMARY KEY (rule_id, ordinal)
);

CREATE TABLE lexical_form_compositions (
    id UINTEGER PRIMARY KEY NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (id, entry_id, form_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE lexical_form_parts (
    composition_id UINTEGER NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    part_entry_id UINTEGER NOT NULL,
    part_form_id UINTEGER NOT NULL,
    PRIMARY KEY (composition_id, ordinal),
    FOREIGN KEY (composition_id, entry_id, form_id) REFERENCES lexical_form_compositions(id, entry_id, form_id),
    FOREIGN KEY (part_entry_id, part_form_id) REFERENCES lexical_forms(entry_id, form_id),
    CHECK (entry_id <> part_entry_id OR form_id <> part_form_id)
);

CREATE TABLE pragmatic_dimensions (
    code VARCHAR PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL
);

CREATE TABLE pragmatic_values (
    dimension_code VARCHAR NOT NULL REFERENCES pragmatic_dimensions(code),
    value_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    PRIMARY KEY (dimension_code, value_code)
);

CREATE TABLE pragmatic_participant_roles (
    code VARCHAR PRIMARY KEY NOT NULL
);

CREATE TABLE pragmatic_contexts (
    id UINTEGER PRIMARY KEY NOT NULL,
    label VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE pragmatic_context_conditions (
    context_id UINTEGER NOT NULL REFERENCES pragmatic_contexts(id),
    from_role VARCHAR NOT NULL REFERENCES pragmatic_participant_roles(code),
    to_role VARCHAR NOT NULL REFERENCES pragmatic_participant_roles(code),
    dimension_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (context_id, from_role, to_role, dimension_code, value_code),
    FOREIGN KEY (dimension_code, value_code) REFERENCES pragmatic_values(dimension_code, value_code)
);

CREATE TABLE lexical_sense_contexts (
    sense_id UINTEGER NOT NULL REFERENCES lexical_senses(id),
    context_id UINTEGER NOT NULL REFERENCES pragmatic_contexts(id),
    applicability VARCHAR NOT NULL CHECK (applicability IN ('preferred', 'required', 'disallowed')),
    PRIMARY KEY (sense_id, context_id)
);

CREATE TABLE lexical_form_contexts (
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    context_id UINTEGER NOT NULL REFERENCES pragmatic_contexts(id),
    applicability VARCHAR NOT NULL CHECK (applicability IN ('preferred', 'required', 'disallowed')),
    PRIMARY KEY (entry_id, form_id, context_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE TABLE grammatical_construction_contexts (
    construction_id UINTEGER NOT NULL REFERENCES grammatical_constructions(id),
    context_id UINTEGER NOT NULL REFERENCES pragmatic_contexts(id),
    applicability VARCHAR NOT NULL CHECK (applicability IN ('preferred', 'required', 'disallowed')),
    PRIMARY KEY (construction_id, context_id)
);


CREATE TABLE source_lexical_form_links (
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    entry_id UINTEGER NOT NULL,
    form_id UINTEGER NOT NULL,
    PRIMARY KEY (source_id, record_key, entry_id, form_id),
    FOREIGN KEY (source_id, record_key, entry_id) REFERENCES source_lexical_entry_links(source_id, record_key, entry_id),
    FOREIGN KEY (entry_id, form_id) REFERENCES lexical_forms(entry_id, form_id)
);

CREATE VIEW unresolved_lexical_classifications AS
SELECT e.id FROM lexical_entries e
WHERE NOT EXISTS (SELECT 1 FROM lexical_entry_type_assignments a WHERE a.entry_id = e.id);

CREATE VIEW incomplete_lexical_slot_overrides AS
SELECT o.entry_id, o.paradigm_id, o.slot_id
FROM lexical_slot_overrides o
WHERE o.state IN ('replace', 'supplement') AND NOT EXISTS (
    SELECT 1 FROM lexical_inflections i
    WHERE i.entry_id = o.entry_id AND i.paradigm_id = o.paradigm_id AND i.slot_id = o.slot_id
);


CREATE TABLE lexical_sense_relation_contexts (
    sense_id UINTEGER NOT NULL,
    related_sense_id UINTEGER NOT NULL,
    relation_code VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL,
    context_id UINTEGER NOT NULL REFERENCES pragmatic_contexts(id),
    PRIMARY KEY (sense_id, related_sense_id, relation_code, source_id, context_id),
    FOREIGN KEY (sense_id, related_sense_id, relation_code, source_id)
        REFERENCES lexical_sense_relations(sense_id, related_sense_id, relation_code, source_id)
);

CREATE VIEW incomplete_morphological_rules AS
SELECT r.id FROM morphological_rules r
JOIN morphological_realizers z ON z.code = r.realizer_code
WHERE (z.strategy = 'operations' AND (r.stem_role IS NULL OR NOT EXISTS (
    SELECT 1 FROM morphological_rule_operations o WHERE o.rule_id = r.id
))) OR (z.strategy <> 'operations' AND EXISTS (
    SELECT 1 FROM morphological_rule_operations o WHERE o.rule_id = r.id
));

CREATE TABLE linguistic_classification_methodologies (
    code VARCHAR PRIMARY KEY NOT NULL,
    contract_sha256 VARCHAR NOT NULL CHECK (length(contract_sha256) = 64),
    description VARCHAR NOT NULL
);

CREATE TABLE source_classification_inputs (
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    methodology_code VARCHAR NOT NULL REFERENCES linguistic_classification_methodologies(code),
    input_sha256 VARCHAR NOT NULL CHECK (length(input_sha256) = 64),
    record_sha256 VARCHAR NOT NULL CHECK (length(record_sha256) = 64),
    evidence_sha256 VARCHAR NOT NULL CHECK (length(evidence_sha256) = 64),
    PRIMARY KEY (source_id, record_key, methodology_code, input_sha256),
    FOREIGN KEY (source_id, record_key) REFERENCES source_lexical_records(source_id, record_key)
);

CREATE TABLE source_classification_assessments (
    id UINTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    methodology_code VARCHAR NOT NULL,
    input_sha256 VARCHAR NOT NULL,
    origin VARCHAR NOT NULL CHECK (origin IN ('ai', 'structured_source', 'editorial', 'reuse')),
    status VARCHAR NOT NULL CHECK (status IN ('proposed', 'accepted', 'rejected', 'failed')),
    model_identity VARCHAR,
    reused_assessment_id UINTEGER,
    rationale VARCHAR NOT NULL CHECK (length(trim(rationale)) > 0),
    UNIQUE (id, methodology_code, input_sha256),
    UNIQUE (id, source_id, record_key, methodology_code, input_sha256),
    FOREIGN KEY (source_id, record_key, methodology_code, input_sha256) REFERENCES source_classification_inputs(source_id, record_key, methodology_code, input_sha256),
    FOREIGN KEY (reused_assessment_id, methodology_code, input_sha256) REFERENCES source_classification_assessments(id, methodology_code, input_sha256),
    CHECK ((origin = 'ai' AND model_identity IS NOT NULL AND length(trim(model_identity)) > 0) OR (origin <> 'ai' AND model_identity IS NULL)),
    CHECK ((origin = 'reuse' AND reused_assessment_id IS NOT NULL AND reused_assessment_id <> id) OR (origin <> 'reuse' AND reused_assessment_id IS NULL))
);

CREATE TABLE source_classification_current (
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    methodology_code VARCHAR NOT NULL,
    input_sha256 VARCHAR NOT NULL,
    assessment_id UINTEGER,
    PRIMARY KEY (source_id, record_key),
    FOREIGN KEY (source_id, record_key, methodology_code, input_sha256) REFERENCES source_classification_inputs(source_id, record_key, methodology_code, input_sha256),
    FOREIGN KEY (assessment_id, source_id, record_key, methodology_code, input_sha256) REFERENCES source_classification_assessments(id, source_id, record_key, methodology_code, input_sha256)
);

CREATE TABLE source_classification_evidence (
    assessment_id UINTEGER NOT NULL REFERENCES source_classification_assessments(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    source_id VARCHAR NOT NULL,
    record_key VARCHAR NOT NULL,
    evidence_role VARCHAR NOT NULL CHECK (evidence_role IN ('primary', 'supporting', 'contradicting')),
    evidence_sha256 VARCHAR NOT NULL CHECK (length(evidence_sha256) = 64),
    rationale VARCHAR NOT NULL CHECK (length(trim(rationale)) > 0),
    PRIMARY KEY (assessment_id, ordinal),
    FOREIGN KEY (source_id, record_key) REFERENCES source_lexical_records(source_id, record_key)
);

CREATE TABLE source_classification_units (
    assessment_id UINTEGER NOT NULL REFERENCES source_classification_assessments(id),
    unit_id UINTEGER NOT NULL CHECK (unit_id > 0),
    disposition VARCHAR NOT NULL CHECK (disposition IN ('lexical_entry', 'form_variant', 'pronunciation_variant', 'inflection', 'morpheme', 'construction', 'cross_reference', 'excluded', 'unresolved')),
    rationale VARCHAR NOT NULL CHECK (length(trim(rationale)) > 0),
    PRIMARY KEY (assessment_id, unit_id)
);

CREATE TABLE source_classification_assignments (
    assessment_id UINTEGER NOT NULL,
    unit_id UINTEGER NOT NULL,
    type_code VARCHAR NOT NULL REFERENCES lexical_entry_types(code),
    PRIMARY KEY (assessment_id, unit_id, type_code),
    FOREIGN KEY (assessment_id, unit_id) REFERENCES source_classification_units(assessment_id, unit_id)
);

CREATE TABLE source_classification_senses (
    assessment_id UINTEGER NOT NULL,
    unit_id UINTEGER NOT NULL,
    sense_ordinal UINTEGER NOT NULL CHECK (sense_ordinal > 0),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    meaning VARCHAR NOT NULL CHECK (length(trim(meaning)) > 0),
    PRIMARY KEY (assessment_id, unit_id, sense_ordinal),
    FOREIGN KEY (assessment_id, unit_id) REFERENCES source_classification_units(assessment_id, unit_id)
);

CREATE TABLE source_classification_sense_categories (
    assessment_id UINTEGER NOT NULL,
    unit_id UINTEGER NOT NULL,
    sense_ordinal UINTEGER NOT NULL,
    category_code VARCHAR NOT NULL REFERENCES grammatical_categories(code),
    PRIMARY KEY (assessment_id, unit_id, sense_ordinal, category_code),
    FOREIGN KEY (assessment_id, unit_id, sense_ordinal) REFERENCES source_classification_senses(assessment_id, unit_id, sense_ordinal)
);

CREATE TABLE lexical_reconciliation_proposals (
    id UINTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    methodology_code VARCHAR NOT NULL REFERENCES linguistic_classification_methodologies(code),
    input_sha256 VARCHAR NOT NULL CHECK (length(input_sha256) = 64),
    action VARCHAR NOT NULL CHECK (action IN ('create', 'link', 'merge', 'split', 'relate', 'exclude', 'defer')),
    status VARCHAR NOT NULL CHECK (status IN ('proposed', 'accepted', 'rejected')),
    rationale VARCHAR NOT NULL CHECK (length(trim(rationale)) > 0)
);

CREATE TABLE lexical_reconciliation_members (
    proposal_id UINTEGER NOT NULL REFERENCES lexical_reconciliation_proposals(id),
    assessment_id UINTEGER NOT NULL,
    unit_id UINTEGER NOT NULL,
    PRIMARY KEY (proposal_id, assessment_id, unit_id),
    FOREIGN KEY (assessment_id, unit_id) REFERENCES source_classification_units(assessment_id, unit_id)
);

CREATE TABLE lexical_reconciliation_candidates (
    proposal_id UINTEGER NOT NULL REFERENCES lexical_reconciliation_proposals(id),
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    PRIMARY KEY (proposal_id, entry_id)
);

CREATE VIEW incomplete_source_classification_assessments AS
SELECT a.id FROM source_classification_assessments a
WHERE a.status = 'accepted' AND (
    NOT EXISTS (SELECT 1 FROM source_classification_evidence e WHERE e.assessment_id = a.id AND e.evidence_role = 'primary' AND e.source_id = a.source_id AND e.record_key = a.record_key)
    OR (a.origin = 'reuse' AND NOT EXISTS (SELECT 1 FROM source_classification_assessments b WHERE b.id = a.reused_assessment_id AND b.status = 'accepted' AND b.origin <> 'reuse'))
    OR NOT EXISTS (SELECT 1 FROM source_classification_units u WHERE u.assessment_id = a.id)
    OR EXISTS (SELECT 1 FROM source_classification_units u WHERE u.assessment_id = a.id AND (u.disposition = 'unresolved' OR (u.disposition = 'lexical_entry' AND NOT EXISTS (SELECT 1 FROM source_classification_assignments t WHERE t.assessment_id = u.assessment_id AND t.unit_id = u.unit_id))))
);

CREATE VIEW source_classification_coverage AS
SELECT r.source_id, r.record_key, c.methodology_code, c.input_sha256, a.origin,
    CASE WHEN a.id IS NULL THEN 'pending'
         WHEN a.status = 'accepted' AND EXISTS (SELECT 1 FROM incomplete_source_classification_assessments i WHERE i.id = a.id OR i.id = a.reused_assessment_id) THEN 'incomplete'
         ELSE a.status END AS disposition
FROM source_lexical_records r
LEFT JOIN source_classification_current c ON c.source_id = r.source_id AND c.record_key = r.record_key
LEFT JOIN source_classification_assessments a ON a.id = c.assessment_id;
