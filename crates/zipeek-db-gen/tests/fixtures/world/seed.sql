INSERT INTO lexical_entries (id, simplified, traditional, pinyin, pinyin_numeric, kind, review_status, hanzi_count, character_count) VALUES (1, 'a', 'a', 'a', 'a1', 'word', 'pending', 0, 1);
INSERT INTO grammar_patterns (id, label, explanation, provenance) VALUES (0, 'Statement', 'A statement', 'Fixture');
INSERT INTO characters (character, unicode_scalar) VALUES ('a', 97);
INSERT INTO data_sources (source_id, source_name, source_version, source_sha256, license_id, provenance_uri) VALUES ('fixture', 'Fixture', '1', repeat('a', 64), 'test', 'local');
INSERT INTO radicals (radical_number, radical_glyph, source_id) VALUES (1, 'a', 'fixture');
INSERT INTO lexical_source_snapshots (id, kind, filename, sha256, attribution, license, record_count, license_status) VALUES (1, 'cc_cedict', 'fixture.u8', repeat('a', 64), 'Fixture', 'test', 1, 'approved');
INSERT INTO lexical_raw_records (snapshot_id, record_id, raw_content, content_sha256) VALUES (1, 1, 'a a [a1] /fixture/', repeat('a', 64));
INSERT INTO lexical_source_resolutions (snapshot_id, record_id, status, entry_id) VALUES (1, 1, 'imported', 1);
