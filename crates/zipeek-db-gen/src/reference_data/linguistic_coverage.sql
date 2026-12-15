INSERT INTO graphic_unit_scripts SELECT id, 'Hani' FROM graphic_units WHERE true ON CONFLICT DO NOTHING;
INSERT INTO graphic_unit_classifications SELECT unit_id, 'character' FROM lexical_graphic_units WHERE true ON CONFLICT DO NOTHING;
INSERT INTO graphic_unit_classifications SELECT DISTINCT component_unit_id, 'component' FROM graphic_decomposition_members WHERE true ON CONFLICT DO NOTHING;
UPDATE dictionary_capabilities SET coverage = CASE WHEN EXISTS (SELECT 1 FROM lexical_entries) THEN 'partial' ELSE 'absent' END WHERE capability_code = 'lexical_content';
UPDATE dictionary_capabilities SET coverage = CASE WHEN EXISTS (SELECT 1 FROM graphic_index_assignments) THEN 'partial' ELSE 'absent' END WHERE capability_code = 'graphic_indexing';
UPDATE dictionary_capabilities SET coverage = CASE WHEN EXISTS (SELECT 1 FROM graphic_decompositions) THEN 'partial' ELSE 'absent' END WHERE capability_code = 'graphic_decomposition';
UPDATE dictionary_capabilities SET coverage = CASE WHEN EXISTS (SELECT 1 FROM graphic_handwriting_references) THEN 'partial' ELSE 'absent' END WHERE capability_code = 'stroke_order';
UPDATE dictionary_capabilities SET coverage = CASE WHEN EXISTS (SELECT 1 FROM pinyin_items) THEN 'partial' ELSE 'absent' END WHERE capability_code = 'pronunciation_lessons';
