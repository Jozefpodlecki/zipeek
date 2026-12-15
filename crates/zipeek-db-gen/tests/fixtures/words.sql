INSERT INTO lexical_entries VALUES
    (1, '学习', '學習', 'xué xí', 'xue2 xi2', 100, 'word', NULL, NULL, NULL, NULL, 'reviewed', 2, 2),
    (2, '行', '行', 'háng', 'hang2', NULL, 'word', NULL, NULL, NULL, NULL, 'reviewed', 1, 1),
    (3, '行', '行', 'xíng', 'xing2', NULL, 'word', NULL, NULL, NULL, NULL, 'reviewed', 1, 1),
    (4, '女', '女', 'nǚ', 'nü3', NULL, 'word', NULL, NULL, NULL, NULL, 'reviewed', 1, 1);
INSERT INTO proficiency_frameworks VALUES ('hsk2', 'HSK 2.0', '2.0'), ('hsk3', 'HSK 3.0', '3.0');
INSERT INTO proficiency_levels VALUES ('hsk2', '1', '1', 1), ('hsk2', '2', '2', 2), ('hsk2', '3', '3', 3), ('hsk2', '4', '4', 4), ('hsk2', '5', '5', 5), ('hsk2', '6', '6', 6), ('hsk3', '1', '1', 1), ('hsk3', '2', '2', 2), ('hsk3', '3', '3', 3), ('hsk3', '4', '4', 4), ('hsk3', '5', '5', 5), ('hsk3', '6', '6', 6), ('hsk3', '7-9', '7–9', 7);
INSERT INTO lexical_proficiency_assignments VALUES (1,'hsk2','1'),(1,'hsk3','2'),(2,'hsk3','7-9'),(3,'hsk2','3'),(4,'hsk2','2'),(4,'hsk3','1');
