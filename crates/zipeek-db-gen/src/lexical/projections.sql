INSERT INTO characters SELECT DISTINCT c,unicode(c) FROM lexical_entries,UNNEST(string_split(simplified,'')) t(c) WHERE regexp_full_match(c,'[〇㐀-䶿一-鿿豈-﫿𠀀-𪛟𪜀-𫜿𫝀-𫠟𫠠-𬺯𬺰-𮯯𮯰-𮹟丽-𯨟𰀀-𱍏𱍐-𲎯𲎰-𳑿]');
INSERT INTO word_characters SELECT id,i,substring(simplified,i,1) FROM lexical_entries,UNNEST(range(1,length(simplified)+1)) t(i) WHERE regexp_full_match(substring(simplified,i,1),'[〇㐀-䶿一-鿿豈-﫿𠀀-𪛟𪜀-𫜿𫝀-𫠟𫠠-𬺯𬺰-𮯯𮯰-𮹟丽-𯨟𰀀-𱍏𱍐-𲎯𲎰-𳑿]');
INSERT INTO character_readings SELECT simplified,min(traditional),pinyin_numeric,min(id) FROM lexical_entries WHERE hanzi_count=1 AND character_count=1 GROUP BY simplified,pinyin_numeric;
INSERT INTO pinyin_syllable_candidates SELECT pinyin_numeric,count(DISTINCT character) FROM character_readings GROUP BY pinyin_numeric;
INSERT INTO character_gloss_candidates
SELECT w.simplified,w.id,s.sense_order,
       coalesce(nullif(string_agg(g.gloss, chr(59)||' ' ORDER BY g.gloss_order),''),s.definition,s.definition_zh)
FROM lexical_entries w JOIN lexical_senses s ON s.entry_id=w.id
LEFT JOIN lexical_glosses g ON g.sense_id=s.id
WHERE w.hanzi_count=1 AND w.character_count=1
GROUP BY w.simplified,w.id,s.sense_order,s.definition,s.definition_zh;
INSERT INTO data_sources SELECT 'lexical:'||id::VARCHAR,attribution,filename,sha256,license,coalesce(upstream_reference,filename) FROM lexical_source_snapshots;
