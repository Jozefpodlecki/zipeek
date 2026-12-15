INSERT INTO linguistic_classification_methodologies VALUES ('fixture-classification', 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', 'Synthetic classification contract');
INSERT INTO source_lexical_records VALUES ('fixture', 'synthetic-eat', 'Synthetic entry for 吃'), ('fixture', 'synthetic-eat-copy', 'Synthetic entry for 吃');
INSERT INTO source_classification_inputs VALUES
('fixture','synthetic-eat','fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb','cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc','dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd'),
('fixture','synthetic-eat-copy','fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb','cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc','dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd'),
('fixture','synthetic-idiom','fixture-classification','eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee','ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff','dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd');
INSERT INTO source_classification_assessments VALUES
(1,'fixture','synthetic-eat','fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb','ai','accepted','fixture-model',NULL,'Independent verb with distinct senses'),
(2,'fixture','synthetic-eat-copy','fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb','reuse','accepted',NULL,1,'Identical classification input'),
(3,'fixture','synthetic-idiom','fixture-classification','eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee','editorial','proposed',NULL,NULL,'Synthetic proposal');
INSERT INTO source_classification_current VALUES
('fixture','synthetic-eat','fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',1),
('fixture','synthetic-eat-copy','fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',2),
('fixture','synthetic-idiom','fixture-classification','eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee',3);
INSERT INTO source_classification_evidence VALUES
(1,1,'fixture','synthetic-eat','primary','cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc','Synthetic primary evidence'),
(2,1,'fixture','synthetic-eat-copy','primary','cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc','Synthetic duplicate evidence'),
(3,1,'fixture','synthetic-idiom','primary','ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff','Synthetic idiom evidence');
INSERT INTO source_classification_units VALUES (1,1,'lexical_entry','Independent lexical unit'),(2,1,'lexical_entry','Reused lexical unit'),(3,1,'lexical_entry','Conventional expression');
INSERT INTO source_classification_assignments VALUES (1,1,'lexeme'),(2,1,'lexeme'),(3,1,'idiom'),(3,1,'expression');
INSERT INTO source_classification_senses VALUES (1,1,1,'en','Eat'),(1,1,2,'en','Absorb'),(2,1,1,'en','Eat'),(2,1,2,'en','Absorb');
INSERT INTO source_classification_sense_categories VALUES (1,1,1,'verb'),(1,1,2,'verb'),(2,1,1,'verb'),(2,1,2,'verb');
INSERT INTO lexical_reconciliation_proposals VALUES (1,'fixture-classification','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb','create','proposed','Propose one entry from duplicate evidence'),(2,'fixture-classification','eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee','link','proposed','Link to existing idiom');
INSERT INTO lexical_reconciliation_members VALUES (1,1,1),(1,2,1),(2,3,1);
INSERT INTO lexical_reconciliation_candidates VALUES (2,4);
