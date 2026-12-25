INSERT INTO parts_of_speech (
    code,
    label
) VALUES
    ('noun','Noun'),
    ('proper_noun','Proper noun'),
    ('verb','Verb'),
    ('adjective','Adjective'),
    ('adverb','Adverb'),
    ('pronoun','Pronoun'),
    ('numeral','Numeral'),
    ('classifier','Classifier'),
    ('preposition','Preposition'),
    ('conjunction','Conjunction'),
    ('particle','Particle'),
    ('auxiliary','Auxiliary'),
    ('interjection','Interjection'),
    ('onomatopoeia','Onomatopoeia'),
    ('localizer','Localizer'),
    ('time_word','Time word');

INSERT INTO dictionary_language (
    id,
    language_code,
    language_tag,
    name,
    native_name
) VALUES
    (1, 'cmn', 'cmn', 'Mandarin Chinese', '普通话');

INSERT INTO scripts (
    code,
    label,
    direction
) VALUES
    ('Hani', 'Han', 'contextual'),
    ('Latn', 'Latin', 'ltr'),
    ('Bopo', 'Bopomofo', 'ltr');

INSERT INTO writing_system_types (
    code,
    label
) VALUES
    ('morphosyllabic', 'Morphosyllabic');

INSERT INTO writing_systems (
    code,
    label
) VALUES
    ('han', 'Chinese writing');

INSERT INTO writing_system_type_assignments (
    writing_system_code,
    type_code
) VALUES
    ('han', 'morphosyllabic');

INSERT INTO writing_system_scripts (
    writing_system_code,
    script_code
) VALUES
    ('han', 'Hani'),
    ('han', 'Latn');

INSERT INTO orthographies (
    code,
    label,
    writing_system_code,
    variety_code
) VALUES
    ('simplified', 'Simplified Chinese', 'han', NULL),
    ('traditional', 'Traditional Chinese', 'han', NULL);

INSERT INTO orthography_scripts (
    orthography_code,
    writing_system_code,
    script_code
) VALUES
    ('simplified', 'han', 'Hani'),
    ('simplified', 'han', 'Latn'),
    ('traditional', 'han', 'Hani'),
    ('traditional', 'han', 'Latn');

INSERT INTO transcription_systems (
    code,
    label
) VALUES
    ('pinyin', 'Hanyu Pinyin'),
    ('pinyin-numeric', 'Hanyu Pinyin with tone numbers'),
    ('zhuyin', 'Zhuyin'),
    ('ipa', 'International Phonetic Alphabet');

INSERT INTO transcription_system_scripts (
    system_code,
    script_code
) VALUES
    ('pinyin', 'Latn'),
    ('pinyin-numeric', 'Latn'),
    ('zhuyin', 'Bopo'),
    ('ipa', 'Latn');

INSERT INTO definition_languages (
    code,
    label
) VALUES
    ('en', 'English');

INSERT INTO graphic_unit_types (
    code,
    label
) VALUES
    ('character', 'Character'),
    ('letter', 'Letter'),
    ('mark', 'Mark'),
    ('component', 'Graphic component'),
    ('symbol', 'Symbol');

INSERT INTO graphic_relation_types (
    code,
    label
) VALUES
    ('graphic_variant', 'Graphic variant'),
    ('historical_variant', 'Historical variant'),
    ('component_variant', 'Component variant');

INSERT INTO graphic_layout_operators (
    code,
    label,
    minimum_children,
    maximum_children
) VALUES
    ('left_right', 'Left–right', 2, NULL),
    ('above_below', 'Above–below', 2, NULL),
    ('enclosure', 'Enclosure', 2, NULL),
    ('overlay', 'Overlay', 2, NULL);

INSERT INTO graphic_component_roles (
    code,
    label
) VALUES
    ('semantic', 'Semantic'),
    ('phonetic', 'Phonetic'),
    ('structural', 'Structural');

INSERT INTO proficiency_frameworks (
    code,
    label,
    edition
) VALUES
    ('hsk2', 'HSK 2.0', '2.0'),
    ('hsk3', 'HSK 3.0', '3.0');

INSERT INTO proficiency_levels (
    framework_code,
    level_code,
    label,
    ordinal
) VALUES
    ('hsk2', '1', '1', 1),
    ('hsk2', '2', '2', 2),
    ('hsk2', '3', '3', 3),
    ('hsk2', '4', '4', 4),
    ('hsk2', '5', '5', 5),
    ('hsk2', '6', '6', 6),
    ('hsk3', '1', '1', 1),
    ('hsk3', '2', '2', 2),
    ('hsk3', '3', '3', 3),
    ('hsk3', '4', '4', 4),
    ('hsk3', '5', '5', 5),
    ('hsk3', '6', '6', 6),
    ('hsk3', '7-9', '7–9', 7);

INSERT INTO lexical_entry_types (
    code,
    label
) VALUES
    ('lexeme', 'Lexeme'),
    ('expression', 'Expression'),
    ('symbol', 'Symbol'),
    ('idiom', 'Idiom'),
    ('proverb', 'Proverb'),
    ('fixed_expression', 'Fixed expression'),
    ('bound_morpheme', 'Bound morpheme'),
    ('proper_name', 'Proper name'),
    ('abbreviation', 'Abbreviation'),
    ('collocation', 'Collocation'),
    ('compound', 'Compound'),
    ('multiword', 'Multiword');

INSERT INTO linguistic_property_types (
    code,
    domain_code,
    label
) VALUES
    ('noun_gender', 'morphology', 'Grammatical noun gender'),
    ('lexical_tone', 'phonology', 'Lexical tone'),
    ('productive_inflection', 'morphology', 'Productive inflection'),
    ('root_pattern', 'morphology', 'Root-and-pattern morphology');

INSERT INTO dictionary_capability_types (
    code,
    label
) VALUES
    ('lexical_content', 'Lexical content'),
    ('graphic_indexing', 'Graphic indexing'),
    ('morphological_paradigms', 'Morphological paradigms'),
    ('orthographic_rules', 'Orthographic rules'),
    ('graphic_decomposition', 'Graphic decomposition'),
    ('stroke_order', 'Stroke order'),
    ('pronunciation_lessons', 'Pronunciation lessons');

INSERT INTO exercise_categories (
    id,
    code,
    title,
    ordinal
) VALUES
    (1, 'vocabulary', 'Vocabulary', 0),
    (2, 'characters', 'Characters', 1),
    (3, 'sentences', 'Sentences & grammar', 2),
    (4, 'reading', 'Reading', 3),
    (5, 'listening', 'Listening & speaking', 4);

INSERT INTO exercise_interaction_types (
    id,
    code
) VALUES
    (1, 'matching_pairs'),
    (2, 'single_selection'),
    (3, 'multiple_selection'),
    (4, 'sequence_builder'),
    (5, 'text_input'),
    (6, 'grid_search'),
    (7, 'speech_recording'),
    (8, 'spatial_assembly'),
    (9, 'stroke_tracing'),
    (10, 'gap_selection'),
    (11, 'span_selection');

INSERT INTO exercise_material_capabilities (
    id,
    code
) VALUES
    (1, 'vocabulary'),
    (2, 'authored'),
    (3, 'sentence_builder'),
    (4, 'narrative'),
    (5, 'translation'),
    (6, 'transformation');

INSERT INTO exercise_verdict_authorities (
    id,
    code
) VALUES
    (1, 'deterministic'),
    (2, 'translation_evaluator'),
    (3, 'practice_only');

INSERT INTO exercise_external_services (
    id,
    code
) VALUES
    (1, 'ai_text'),
    (2, 'image_generation');

INSERT INTO exercise_preparation_kinds (
    id,
    code
) VALUES
    (1, 'vocabulary'),
    (2, 'authored'),
    (3, 'saved_builder'),
    (4, 'saved_translation'),
    (5, 'saved_transformation');

INSERT INTO exercise_session_hosts (
    id,
    code
) VALUES
    (1, 'fixed'),
    (2, 'endless');

INSERT INTO exercise_implementations (
    id,
    code,
    contract_version
) VALUES
    (1, 'matching', 1),
    (2, 'multiple-choice', 1),
    (3, 'sentence-translation', 2),
    (4, 'phrase-builder', 1),
    (5, 'listening-choice', 1),
    (6, 'speaking', 3),
    (7, 'image-vocabulary', 1),
    (8, 'character-hunt', 1),
    (9, 'type', 1),
    (10, 'character-builder', 1),
    (11, 'word-mosaics', 1),
    (12, 'fill-blank', 1),
    (13, 'audio-dictation', 1),
    (14, 'sentence-builder', 1),
    (15, 'sentence-transformation', 2),
    (16, 'spot-mistake', 1),
    (17, 'build-hanzi', 1),
    (18, 'write-hanzi', 1),
    (19, 'story-builder', 1),
    (20, 'reading-comprehension', 1),
    (21, 'conversation-practice', 1),
    (22, 'dialogue-response', 1);

INSERT INTO exercise_definitions (
    exercise_code,
    implementation_id,
    category_id,
    material_capability_id,
    verdict_authority_id,
    title,
    presentation_description,
    icon_code,
    configuration_tab,
    quick,
    configuration_order,
    playlist_order,
    description,
    visible_input_contract,
    learner_output_contract,
    enabled
) VALUES
    ('matching', 1, 1, 1, 1, 'Matching', 'Pair Chinese words with meanings or readings.', 'shuffle', 'matching', true, 0, 0, 'Match each visible Chinese vocabulary tile to its corresponding meaning. Each tile may be used once.', 'Visible left and right tiles have independent side-local IDs (L0, R0, etc.) and display text. Hidden matches and shared word IDs are never provided.', 'JSON object with pairs: an array of {left_id, right_id} objects. IDs must refer to visible side-local tiles, without duplicates.', true),
    ('multiple-choice', 2, 1, 1, 1, 'Multiple choice', 'Choose the correct word or reading.', 'graduation_cap', 'multiple-choice', true, 1, 1, 'Choose the single correct vocabulary option for the displayed prompt.', 'A prompt and candidate options, each with a stable visible ID; no correct option is marked.', 'JSON object with selected_id: the ID of one visible option.', true),
    ('sentence-translation', 3, 3, 5, 2, 'Sentence translation', 'Translate generated sentences with a word bank.', 'languages', 'translation', false, 2, 7, 'Translate the displayed sentence between Mandarin and English by ordering target-language word-bank tiles. The direction is set by the exercise instance.', 'An explicit source and target language, a source sentence, and shuffled target-language tiles with distinct IDs, including repeated words. The hidden solution is not shown.', 'JSON object with selected_ids: an ordered array of visible target-language tile IDs. Use each required tile exactly once.', true),
    ('phrase-builder', 4, 1, 1, 1, 'Phrase Builder', 'Build natural Mandarin word combinations from shuffled tiles.', 'puzzle', 'phrase-builder', false, 21, 8, 'Construct the Mandarin phrase matching the English lexical cue. Leave distractors unused.', 'An English phrase cue, optional target and reading hints, and shuffled Hanzi or word tiles with distinct occurrence IDs.', 'JSON object with selected_ids: an ordered array of distinct visible tile IDs. Leave irrelevant tiles unused.', true),
    ('listening-choice', 5, 5, 1, 1, 'Listening choice', 'Hear Mandarin audio and choose the correct Hanzi.', 'volume2', 'listening', true, 7, 6, 'Choose the vocabulary response corresponding to the heard audio.', 'Audio content and labeled candidate IDs; text transcript and hidden answer must not be disclosed to the learner.', 'JSON object with selected_id: the ID of one visible candidate.', true),
    ('speaking', 6, 5, 1, 3, 'Pronunciation', 'Practise speaking vocabulary aloud with reference audio.', 'mic', 'speaking', true, 6, 13, 'Read selected vocabulary aloud, replay recordings and check recognized text without a pronunciation score.', 'Selected written vocabulary, optional reading and meaning, reference audio and microphone recorder.', 'Recorded speech, optional transcript verification and unscored completion; not verified acoustic assessment.', true),
    ('image-vocabulary', 7, 1, 1, 1, 'Picture vocabulary', 'Recognize words in an approved generated image.', 'image', 'image', false, 8, 14, 'Identify vocabulary from a reviewed generated picture.', 'An approved image and visible Chinese candidate IDs; hidden correct IDs are not supplied.', 'JSON object with selected_ids: chosen visible candidate IDs.', true),
    ('character-hunt', 8, 1, 1, 1, 'Character Hunt', 'Find real Chinese words by joining 2–3 Hanzi in a grid.', 'grid', 'hunt', true, 9, 5, 'Find dictionary words by selecting two or three Hanzi from a grid. Matched tiles are removed from play.', 'A shuffled grid of 2–3-character word fragments, completed cells and a difficulty-dependent board size. Hidden target groupings are not shown.', 'An ordered sequence of two or three visible tile indices forming a dictionary-backed word.', true),
    ('type', 9, 2, 1, 1, 'Type exercise', 'Type pinyin, Hanzi, or a dictionary meaning using configurable prompts.', 'keyboard', 'type', true, 10, 2, 'Type a configured Pinyin, Hanzi, or dictionary meaning answer for a vocabulary cue.', 'A configured Hanzi, Pinyin, or English-meaning cue; the requested answer remains hidden until checking unless hints are enabled.', 'A typed answer in the configured representation, assessed against the selected dictionary word.', true),
    ('character-builder', 10, 2, 1, 1, 'Character builder', 'Arrange Hanzi tiles to form a word.', 'layers', 'character-builder', true, 11, 3, 'Build the Chinese word corresponding to the displayed English meaning from character tiles.', 'An English meaning, empty character slots and a shuffled bank containing all target characters and distractors.', 'An ordered selection of character tile indices.', true),
    ('word-mosaics', 11, 1, 1, 1, 'Word mosaics', 'Match Chinese words with their meanings.', 'layout_grid', 'word-mosaics', true, 12, 4, 'Match Chinese vocabulary tiles to their English meanings until the mosaic is cleared.', 'Shuffled Chinese and English tiles for several dictionary words, without visible correspondence.', 'Selected pairs of tile indices.', true),
    ('fill-blank', 12, 3, 2, 1, 'Fill in the Blank', 'Complete an authored sentence with the missing Chinese word or grammar particle.', 'file_text', 'fill-blank', false, 13, 15, 'Complete an authored Chinese sentence by supplying the missing Hanzi.', 'A sentence with one missing span and an English context cue; the accepted answer is hidden.', 'A Chinese character or word typed into the missing span.', true),
    ('audio-dictation', 13, 5, 2, 1, 'Audio Dictation', 'Listen to Mandarin and type what you hear in Chinese characters.', 'headphones', 'audio-dictation', false, 14, 16, 'Listen to Mandarin speech and transcribe the hidden Chinese sentence.', 'Mandarin audio playback controls without a visible transcript.', 'Hanzi transcript typed after listening; no microphone required.', true),
    ('sentence-builder', 14, 3, 3, 1, 'Sentence Builder', 'Arrange Chinese phrase tiles from generated, built-in or saved sentences.', 'layers', 'sentence-builder', false, 15, 17, 'Reorder Chinese word or phrase tiles into a natural sentence using generated, built-in or saved material.', 'An English meaning and a shuffled bank of Chinese phrases with distinct tile IDs; approved solutions remain hidden.', 'An ordered list of unique visible tile IDs using every tile exactly once.', true),
    ('sentence-transformation', 15, 3, 6, 1, 'Sentence Transformation', 'Rewrite an AI-generated sentence using a target Chinese grammar pattern and word-bank tiles.', 'pencil', 'sentence-transformation', false, 16, 18, 'Rewrite an AI-generated Mandarin sentence using a specified grammar construction and a word bank with possible distractors.', 'The original sentence, target grammar construction, task instruction, and shuffled Chinese tile IDs. Approved alternatives are hidden until checking.', 'An ordered subset of unique visible tile IDs; validated model-provided variants are accepted.', true),
    ('spot-mistake', 16, 3, 2, 3, 'Spot the Mistake', 'Identify a grammar mistake in an authored sentence and type a valid replacement.', 'search', 'spot-mistake', false, 17, 19, 'Find an incorrect phrase in an authored Mandarin sentence, then type a valid replacement.', 'An English meaning and a segmented Chinese sentence. Neither the mistaken span nor the correction is revealed before checking.', 'A selected span index and a typed Hanzi replacement; detection and repair are evaluated separately.', true),
    ('build-hanzi', 17, 2, 1, 1, 'Build Hanzi', 'Assemble missing Hanzi from their spatial components.', 'puzzle', 'build-hanzi', true, 19, 21, 'Assemble the missing Hanzi in a vocabulary word from spatial component tiles.', 'Meaning, pinyin, masked word, spatial slots and shuffled component tiles.', 'An ordered selection of distinct visible component tile indices.', true),
    ('write-hanzi', 18, 2, 1, 3, 'Write Hanzi', 'Trace vocabulary characters in canonical stroke order.', 'pencil', 'write-hanzi', true, 18, 20, 'Trace one eligible character of a vocabulary word in canonical stroke order, with immediate geometric feedback.', 'A vocabulary word, its reading, meaning, and canonical stroke reference for the selected character.', 'Ordered pointer traces matched locally against the canonical character strokes; unverified geometry is never accepted as a completed exercise.', true),
    ('story-builder', 19, 4, 4, 1, 'Story Builder', 'Complete gaps in a 5 to 10 sentence AI-generated story.', 'book_open', 'story-builder', false, 3, 9, 'Complete a 5 to 10 sentence AI-authored Mandarin story by selecting missing words from a word bank.', 'A coherent ordered passage with numbered gaps and a shuffled bank of Chinese words; hidden solutions are excluded.', 'One word-bank choice per gap; each choice may be used at most once.', true),
    ('reading-comprehension', 20, 4, 4, 1, 'Reading Comprehension', 'Read 5 to 10 sentences and answer a contextual question.', 'file_text', 'reading-comprehension', false, 4, 10, 'Read an AI-authored passage of 5 to 10 Mandarin sentences and answer a contextual question.', 'Ordered story sentences, one question about topic, action or circumstances, and three unmarked options.', 'The index of one of three visible answers.', true),
    ('conversation-practice', 21, 5, 4, 1, 'Conversation Practice', 'Choose replies in a 5 to 10 turn AI-generated dialogue.', 'message_circle', 'conversation-practice', false, 5, 11, 'Choose replies in an AI-authored dialogue spanning 5 to 10 turns.', 'A dialogue scenario, the current utterance, and three candidate replies.', 'One reply index per conversational turn.', true),
    ('dialogue-response', 22, 5, 4, 1, 'Complete the Chat', 'Choose the appropriate reply to an AI-generated conversational utterance.', 'message_circle', 'dialogue-response', false, 22, 12, 'Complete one independent conversational exchange.', 'One Mandarin utterance and two or three candidate replies.', 'One reply index followed by contextual feedback.', true);

INSERT INTO exercise_hosts (
    exercise_code,
    host_id
) VALUES
    ('matching', 1),
    ('matching', 2),
    ('multiple-choice', 1),
    ('multiple-choice', 2),
    ('sentence-translation', 1),
    ('phrase-builder', 1),
    ('listening-choice', 1),
    ('speaking', 1),
    ('speaking', 2),
    ('image-vocabulary', 1),
    ('character-hunt', 1),
    ('character-hunt', 2),
    ('type', 1),
    ('type', 2),
    ('character-builder', 1),
    ('character-builder', 2),
    ('word-mosaics', 1),
    ('word-mosaics', 2),
    ('fill-blank', 1),
    ('audio-dictation', 1),
    ('sentence-builder', 1),
    ('sentence-transformation', 1),
    ('spot-mistake', 1),
    ('build-hanzi', 1),
    ('write-hanzi', 1),
    ('write-hanzi', 2),
    ('story-builder', 1),
    ('reading-comprehension', 1),
    ('conversation-practice', 1),
    ('dialogue-response', 1);

INSERT INTO exercise_preparations (
    exercise_code,
    preparation_id,
    is_default
) VALUES
    ('matching', 1, true),
    ('multiple-choice', 1, true),
    ('sentence-translation', 1, true),
    ('sentence-translation', 4, false),
    ('phrase-builder', 1, true),
    ('listening-choice', 1, true),
    ('speaking', 1, true),
    ('image-vocabulary', 1, true),
    ('character-hunt', 1, true),
    ('type', 1, true),
    ('character-builder', 1, true),
    ('word-mosaics', 1, true),
    ('fill-blank', 2, true),
    ('audio-dictation', 2, true),
    ('sentence-builder', 2, true),
    ('sentence-builder', 3, false),
    ('sentence-builder', 1, false),
    ('sentence-transformation', 1, true),
    ('sentence-transformation', 5, false),
    ('spot-mistake', 2, true),
    ('build-hanzi', 1, true),
    ('write-hanzi', 1, true),
    ('story-builder', 1, true),
    ('reading-comprehension', 1, true),
    ('conversation-practice', 1, true),
    ('dialogue-response', 1, true);

INSERT INTO exercise_preparation_services (
    exercise_code,
    preparation_id,
    service_id
) VALUES
    ('sentence-builder', 1, 1),
    ('sentence-translation', 1, 1),
    ('phrase-builder', 1, 1),
    ('image-vocabulary', 1, 1),
    ('image-vocabulary', 1, 2),
    ('sentence-transformation', 1, 1),
    ('sentence-transformation', 5, 1),
    ('story-builder', 1, 1),
    ('reading-comprehension', 1, 1),
    ('conversation-practice', 1, 1),
    ('dialogue-response', 1, 1);

INSERT INTO exercise_stimulus_types (
    id,
    code
) VALUES
    (1, 'audio'),
    (2, 'character_grid'),
    (3, 'choice_bank'),
    (4, 'image'),
    (5, 'spatial_layout'),
    (6, 'stroke_reference'),
    (7, 'text'),
    (8, 'lexical_cue');

INSERT INTO exercise_presentation_types (
    id,
    code
) VALUES
    (1, 'audio_player'),
    (2, 'character_grid'),
    (3, 'choice_list'),
    (4, 'gap_passage'),
    (5, 'image_view'),
    (6, 'matching_columns'),
    (7, 'prompt'),
    (8, 'recorder'),
    (9, 'segmented_text'),
    (10, 'spatial_canvas'),
    (11, 'stroke_canvas'),
    (12, 'text_field'),
    (13, 'tile_bank');

INSERT INTO exercise_response_types (
    id,
    code
) VALUES
    (1, 'audio'),
    (2, 'id_pairs'),
    (3, 'ordered_ids'),
    (4, 'selected_id'),
    (5, 'selected_ids'),
    (6, 'span_index'),
    (7, 'stroke_sequences'),
    (8, 'text');

INSERT INTO exercise_feedback_types (
    id,
    code
) VALUES
    (1, 'correction'),
    (2, 'self_comparison'),
    (3, 'geometric_feedback');

INSERT INTO exercise_stimuli (
    exercise_code,
    role,
    type_id,
    ordinal,
    optional,
    repeated
) VALUES
    ('matching', 'left_tiles', 3, 0, false, false),
    ('matching', 'right_tiles', 3, 1, false, false),
    ('multiple-choice', 'prompt', 8, 0, false, false),
    ('multiple-choice', 'options', 3, 1, false, false),
    ('sentence-translation', 'source_sentence', 7, 0, false, false),
    ('sentence-translation', 'word_bank', 3, 1, false, false),
    ('sentence-translation', 'source_language', 7, 2, false, false),
    ('sentence-translation', 'target_language', 7, 3, false, false),
    ('phrase-builder', 'meaning', 7, 0, false, false),
    ('phrase-builder', 'word_bank', 3, 1, false, false),
    ('phrase-builder', 'reading_hint', 7, 2, true, false),
    ('phrase-builder', 'target_hint', 7, 3, true, false),
    ('listening-choice', 'audio', 1, 0, false, false),
    ('listening-choice', 'options', 3, 1, false, false),
    ('speaking', 'practice_context', 7, 0, false, false),
    ('speaking', 'reference_audio', 1, 1, false, false),
    ('image-vocabulary', 'image', 4, 0, false, false),
    ('image-vocabulary', 'options', 3, 1, false, false),
    ('character-hunt', 'board', 2, 0, false, false),
    ('type', 'cue', 7, 0, false, false),
    ('character-builder', 'meaning', 7, 0, false, false),
    ('character-builder', 'character_bank', 3, 1, false, false),
    ('word-mosaics', 'tiles', 3, 0, false, false),
    ('fill-blank', 'sentence', 7, 0, false, false),
    ('fill-blank', 'context', 7, 1, false, false),
    ('audio-dictation', 'audio', 1, 0, false, false),
    ('sentence-builder', 'meaning', 7, 0, false, false),
    ('sentence-builder', 'phrase_bank', 3, 1, false, false),
    ('sentence-transformation', 'original_sentence', 7, 0, false, false),
    ('sentence-transformation', 'construction', 7, 1, false, false),
    ('sentence-transformation', 'instruction', 7, 2, false, false),
    ('sentence-transformation', 'word_bank', 3, 3, false, false),
    ('spot-mistake', 'sentence', 7, 0, false, false),
    ('spot-mistake', 'context', 7, 1, false, false),
    ('build-hanzi', 'masked_word', 7, 0, false, false),
    ('build-hanzi', 'meaning', 7, 1, false, false),
    ('build-hanzi', 'reading', 7, 2, false, false),
    ('build-hanzi', 'components', 3, 3, false, false),
    ('build-hanzi', 'spatial_slots', 5, 4, false, false),
    ('write-hanzi', 'word', 7, 0, false, false),
    ('write-hanzi', 'reading', 7, 1, false, false),
    ('write-hanzi', 'meaning', 7, 2, false, false),
    ('write-hanzi', 'stroke_reference', 6, 3, false, true),
    ('story-builder', 'passage', 7, 0, false, false),
    ('story-builder', 'word_bank', 3, 1, false, false),
    ('reading-comprehension', 'passage', 7, 0, false, false),
    ('reading-comprehension', 'question', 7, 1, false, false),
    ('reading-comprehension', 'options', 3, 2, false, false),
    ('conversation-practice', 'scenario', 7, 0, false, false),
    ('conversation-practice', 'utterance', 7, 1, false, true),
    ('conversation-practice', 'replies', 3, 2, false, true),
    ('dialogue-response', 'utterance', 7, 0, false, false),
    ('dialogue-response', 'replies', 3, 1, false, false);

INSERT INTO exercise_responses (
    exercise_code,
    role,
    type_id,
    ordinal,
    optional,
    repeated
) VALUES
    ('matching', 'matched_pairs', 2, 0, false, false),
    ('multiple-choice', 'selected_id', 4, 0, false, false),
    ('sentence-translation', 'ordered_ids', 3, 0, false, false),
    ('phrase-builder', 'ordered_ids', 3, 0, false, false),
    ('listening-choice', 'selected_id', 4, 0, false, false),
    ('speaking', 'recording', 1, 0, false, false),
    ('image-vocabulary', 'selected_ids', 5, 0, false, false),
    ('character-hunt', 'word_tiles', 3, 0, false, true),
    ('type', 'answer', 8, 0, false, false),
    ('character-builder', 'ordered_ids', 3, 0, false, false),
    ('word-mosaics', 'matched_pairs', 2, 0, false, false),
    ('fill-blank', 'answer', 8, 0, false, false),
    ('audio-dictation', 'answer', 8, 0, false, false),
    ('sentence-builder', 'ordered_ids', 3, 0, false, false),
    ('sentence-transformation', 'ordered_ids', 3, 0, false, false),
    ('spot-mistake', 'error_span', 6, 0, false, false),
    ('spot-mistake', 'replacement_text', 8, 1, false, false),
    ('build-hanzi', 'component_tiles', 3, 0, false, false),
    ('write-hanzi', 'strokes', 7, 0, false, true),
    ('story-builder', 'gap_choices', 5, 0, false, false),
    ('reading-comprehension', 'selected_id', 4, 0, false, false),
    ('conversation-practice', 'selected_id', 4, 0, false, true),
    ('dialogue-response', 'selected_id', 4, 0, false, false);

INSERT INTO exercise_interactions (
    exercise_code,
    role,
    mechanic_id,
    response_role,
    ordinal,
    alternative_group
) VALUES
    ('matching', 'match', 1, 'matched_pairs', 0, NULL),
    ('multiple-choice', 'choose', 2, 'selected_id', 0, NULL),
    ('sentence-translation', 'arrange', 4, 'ordered_ids', 0, NULL),
    ('phrase-builder', 'arrange', 4, 'ordered_ids', 0, NULL),
    ('listening-choice', 'choose', 2, 'selected_id', 0, NULL),
    ('speaking', 'record', 7, 'recording', 0, NULL),
    ('image-vocabulary', 'choose_multiple', 3, 'selected_ids', 0, 'selection_mode'),
    ('image-vocabulary', 'choose', 2, 'selected_ids', 1, 'selection_mode'),
    ('character-hunt', 'find', 6, 'word_tiles', 0, NULL),
    ('type', 'type', 5, 'answer', 0, NULL),
    ('character-builder', 'arrange', 4, 'ordered_ids', 0, NULL),
    ('word-mosaics', 'match', 1, 'matched_pairs', 0, NULL),
    ('fill-blank', 'type', 5, 'answer', 0, NULL),
    ('audio-dictation', 'type', 5, 'answer', 0, NULL),
    ('sentence-builder', 'arrange', 4, 'ordered_ids', 0, NULL),
    ('sentence-transformation', 'arrange', 4, 'ordered_ids', 0, NULL),
    ('spot-mistake', 'identify', 11, 'error_span', 0, NULL),
    ('spot-mistake', 'type', 5, 'replacement_text', 1, NULL),
    ('build-hanzi', 'assemble', 8, 'component_tiles', 0, NULL),
    ('write-hanzi', 'trace', 9, 'strokes', 0, NULL),
    ('story-builder', 'fill', 10, 'gap_choices', 0, NULL),
    ('reading-comprehension', 'choose', 2, 'selected_id', 0, NULL),
    ('conversation-practice', 'choose', 2, 'selected_id', 0, NULL),
    ('dialogue-response', 'choose', 2, 'selected_id', 0, NULL);

INSERT INTO exercise_presentations (
    exercise_code,
    role,
    type_id,
    ordinal,
    optional,
    repeated
) VALUES
    ('matching', 'prompt', 7, 0, false, false),
    ('matching', 'matching_columns', 6, 1, false, false),
    ('multiple-choice', 'prompt', 7, 0, false, false),
    ('multiple-choice', 'choice_list', 3, 1, false, false),
    ('sentence-translation', 'prompt', 7, 0, false, false),
    ('sentence-translation', 'tile_bank', 13, 1, false, false),
    ('phrase-builder', 'prompt', 7, 0, false, false),
    ('phrase-builder', 'tile_bank', 13, 1, false, false),
    ('listening-choice', 'prompt', 7, 0, false, false),
    ('listening-choice', 'audio_player', 1, 1, false, false),
    ('listening-choice', 'choice_list', 3, 2, false, false),
    ('speaking', 'prompt', 7, 0, false, false),
    ('speaking', 'recorder', 8, 1, false, false),
    ('speaking', 'audio_player', 1, 2, false, false),
    ('image-vocabulary', 'prompt', 7, 0, false, false),
    ('image-vocabulary', 'image_view', 5, 1, false, false),
    ('image-vocabulary', 'choice_list', 3, 2, false, false),
    ('character-hunt', 'prompt', 7, 0, false, false),
    ('character-hunt', 'character_grid', 2, 1, false, false),
    ('type', 'prompt', 7, 0, false, false),
    ('type', 'text_field', 12, 1, false, false),
    ('character-builder', 'prompt', 7, 0, false, false),
    ('character-builder', 'tile_bank', 13, 1, false, false),
    ('word-mosaics', 'prompt', 7, 0, false, false),
    ('word-mosaics', 'matching_columns', 6, 1, false, false),
    ('fill-blank', 'prompt', 7, 0, false, false),
    ('fill-blank', 'text_field', 12, 1, false, false),
    ('audio-dictation', 'prompt', 7, 0, false, false),
    ('audio-dictation', 'audio_player', 1, 1, false, false),
    ('audio-dictation', 'text_field', 12, 2, false, false),
    ('sentence-builder', 'prompt', 7, 0, false, false),
    ('sentence-builder', 'tile_bank', 13, 1, false, false),
    ('sentence-transformation', 'prompt', 7, 0, false, false),
    ('sentence-transformation', 'tile_bank', 13, 1, false, false),
    ('spot-mistake', 'prompt', 7, 0, false, false),
    ('spot-mistake', 'segmented_text', 9, 1, false, false),
    ('spot-mistake', 'text_field', 12, 2, false, false),
    ('build-hanzi', 'prompt', 7, 0, false, false),
    ('build-hanzi', 'spatial_canvas', 10, 1, false, false),
    ('write-hanzi', 'prompt', 7, 0, false, false),
    ('write-hanzi', 'stroke_canvas', 11, 1, false, false),
    ('story-builder', 'prompt', 7, 0, false, false),
    ('story-builder', 'gap_passage', 4, 1, false, false),
    ('reading-comprehension', 'prompt', 7, 0, false, false),
    ('reading-comprehension', 'choice_list', 3, 1, false, false),
    ('conversation-practice', 'prompt', 7, 0, false, false),
    ('conversation-practice', 'choice_list', 3, 1, false, false),
    ('dialogue-response', 'prompt', 7, 0, false, false),
    ('dialogue-response', 'choice_list', 3, 1, false, false),
    ('matching', 'audio_player', 1, 2, true, false),
    ('multiple-choice', 'audio_player', 1, 2, true, false),
    ('multiple-choice', 'image_view', 5, 3, true, false);

INSERT INTO exercise_feedback (
    exercise_code,
    type_id
) VALUES
    ('matching', 1),
    ('multiple-choice', 1),
    ('sentence-translation', 1),
    ('phrase-builder', 1),
    ('listening-choice', 1),
    ('speaking', 2),
    ('image-vocabulary', 1),
    ('character-hunt', 1),
    ('type', 1),
    ('character-builder', 1),
    ('word-mosaics', 1),
    ('fill-blank', 1),
    ('audio-dictation', 1),
    ('sentence-builder', 1),
    ('sentence-transformation', 1),
    ('spot-mistake', 1),
    ('build-hanzi', 1),
    ('write-hanzi', 3),
    ('story-builder', 1),
    ('reading-comprehension', 1),
    ('conversation-practice', 1),
    ('dialogue-response', 1);

INSERT INTO exercise_assessment_services (
    exercise_code,
    type_id
) VALUES
    ('sentence-translation', 1);

INSERT INTO exercise_capability_types (
    id,
    code
) VALUES
    (1, 'lexical_content'),
    (2, 'authored_questions'),
    (3, 'sentence_content'),
    (4, 'narrative_content'),
    (5, 'grammar_construction'),
    (6, 'audio_playback'),
    (7, 'image_display'),
    (8, 'microphone'),
    (9, 'character_components'),
    (10, 'stroke_geometry'),
    (11, 'local_speech_reference');

INSERT INTO exercise_capability_requirements (
    exercise_code,
    type_id
) VALUES
    ('matching', 1),
    ('multiple-choice', 1),
    ('sentence-translation', 3),
    ('phrase-builder', 1),
    ('listening-choice', 1),
    ('listening-choice', 6),
    ('speaking', 1),
    ('speaking', 8),
    ('speaking', 11),
    ('image-vocabulary', 1),
    ('image-vocabulary', 7),
    ('character-hunt', 1),
    ('type', 1),
    ('character-builder', 1),
    ('word-mosaics', 1),
    ('fill-blank', 2),
    ('audio-dictation', 2),
    ('audio-dictation', 6),
    ('sentence-builder', 3),
    ('sentence-transformation', 3),
    ('sentence-transformation', 5),
    ('spot-mistake', 2),
    ('build-hanzi', 1),
    ('build-hanzi', 9),
    ('write-hanzi', 1),
    ('write-hanzi', 10),
    ('story-builder', 4),
    ('reading-comprehension', 4),
    ('conversation-practice', 4),
    ('dialogue-response', 4);

INSERT INTO exercise_modalities (
    id,
    code
) VALUES
    (1, 'hanzi'),
    (2, 'meaning'),
    (3, 'pinyin'),
    (4, 'audio'),
    (5, 'image');

INSERT INTO exercise_variants (
    exercise_code,
    code,
    ordinal
) VALUES
    ('multiple-choice', 'hanzi-to-meaning', 0),
    ('multiple-choice', 'meaning-to-hanzi', 1),
    ('multiple-choice', 'meaning-to-pinyin', 2),
    ('matching', 'eng-pinyin', 0),
    ('matching', 'pinyin-hanzi', 1),
    ('matching', 'hanzi-eng', 2),
    ('matching', 'audio-hanzi', 3),
    ('matching', 'audio-meaning', 4),
    ('multiple-choice', 'hanzi-to-pinyin', 3),
    ('multiple-choice', 'pinyin-to-hanzi', 4),
    ('multiple-choice', 'audio-to-hanzi', 5),
    ('multiple-choice', 'audio-to-meaning', 6),
    ('multiple-choice', 'audio-to-pinyin', 7),
    ('multiple-choice', 'hanzi-to-audio', 8),
    ('multiple-choice', 'meaning-to-audio', 9),
    ('multiple-choice', 'pinyin-to-audio', 10),
    ('multiple-choice', 'pinyin-to-meaning', 11),
    ('multiple-choice', 'hanzi-to-image', 12),
    ('multiple-choice', 'meaning-to-image', 13),
    ('multiple-choice', 'pinyin-to-image', 14),
    ('multiple-choice', 'audio-to-image', 15),
    ('multiple-choice', 'image-to-hanzi', 16),
    ('multiple-choice', 'image-to-meaning', 17),
    ('multiple-choice', 'image-to-pinyin', 18),
    ('multiple-choice', 'image-to-audio', 19);

INSERT INTO exercise_variant_stimuli (
    exercise_code,
    variant_code,
    stimulus_role,
    modality_id
) VALUES
    ('multiple-choice', 'hanzi-to-meaning', 'prompt', 1),
    ('multiple-choice', 'hanzi-to-meaning', 'options', 2),
    ('multiple-choice', 'meaning-to-hanzi', 'prompt', 2),
    ('multiple-choice', 'meaning-to-hanzi', 'options', 1),
    ('multiple-choice', 'meaning-to-pinyin', 'prompt', 2),
    ('multiple-choice', 'meaning-to-pinyin', 'options', 3),
    ('matching', 'eng-pinyin', 'left_tiles', 2),
    ('matching', 'eng-pinyin', 'right_tiles', 3),
    ('matching', 'pinyin-hanzi', 'left_tiles', 3),
    ('matching', 'pinyin-hanzi', 'right_tiles', 1),
    ('matching', 'hanzi-eng', 'left_tiles', 1),
    ('matching', 'hanzi-eng', 'right_tiles', 2),
    ('matching', 'audio-hanzi', 'left_tiles', 4),
    ('matching', 'audio-hanzi', 'right_tiles', 1),
    ('matching', 'audio-meaning', 'left_tiles', 4),
    ('matching', 'audio-meaning', 'right_tiles', 2),
    ('multiple-choice', 'hanzi-to-pinyin', 'prompt', 1),
    ('multiple-choice', 'hanzi-to-pinyin', 'options', 3),
    ('multiple-choice', 'pinyin-to-hanzi', 'prompt', 3),
    ('multiple-choice', 'pinyin-to-hanzi', 'options', 1),
    ('multiple-choice', 'audio-to-hanzi', 'prompt', 4),
    ('multiple-choice', 'audio-to-hanzi', 'options', 1),
    ('multiple-choice', 'audio-to-meaning', 'prompt', 4),
    ('multiple-choice', 'audio-to-meaning', 'options', 2),
    ('multiple-choice', 'audio-to-pinyin', 'prompt', 4),
    ('multiple-choice', 'audio-to-pinyin', 'options', 3),
    ('multiple-choice', 'hanzi-to-audio', 'prompt', 1),
    ('multiple-choice', 'hanzi-to-audio', 'options', 4),
    ('multiple-choice', 'meaning-to-audio', 'prompt', 2),
    ('multiple-choice', 'meaning-to-audio', 'options', 4),
    ('multiple-choice', 'pinyin-to-audio', 'prompt', 3),
    ('multiple-choice', 'pinyin-to-audio', 'options', 4),
    ('multiple-choice', 'pinyin-to-meaning', 'prompt', 3),
    ('multiple-choice', 'pinyin-to-meaning', 'options', 2),
    ('multiple-choice', 'hanzi-to-image', 'prompt', 1),
    ('multiple-choice', 'hanzi-to-image', 'options', 5),
    ('multiple-choice', 'meaning-to-image', 'prompt', 2),
    ('multiple-choice', 'meaning-to-image', 'options', 5),
    ('multiple-choice', 'pinyin-to-image', 'prompt', 3),
    ('multiple-choice', 'pinyin-to-image', 'options', 5),
    ('multiple-choice', 'audio-to-image', 'prompt', 4),
    ('multiple-choice', 'audio-to-image', 'options', 5),
    ('multiple-choice', 'image-to-hanzi', 'prompt', 5),
    ('multiple-choice', 'image-to-hanzi', 'options', 1),
    ('multiple-choice', 'image-to-meaning', 'prompt', 5),
    ('multiple-choice', 'image-to-meaning', 'options', 2),
    ('multiple-choice', 'image-to-pinyin', 'prompt', 5),
    ('multiple-choice', 'image-to-pinyin', 'options', 3),
    ('multiple-choice', 'image-to-audio', 'prompt', 5),
    ('multiple-choice', 'image-to-audio', 'options', 4);

INSERT INTO product_plugins (
    id,
    code,
    name
) VALUES
    (1, 'hanzi', 'Hanzi');

INSERT INTO exercise_parameter_types (
    id,
    code
) VALUES
    (1, 'boolean'),
    (2, 'integer'),
    (3, 'choice');

INSERT INTO exercise_parameters (
    code,
    type_id,
    title,
    description
) VALUES
    ('animation', 1, 'Enable stroke-order animation', 'Show the Watch control while practising.'),
    ('answer_kind', 3, 'Required answer', NULL),
    ('answer_mode', 3, 'Answer method', NULL),
    ('answer_policy', 3, 'Allow retry after an incorrect answer', NULL),
    ('assembly_audio', 1, 'Audio hint', NULL),
    ('assembly_mode', 3, 'Assembly mode', NULL),
    ('assistance', 3, 'Help after mistakes', 'After repeated unsuccessful attempts, demonstrate and complete only the current stroke. Assisted strokes are counted separately.'),
    ('automatic_check', 1, 'Automatic check', NULL),
    ('autoplay', 1, 'Play audio automatically', 'Attempt playback when the question loads. The speaker remains available for replay.'),
    ('character_audio', 3, 'Show pronunciation button', NULL),
    ('character_policy', 3, 'Characters', NULL),
    ('chat_choices', 2, 'Reply choices', NULL),
    ('cloze_grammar', 2, 'Missing content', NULL),
    ('cloze_meaning', 1, 'Show context translation', NULL),
    ('cloze_mode', 2, 'Answer method', NULL),
    ('complexity', 2, 'Component complexity', NULL),
    ('correct_count', 2, 'Correct answers', NULL),
    ('counts.audio', 2, 'Audio answer counts', NULL),
    ('counts.image', 2, 'Image answer counts', NULL),
    ('counts.text', 2, 'Text answer counts', NULL),
    ('dialogue_turns', 2, 'Dialogue rounds', NULL),
    ('dictation_replays', 2, 'Audio plays', NULL),
    ('dictation_strict', 1, 'Require exact punctuation', NULL),
    ('difficulty', 3, 'Difficulty', NULL),
    ('direction', 3, 'Translation direction', NULL),
    ('distractors', 2, 'Distractors', NULL),
    ('enable_hint', 1, 'Enable next-tile hint', NULL),
    ('formats', 3, 'Question formats', NULL),
    ('granularity', 3, 'Tile granularity', NULL),
    ('grid_size', 2, 'Answer grid', NULL),
    ('guidance', 3, 'Guidance', NULL),
    ('highlight_boundary_words', 1, 'Highlight first and last words', NULL),
    ('layout', 3, 'Answer layout', NULL),
    ('length', 2, 'Word length', NULL),
    ('meaning_visibility', 3, 'Show meanings', NULL),
    ('mistake_meaning', 1, 'Show intended meaning', NULL),
    ('mistake_mode', 2, 'Answer method', NULL),
    ('pair_count', 2, 'Pairs per round', NULL),
    ('pairs', 2, 'Pairs per round', NULL),
    ('passage_sentences', 2, 'Passage sentences', NULL),
    ('pinyin_visibility', 3, 'Show pinyin', NULL),
    ('play_hanzi_audio', 1, 'Play hanzi audio', NULL),
    ('play_sentence_audio', 1, 'Show sentence audio in feedback', 'Listen to the correct sentence after checking, without revealing the answer beforehand.'),
    ('play_source_audio', 1, 'Enable audio playback for Chinese source sentences', NULL),
    ('play_tile_audio', 1, 'Play tile audio when added', 'Pronounce a word or phrase after it is placed in the answer.'),
    ('playable_audio', 1, 'Play pronunciation', NULL),
    ('prefill', 3, 'Pre-drawn strokes', NULL),
    ('prompt_kind', 3, 'Question cue', NULL),
    ('retry_incorrect', 1, 'Allow retry after an incorrect arrangement', NULL),
    ('reverse_matching', 1, 'Reverse column order', NULL),
    ('show_hint', 1, 'Show the expected answer as an input hint', 'Guided copying, not independent recall.'),
    ('show_meaning', 1, 'Show meaning', NULL),
    ('show_pinyin', 1, 'Show pinyin', NULL),
    ('show_slots', 1, 'Show answer slots', NULL),
    ('show_target', 1, 'Show target vocabulary', NULL),
    ('story_gaps', 2, 'Missing words', NULL),
    ('story_pinyin', 3, 'Show pinyin', NULL),
    ('writing_mode', 3, 'Writing mode', NULL);

INSERT INTO exercise_parameter_groups (
    exercise_code,
    code,
    title,
    ordinal
) VALUES
    ('matching', 'content', 'Content', 0),
    ('matching', 'settings', 'Settings', 1),
    ('multiple-choice', 'content', 'Content', 0),
    ('multiple-choice', 'answer_counts', 'Answer counts', 1),
    ('multiple-choice', 'settings', 'Settings', 2),
    ('character-builder', 'settings', 'Settings', 0),
    ('type', 'settings', 'Settings', 0),
    ('sentence-builder', 'settings', 'Settings', 0),
    ('build-hanzi', 'settings', 'Settings', 0),
    ('write-hanzi', 'settings', 'Settings', 0),
    ('listening-choice', 'settings', 'Settings', 0),
    ('image-vocabulary', 'settings', 'Settings', 0),
    ('phrase-builder', 'settings', 'Settings', 0),
    ('sentence-translation', 'settings', 'Settings', 0),
    ('sentence-transformation', 'settings', 'Settings', 0),
    ('character-hunt', 'settings', 'Settings', 0),
    ('word-mosaics', 'settings', 'Settings', 0),
    ('story-builder', 'settings', 'Settings', 0),
    ('reading-comprehension', 'settings', 'Settings', 0),
    ('conversation-practice', 'settings', 'Settings', 0),
    ('dialogue-response', 'settings', 'Settings', 0),
    ('fill-blank', 'settings', 'Settings', 0),
    ('spot-mistake', 'settings', 'Settings', 0),
    ('audio-dictation', 'settings', 'Settings', 0),
    ('speaking', 'settings', 'Settings', 0);

INSERT INTO exercise_parameter_bindings (
    exercise_code,
    parameter_code,
    group_code,
    ordinal,
    min_count,
    max_count,
    execution_path,
    is_collection,
    title_override,
    description_override
) VALUES
    ('matching', 'formats', 'content', 0, 1, 5, 'formats', TRUE, NULL, NULL),
    ('matching', 'pair_count', 'settings', 0, 1, 1, 'pair_count', FALSE, NULL, NULL),
    ('matching', 'reverse_matching', 'settings', 1, 1, 1, 'reverse_matching', FALSE, NULL, NULL),
    ('matching', 'show_pinyin', 'settings', 2, 1, 1, 'show_pinyin', FALSE, 'Pinyin under Hanzi', NULL),
    ('matching', 'play_hanzi_audio', 'settings', 3, 1, 1, 'play_hanzi_audio', FALSE, 'Play audio on Hanzi click', NULL),
    ('multiple-choice', 'formats', 'content', 0, 1, 20, 'formats', TRUE, 'Question → answer', 'Formats vary between rounds. Images require eligible concrete vocabulary and a ready image service.'),
    ('multiple-choice', 'counts.text', 'answer_counts', 0, 1, 5, 'counts.text', TRUE, NULL, NULL),
    ('multiple-choice', 'counts.image', 'answer_counts', 1, 1, 5, 'counts.image', TRUE, NULL, NULL),
    ('multiple-choice', 'counts.audio', 'answer_counts', 2, 1, 5, 'counts.audio', TRUE, NULL, NULL),
    ('multiple-choice', 'show_pinyin', 'settings', 0, 1, 1, 'show_pinyin', FALSE, NULL, NULL),
    ('multiple-choice', 'play_hanzi_audio', 'settings', 1, 1, 1, 'play_hanzi_audio', FALSE, NULL, NULL),
    ('multiple-choice', 'autoplay', 'settings', 2, 1, 1, 'autoplay_audio', FALSE, NULL, NULL),
    ('character-builder', 'answer_policy', 'settings', 0, 1, 1, 'answer_policy', FALSE, NULL, NULL),
    ('character-builder', 'character_audio', 'settings', 1, 1, 1, 'audio', FALSE, NULL, NULL),
    ('character-builder', 'automatic_check', 'settings', 2, 1, 1, 'automatic_check', FALSE, 'Check automatically when all slots are filled', 'Incorrect answers briefly highlight and return to the bank when retry is enabled.'),
    ('type', 'answer_policy', 'settings', 0, 1, 1, 'answer_policy', FALSE, NULL, NULL),
    ('type', 'show_hint', 'settings', 1, 1, 1, 'show_hint', FALSE, NULL, NULL),
    ('type', 'prompt_kind', 'settings', 2, 1, 1, 'prompt_kind', FALSE, NULL, NULL),
    ('type', 'answer_kind', 'settings', 3, 1, 1, 'answer_kind', FALSE, NULL, NULL),
    ('sentence-builder', 'automatic_check', 'settings', 0, 1, 1, 'automatic_check', FALSE, 'Check automatically when the sentence is complete', NULL),
    ('sentence-builder', 'retry_incorrect', 'settings', 1, 1, 1, 'retry_incorrect', FALSE, NULL, NULL),
    ('sentence-builder', 'show_slots', 'settings', 2, 1, 1, 'show_slots', FALSE, NULL, NULL),
    ('sentence-builder', 'play_tile_audio', 'settings', 3, 1, 1, 'play_tile_audio', FALSE, NULL, NULL),
    ('sentence-builder', 'play_sentence_audio', 'settings', 4, 1, 1, 'play_sentence_audio', FALSE, NULL, NULL),
    ('build-hanzi', 'assembly_mode', 'settings', 0, 1, 1, 'mode', FALSE, NULL, NULL),
    ('build-hanzi', 'distractors', 'settings', 1, 1, 1, 'distractors', FALSE, 'Distractor components', NULL),
    ('build-hanzi', 'complexity', 'settings', 2, 1, 1, 'complexity', FALSE, NULL, NULL),
    ('build-hanzi', 'show_pinyin', 'settings', 3, 1, 1, 'show_pinyin', FALSE, NULL, NULL),
    ('build-hanzi', 'show_meaning', 'settings', 4, 1, 1, 'show_meaning', FALSE, 'Show word meaning', NULL),
    ('build-hanzi', 'assembly_audio', 'settings', 5, 1, 1, 'audio', FALSE, NULL, NULL),
    ('write-hanzi', 'character_policy', 'settings', 0, 1, 1, 'character_policy', FALSE, NULL, NULL),
    ('write-hanzi', 'writing_mode', 'settings', 1, 1, 1, 'mode', FALSE, NULL, NULL),
    ('write-hanzi', 'prefill', 'settings', 2, 1, 1, 'prefill', FALSE, NULL, NULL),
    ('write-hanzi', 'guidance', 'settings', 3, 1, 1, 'guidance', FALSE, NULL, NULL),
    ('write-hanzi', 'animation', 'settings', 4, 1, 1, 'animation', FALSE, NULL, NULL),
    ('write-hanzi', 'show_pinyin', 'settings', 5, 1, 1, 'show_pinyin', FALSE, NULL, 'Display the dictionary reading'),
    ('write-hanzi', 'show_meaning', 'settings', 6, 1, 1, 'show_meaning', FALSE, NULL, 'Display the dictionary definition'),
    ('write-hanzi', 'playable_audio', 'settings', 7, 1, 1, 'playable_audio', FALSE, NULL, 'Show a Mandarin Listen button'),
    ('write-hanzi', 'assistance', 'settings', 8, 1, 1, 'assistance', FALSE, NULL, NULL),
    ('listening-choice', 'pinyin_visibility', 'settings', 0, 1, 1, 'pinyin', FALSE, NULL, NULL),
    ('listening-choice', 'meaning_visibility', 'settings', 1, 1, 1, 'meaning', FALSE, NULL, NULL),
    ('listening-choice', 'autoplay', 'settings', 2, 1, 1, 'autoplay', FALSE, NULL, NULL),
    ('image-vocabulary', 'grid_size', 'settings', 0, 1, 1, 'grid_size', FALSE, NULL, NULL),
    ('image-vocabulary', 'correct_count', 'settings', 1, 1, 1, 'correct_count', FALSE, NULL, NULL),
    ('phrase-builder', 'granularity', 'settings', 0, 1, 1, 'granularity', FALSE, NULL, NULL),
    ('phrase-builder', 'layout', 'settings', 1, 1, 1, 'layout', FALSE, NULL, NULL),
    ('phrase-builder', 'distractors', 'settings', 2, 1, 1, 'distractors', FALSE, NULL, NULL),
    ('phrase-builder', 'show_target', 'settings', 3, 1, 1, 'show_target', FALSE, NULL, NULL),
    ('phrase-builder', 'show_pinyin', 'settings', 4, 1, 1, 'show_pinyin', FALSE, 'Show dictionary Pinyin', NULL),
    ('phrase-builder', 'enable_hint', 'settings', 5, 1, 1, 'enable_hint', FALSE, NULL, NULL),
    ('sentence-translation', 'direction', 'settings', 0, 1, 1, 'direction', FALSE, NULL, NULL),
    ('sentence-translation', 'show_pinyin', 'settings', 1, 1, 1, 'show_pinyin', FALSE, 'Show pinyin beneath Chinese source sentences', NULL),
    ('sentence-translation', 'show_slots', 'settings', 2, 1, 1, 'show_slots', FALSE, NULL, NULL),
    ('sentence-translation', 'highlight_boundary_words', 'settings', 3, 1, 1, 'highlight_boundary_words', FALSE, NULL, NULL),
    ('sentence-translation', 'play_source_audio', 'settings', 4, 1, 1, 'play_source_audio', FALSE, NULL, NULL),
    ('sentence-transformation', 'answer_mode', 'settings', 0, 1, 1, 'answer_mode', FALSE, NULL, NULL),
    ('sentence-transformation', 'show_pinyin', 'settings', 1, 1, 1, 'show_pinyin', FALSE, NULL, NULL),
    ('character-hunt', 'difficulty', 'settings', 0, 1, 1, 'difficulty', FALSE, NULL, NULL),
    ('word-mosaics', 'pairs', 'settings', 0, 1, 1, 'pairs', FALSE, NULL, NULL),
    ('word-mosaics', 'length', 'settings', 1, 1, 1, 'length', FALSE, NULL, NULL),
    ('word-mosaics', 'show_pinyin', 'settings', 2, 1, 1, 'pinyin', FALSE, NULL, NULL),
    ('story-builder', 'passage_sentences', 'settings', 0, 1, 1, 'passage_sentences', FALSE, NULL, 'Choose 5 to 10 passage sentences.'),
    ('story-builder', 'story_gaps', 'settings', 1, 1, 1, 'story_gaps', FALSE, NULL, NULL),
    ('story-builder', 'story_pinyin', 'settings', 2, 1, 1, 'story_pinyin', FALSE, NULL, NULL),
    ('reading-comprehension', 'passage_sentences', 'settings', 0, 1, 1, 'passage_sentences', FALSE, NULL, NULL),
    ('reading-comprehension', 'show_pinyin', 'settings', 1, 1, 1, 'reading_pinyin', FALSE, 'Show pinyin beneath passage sentences', NULL),
    ('conversation-practice', 'dialogue_turns', 'settings', 0, 1, 1, 'dialogue_turns', FALSE, NULL, 'Choose 5 to 10 conversational turns.'),
    ('conversation-practice', 'show_pinyin', 'settings', 1, 1, 1, 'conversation_pinyin', FALSE, 'Show speaker pinyin', NULL),
    ('dialogue-response', 'show_pinyin', 'settings', 0, 1, 1, 'conversation_pinyin', FALSE, 'Show speaker pinyin', NULL),
    ('dialogue-response', 'chat_choices', 'settings', 1, 1, 1, 'chat_choices', FALSE, NULL, NULL),
    ('fill-blank', 'cloze_grammar', 'settings', 0, 1, 1, 'cloze_grammar', FALSE, NULL, NULL),
    ('fill-blank', 'cloze_mode', 'settings', 1, 1, 1, 'cloze_mode', FALSE, NULL, NULL),
    ('fill-blank', 'cloze_meaning', 'settings', 2, 1, 1, 'cloze_meaning', FALSE, NULL, NULL),
    ('spot-mistake', 'mistake_mode', 'settings', 0, 1, 1, 'mistake_mode', FALSE, NULL, NULL),
    ('spot-mistake', 'mistake_meaning', 'settings', 1, 1, 1, 'mistake_meaning', FALSE, NULL, NULL),
    ('audio-dictation', 'dictation_replays', 'settings', 0, 1, 1, 'dictation_replays', FALSE, NULL, NULL),
    ('audio-dictation', 'dictation_strict', 'settings', 1, 1, 1, 'dictation_strict', FALSE, NULL, NULL),
    ('speaking', 'show_pinyin', 'settings', 0, 1, 1, 'speaking_pinyin', FALSE, NULL, NULL),
    ('speaking', 'show_meaning', 'settings', 1, 1, 1, 'speaking_meaning', FALSE, 'Show translation', NULL);

INSERT INTO exercise_parameter_options (
    exercise_code,
    parameter_code,
    option_code,
    title,
    ordinal,
    boolean_value,
    integer_value,
    text_value,
    variant_code,
    is_default,
    description
) VALUES
    ('matching', 'formats', 'eng-pinyin', 'Meaning → Pinyin', 0, NULL, NULL, 'eng-pinyin', 'eng-pinyin', FALSE, NULL),
    ('matching', 'formats', 'pinyin-hanzi', 'Pinyin → Hanzi', 1, NULL, NULL, 'pinyin-hanzi', 'pinyin-hanzi', FALSE, NULL),
    ('matching', 'formats', 'hanzi-eng', 'Hanzi → Meaning', 2, NULL, NULL, 'hanzi-eng', 'hanzi-eng', TRUE, NULL),
    ('matching', 'formats', 'audio-hanzi', 'Audio → Hanzi', 3, NULL, NULL, 'audio-hanzi', 'audio-hanzi', FALSE, NULL),
    ('matching', 'formats', 'audio-meaning', 'Audio → Meaning', 4, NULL, NULL, 'audio-meaning', 'audio-meaning', FALSE, NULL),
    ('matching', 'pair_count', '2', '2', 0, NULL, 2, NULL, NULL, FALSE, NULL),
    ('matching', 'pair_count', '3', '3', 1, NULL, 3, NULL, NULL, FALSE, NULL),
    ('matching', 'pair_count', '4', '4', 2, NULL, 4, NULL, NULL, TRUE, NULL),
    ('matching', 'pair_count', '5', '5', 3, NULL, 5, NULL, NULL, FALSE, NULL),
    ('matching', 'pair_count', '6', '6', 4, NULL, 6, NULL, NULL, FALSE, NULL),
    ('matching', 'pair_count', '7', '7', 5, NULL, 7, NULL, NULL, FALSE, NULL),
    ('matching', 'reverse_matching', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('matching', 'reverse_matching', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('matching', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('matching', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('matching', 'play_hanzi_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('matching', 'play_hanzi_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'formats', 'hanzi-to-meaning', 'Hanzi → Meaning', 0, NULL, NULL, 'hanzi-to-meaning', 'hanzi-to-meaning', TRUE, NULL),
    ('multiple-choice', 'formats', 'meaning-to-hanzi', 'Meaning → Hanzi', 1, NULL, NULL, 'meaning-to-hanzi', 'meaning-to-hanzi', FALSE, NULL),
    ('multiple-choice', 'formats', 'meaning-to-pinyin', 'Meaning → Pinyin', 2, NULL, NULL, 'meaning-to-pinyin', 'meaning-to-pinyin', FALSE, NULL),
    ('multiple-choice', 'formats', 'hanzi-to-pinyin', 'Hanzi → Pinyin', 3, NULL, NULL, 'hanzi-to-pinyin', 'hanzi-to-pinyin', FALSE, NULL),
    ('multiple-choice', 'formats', 'pinyin-to-hanzi', 'Pinyin → Hanzi', 4, NULL, NULL, 'pinyin-to-hanzi', 'pinyin-to-hanzi', FALSE, NULL),
    ('multiple-choice', 'formats', 'audio-to-hanzi', 'Audio → Hanzi', 5, NULL, NULL, 'audio-to-hanzi', 'audio-to-hanzi', FALSE, NULL),
    ('multiple-choice', 'formats', 'audio-to-meaning', 'Audio → Meaning', 6, NULL, NULL, 'audio-to-meaning', 'audio-to-meaning', FALSE, NULL),
    ('multiple-choice', 'formats', 'audio-to-pinyin', 'Audio → Pinyin', 7, NULL, NULL, 'audio-to-pinyin', 'audio-to-pinyin', FALSE, NULL),
    ('multiple-choice', 'formats', 'hanzi-to-audio', 'Hanzi → Audio', 8, NULL, NULL, 'hanzi-to-audio', 'hanzi-to-audio', FALSE, NULL),
    ('multiple-choice', 'formats', 'meaning-to-audio', 'Meaning → Audio', 9, NULL, NULL, 'meaning-to-audio', 'meaning-to-audio', FALSE, NULL),
    ('multiple-choice', 'formats', 'pinyin-to-audio', 'Pinyin → Audio', 10, NULL, NULL, 'pinyin-to-audio', 'pinyin-to-audio', FALSE, NULL),
    ('multiple-choice', 'formats', 'pinyin-to-meaning', 'Pinyin → Meaning', 11, NULL, NULL, 'pinyin-to-meaning', 'pinyin-to-meaning', FALSE, NULL),
    ('multiple-choice', 'formats', 'hanzi-to-image', 'Hanzi → Image', 12, NULL, NULL, 'hanzi-to-image', 'hanzi-to-image', FALSE, NULL),
    ('multiple-choice', 'formats', 'meaning-to-image', 'Meaning → Image', 13, NULL, NULL, 'meaning-to-image', 'meaning-to-image', FALSE, NULL),
    ('multiple-choice', 'formats', 'pinyin-to-image', 'Pinyin → Image', 14, NULL, NULL, 'pinyin-to-image', 'pinyin-to-image', FALSE, NULL),
    ('multiple-choice', 'formats', 'audio-to-image', 'Audio → Image', 15, NULL, NULL, 'audio-to-image', 'audio-to-image', FALSE, NULL),
    ('multiple-choice', 'formats', 'image-to-hanzi', 'Image → Hanzi', 16, NULL, NULL, 'image-to-hanzi', 'image-to-hanzi', FALSE, NULL),
    ('multiple-choice', 'formats', 'image-to-meaning', 'Image → Meaning', 17, NULL, NULL, 'image-to-meaning', 'image-to-meaning', FALSE, NULL),
    ('multiple-choice', 'formats', 'image-to-pinyin', 'Image → Pinyin', 18, NULL, NULL, 'image-to-pinyin', 'image-to-pinyin', FALSE, NULL),
    ('multiple-choice', 'formats', 'image-to-audio', 'Image → Audio', 19, NULL, NULL, 'image-to-audio', 'image-to-audio', FALSE, NULL),
    ('multiple-choice', 'counts.text', '2', '2', 0, NULL, 2, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.text', '3', '3', 1, NULL, 3, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.text', '4', '4', 2, NULL, 4, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'counts.text', '5', '5', 3, NULL, 5, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.text', '6', '6', 4, NULL, 6, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.image', '2', '2', 0, NULL, 2, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'counts.image', '3', '3', 1, NULL, 3, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'counts.image', '4', '4', 2, NULL, 4, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.image', '5', '5', 3, NULL, 5, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.image', '6', '6', 4, NULL, 6, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.audio', '2', '2', 0, NULL, 2, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'counts.audio', '3', '3', 1, NULL, 3, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'counts.audio', '4', '4', 2, NULL, 4, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.audio', '5', '5', 3, NULL, 5, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'counts.audio', '6', '6', 4, NULL, 6, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'play_hanzi_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('multiple-choice', 'play_hanzi_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'autoplay', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('multiple-choice', 'autoplay', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('character-builder', 'answer_policy', 'advance', 'Off', 0, NULL, NULL, 'advance', NULL, TRUE, NULL),
    ('character-builder', 'answer_policy', 'retry_until_correct', 'On', 1, NULL, NULL, 'retry_until_correct', NULL, FALSE, NULL),
    ('character-builder', 'character_audio', 'hidden', 'Off', 0, NULL, NULL, 'hidden', NULL, TRUE, NULL),
    ('character-builder', 'character_audio', 'manual', 'On', 1, NULL, NULL, 'manual', NULL, FALSE, NULL),
    ('character-builder', 'automatic_check', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('character-builder', 'automatic_check', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('type', 'answer_policy', 'advance', 'Off', 0, NULL, NULL, 'advance', NULL, TRUE, NULL),
    ('type', 'answer_policy', 'retry_until_correct', 'On', 1, NULL, NULL, 'retry_until_correct', NULL, FALSE, NULL),
    ('type', 'show_hint', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('type', 'show_hint', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('type', 'prompt_kind', 'hanzi', 'Hanzi', 0, NULL, NULL, 'hanzi', NULL, TRUE, NULL),
    ('type', 'prompt_kind', 'pinyin', 'Pinyin', 1, NULL, NULL, 'pinyin', NULL, FALSE, NULL),
    ('type', 'prompt_kind', 'english_meaning', 'English meaning', 2, NULL, NULL, 'english_meaning', NULL, FALSE, NULL),
    ('type', 'answer_kind', 'pinyin', 'Pinyin reading', 0, NULL, NULL, 'pinyin', NULL, TRUE, NULL),
    ('type', 'answer_kind', 'hanzi', 'Hanzi characters', 1, NULL, NULL, 'hanzi', NULL, FALSE, NULL),
    ('type', 'answer_kind', 'english_gloss', 'English gloss', 2, NULL, NULL, 'english_gloss', NULL, FALSE, NULL),
    ('type', 'answer_kind', 'chinese_meaning', 'Chinese meaning', 3, NULL, NULL, 'chinese_meaning', NULL, FALSE, NULL),
    ('sentence-builder', 'automatic_check', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-builder', 'automatic_check', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-builder', 'retry_incorrect', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-builder', 'retry_incorrect', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-builder', 'show_slots', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-builder', 'show_slots', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-builder', 'play_tile_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-builder', 'play_tile_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-builder', 'play_sentence_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-builder', 'play_sentence_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'assembly_mode', 'guided', 'Guided', 0, NULL, NULL, 'guided', NULL, FALSE, 'One missing component'),
    ('build-hanzi', 'assembly_mode', 'complete', 'Complete', 1, NULL, NULL, 'complete', NULL, TRUE, 'Build every component'),
    ('build-hanzi', 'assembly_mode', 'mixed', 'Mixed', 2, NULL, NULL, 'mixed', NULL, FALSE, 'Alternate both modes'),
    ('build-hanzi', 'distractors', '0', '0', 0, NULL, 0, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'distractors', '1', '1', 1, NULL, 1, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'distractors', '2', '2', 2, NULL, 2, NULL, NULL, TRUE, NULL),
    ('build-hanzi', 'distractors', '3', '3', 3, NULL, 3, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'complexity', '0', 'Mixed', 0, NULL, 0, NULL, NULL, TRUE, NULL),
    ('build-hanzi', 'complexity', '2', '2 parts', 1, NULL, 2, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'complexity', '3', '3 parts', 2, NULL, 3, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('build-hanzi', 'show_meaning', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'show_meaning', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('build-hanzi', 'assembly_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('build-hanzi', 'assembly_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('write-hanzi', 'character_policy', 'skip_trivial', 'Skip trivial', 0, NULL, NULL, 'skip_trivial', NULL, TRUE, 'Skip basic forms such as 一, 二 and 十'),
    ('write-hanzi', 'character_policy', 'include_all', 'All characters', 1, NULL, NULL, 'include_all', NULL, FALSE, 'Practise every Hanzi in the word'),
    ('write-hanzi', 'writing_mode', 'full', 'Complete character', 0, NULL, NULL, 'full', NULL, TRUE, NULL),
    ('write-hanzi', 'writing_mode', 'remaining', 'Remaining strokes', 1, NULL, NULL, 'remaining', NULL, FALSE, NULL),
    ('write-hanzi', 'writing_mode', 'mixed', 'Mixed', 2, NULL, NULL, 'mixed', NULL, FALSE, NULL),
    ('write-hanzi', 'prefill', 'quarter', '25%', 0, NULL, NULL, 'quarter', NULL, FALSE, NULL),
    ('write-hanzi', 'prefill', 'half', '50%', 1, NULL, NULL, 'half', NULL, TRUE, NULL),
    ('write-hanzi', 'prefill', 'three_quarters', '75%', 2, NULL, NULL, 'three_quarters', NULL, FALSE, NULL),
    ('write-hanzi', 'prefill', 'random', 'Random', 3, NULL, NULL, 'random', NULL, FALSE, NULL),
    ('write-hanzi', 'guidance', 'none', 'None', 0, NULL, NULL, 'none', NULL, FALSE, 'Write without stroke hints'),
    ('write-hanzi', 'guidance', 'start_cue', 'Stroke hint', 1, NULL, NULL, 'start_cue', NULL, TRUE, 'Preview the next stroke direction, with more help after mistakes'),
    ('write-hanzi', 'guidance', 'full_guide', 'Full guide', 2, NULL, NULL, 'full_guide', NULL, FALSE, 'Show the next stroke outline and starting point'),
    ('write-hanzi', 'animation', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('write-hanzi', 'animation', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('write-hanzi', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('write-hanzi', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('write-hanzi', 'show_meaning', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('write-hanzi', 'show_meaning', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('write-hanzi', 'playable_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('write-hanzi', 'playable_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('write-hanzi', 'assistance', 'after_three', 'After 3 mistakes', 0, NULL, NULL, 'after_three', NULL, TRUE, NULL),
    ('write-hanzi', 'assistance', 'after_five', 'After 5 mistakes', 1, NULL, NULL, 'after_five', NULL, FALSE, NULL),
    ('write-hanzi', 'assistance', 'off', 'Off', 2, NULL, NULL, 'off', NULL, FALSE, NULL),
    ('listening-choice', 'pinyin_visibility', 'never', 'Never', 0, NULL, NULL, 'never', NULL, FALSE, NULL),
    ('listening-choice', 'pinyin_visibility', 'after_answer', 'After answering', 1, NULL, NULL, 'after_answer', NULL, TRUE, NULL),
    ('listening-choice', 'pinyin_visibility', 'always', 'Always', 2, NULL, NULL, 'always', NULL, FALSE, NULL),
    ('listening-choice', 'meaning_visibility', 'never', 'Never', 0, NULL, NULL, 'never', NULL, FALSE, NULL),
    ('listening-choice', 'meaning_visibility', 'after_answer', 'After answering', 1, NULL, NULL, 'after_answer', NULL, TRUE, NULL),
    ('listening-choice', 'meaning_visibility', 'always', 'Always', 2, NULL, NULL, 'always', NULL, FALSE, NULL),
    ('listening-choice', 'autoplay', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('listening-choice', 'autoplay', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('image-vocabulary', 'grid_size', '2', '2 × 2', 0, NULL, 2, NULL, NULL, FALSE, NULL),
    ('image-vocabulary', 'grid_size', '3', '3 × 3', 1, NULL, 3, NULL, NULL, TRUE, NULL),
    ('image-vocabulary', 'grid_size', '4', '4 × 4', 2, NULL, 4, NULL, NULL, FALSE, NULL),
    ('image-vocabulary', 'correct_count', '1', '1', 0, NULL, 1, NULL, NULL, FALSE, NULL),
    ('image-vocabulary', 'correct_count', '2', '2', 1, NULL, 2, NULL, NULL, FALSE, NULL),
    ('image-vocabulary', 'correct_count', '3', '3', 2, NULL, 3, NULL, NULL, FALSE, NULL),
    ('image-vocabulary', 'correct_count', '4', '4', 3, NULL, 4, NULL, NULL, TRUE, NULL),
    ('phrase-builder', 'granularity', 'hanzi', 'Hanzi', 0, NULL, NULL, 'hanzi', NULL, TRUE, NULL),
    ('phrase-builder', 'granularity', 'words', 'Words', 1, NULL, NULL, 'words', NULL, FALSE, NULL),
    ('phrase-builder', 'granularity', 'mixed', 'Mixed', 2, NULL, NULL, 'mixed', NULL, FALSE, NULL),
    ('phrase-builder', 'layout', 'free_form', 'Free area', 0, NULL, NULL, 'free_form', NULL, TRUE, NULL),
    ('phrase-builder', 'layout', 'slots', 'Slots', 1, NULL, NULL, 'slots', NULL, FALSE, NULL),
    ('phrase-builder', 'layout', 'grouped_slots', 'Grouped slots', 2, NULL, NULL, 'grouped_slots', NULL, FALSE, NULL),
    ('phrase-builder', 'distractors', '0', '0', 0, NULL, 0, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'distractors', '2', '2', 1, NULL, 2, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'distractors', '4', '4', 2, NULL, 4, NULL, NULL, TRUE, NULL),
    ('phrase-builder', 'distractors', '6', '6', 3, NULL, 6, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'distractors', '8', '8', 4, NULL, 8, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'show_target', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'show_target', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('phrase-builder', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('phrase-builder', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'enable_hint', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('phrase-builder', 'enable_hint', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-translation', 'direction', 'mixed', 'Mixed', 0, NULL, NULL, 'mixed', NULL, TRUE, NULL),
    ('sentence-translation', 'direction', 'zh-to-en', 'Chinese → English', 1, NULL, NULL, 'zh-to-en', NULL, FALSE, NULL),
    ('sentence-translation', 'direction', 'en-to-zh', 'English → Chinese', 2, NULL, NULL, 'en-to-zh', NULL, FALSE, NULL),
    ('sentence-translation', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-translation', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-translation', 'show_slots', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-translation', 'show_slots', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-translation', 'highlight_boundary_words', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-translation', 'highlight_boundary_words', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-translation', 'play_source_audio', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-translation', 'play_source_audio', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('sentence-transformation', 'answer_mode', 'tiles', 'Word tiles', 0, NULL, NULL, 'tiles', NULL, TRUE, 'Arrange words and phrases'),
    ('sentence-transformation', 'answer_mode', 'typing', 'Typing', 1, NULL, NULL, 'typing', NULL, FALSE, 'Write the full sentence'),
    ('sentence-transformation', 'answer_mode', 'both', 'Mixed', 2, NULL, NULL, 'both', NULL, FALSE, 'Alternate methods per question'),
    ('sentence-transformation', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('sentence-transformation', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('character-hunt', 'difficulty', 'easy', 'Easy', 0, NULL, NULL, 'easy', NULL, FALSE, NULL),
    ('character-hunt', 'difficulty', 'medium', 'Medium', 1, NULL, NULL, 'medium', NULL, TRUE, NULL),
    ('character-hunt', 'difficulty', 'difficult', 'Difficult', 2, NULL, NULL, 'difficult', NULL, FALSE, NULL),
    ('character-hunt', 'difficulty', 'hardcore', 'Hardcore', 3, NULL, NULL, 'hardcore', NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '2', '2', 0, NULL, 2, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '3', '3', 1, NULL, 3, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '4', '4', 2, NULL, 4, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '5', '5', 3, NULL, 5, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '6', '6', 4, NULL, 6, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '7', '7', 5, NULL, 7, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'pairs', '8', '8', 6, NULL, 8, NULL, NULL, TRUE, NULL),
    ('word-mosaics', 'length', '0', 'Mixed', 0, NULL, 0, NULL, NULL, TRUE, NULL),
    ('word-mosaics', 'length', '1', '1 Hanzi', 1, NULL, 1, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'length', '2', '2 Hanzi', 2, NULL, 2, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'length', '3', '3 Hanzi', 3, NULL, 3, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'length', '4', '4+ Hanzi', 4, NULL, 4, NULL, NULL, FALSE, NULL),
    ('word-mosaics', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('word-mosaics', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('story-builder', 'passage_sentences', '5', '5', 0, NULL, 5, NULL, NULL, FALSE, NULL),
    ('story-builder', 'passage_sentences', '6', '6', 1, NULL, 6, NULL, NULL, FALSE, NULL),
    ('story-builder', 'passage_sentences', '7', '7', 2, NULL, 7, NULL, NULL, TRUE, NULL),
    ('story-builder', 'passage_sentences', '8', '8', 3, NULL, 8, NULL, NULL, FALSE, NULL),
    ('story-builder', 'passage_sentences', '9', '9', 4, NULL, 9, NULL, NULL, FALSE, NULL),
    ('story-builder', 'passage_sentences', '10', '10', 5, NULL, 10, NULL, NULL, FALSE, NULL),
    ('story-builder', 'story_gaps', '2', '2', 0, NULL, 2, NULL, NULL, FALSE, NULL),
    ('story-builder', 'story_gaps', '3', '3', 1, NULL, 3, NULL, NULL, TRUE, NULL),
    ('story-builder', 'story_gaps', '4', '4', 2, NULL, 4, NULL, NULL, FALSE, NULL),
    ('story-builder', 'story_gaps', '5', '5', 3, NULL, 5, NULL, NULL, FALSE, NULL),
    ('story-builder', 'story_gaps', '6', '6', 4, NULL, 6, NULL, NULL, FALSE, NULL),
    ('story-builder', 'story_pinyin', 'never', 'Never', 0, NULL, NULL, 'never', NULL, TRUE, NULL),
    ('story-builder', 'story_pinyin', 'after_answering', 'After answering', 1, NULL, NULL, 'after_answering', NULL, FALSE, NULL),
    ('story-builder', 'story_pinyin', 'always', 'Always', 2, NULL, NULL, 'always', NULL, FALSE, NULL),
    ('reading-comprehension', 'passage_sentences', '5', '5', 0, NULL, 5, NULL, NULL, FALSE, NULL),
    ('reading-comprehension', 'passage_sentences', '6', '6', 1, NULL, 6, NULL, NULL, FALSE, NULL),
    ('reading-comprehension', 'passage_sentences', '7', '7', 2, NULL, 7, NULL, NULL, TRUE, NULL),
    ('reading-comprehension', 'passage_sentences', '8', '8', 3, NULL, 8, NULL, NULL, FALSE, NULL),
    ('reading-comprehension', 'passage_sentences', '9', '9', 4, NULL, 9, NULL, NULL, FALSE, NULL),
    ('reading-comprehension', 'passage_sentences', '10', '10', 5, NULL, 10, NULL, NULL, FALSE, NULL),
    ('reading-comprehension', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('reading-comprehension', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('conversation-practice', 'dialogue_turns', '5', '5', 0, NULL, 5, NULL, NULL, FALSE, NULL),
    ('conversation-practice', 'dialogue_turns', '6', '6', 1, NULL, 6, NULL, NULL, FALSE, NULL),
    ('conversation-practice', 'dialogue_turns', '7', '7', 2, NULL, 7, NULL, NULL, TRUE, NULL),
    ('conversation-practice', 'dialogue_turns', '8', '8', 3, NULL, 8, NULL, NULL, FALSE, NULL),
    ('conversation-practice', 'dialogue_turns', '9', '9', 4, NULL, 9, NULL, NULL, FALSE, NULL),
    ('conversation-practice', 'dialogue_turns', '10', '10', 5, NULL, 10, NULL, NULL, FALSE, NULL),
    ('conversation-practice', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('conversation-practice', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('dialogue-response', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('dialogue-response', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('dialogue-response', 'chat_choices', '2', '2', 0, NULL, 2, NULL, NULL, FALSE, NULL),
    ('dialogue-response', 'chat_choices', '3', '3', 1, NULL, 3, NULL, NULL, TRUE, NULL),
    ('fill-blank', 'cloze_grammar', '0', 'Mixed', 0, NULL, 0, NULL, NULL, TRUE, NULL),
    ('fill-blank', 'cloze_grammar', '1', 'Vocabulary', 1, NULL, 1, NULL, NULL, FALSE, NULL),
    ('fill-blank', 'cloze_grammar', '2', 'Grammar particles', 2, NULL, 2, NULL, NULL, FALSE, NULL),
    ('fill-blank', 'cloze_mode', '0', 'Typing', 0, NULL, 0, NULL, NULL, TRUE, NULL),
    ('fill-blank', 'cloze_mode', '1', 'Word tiles', 1, NULL, 1, NULL, NULL, FALSE, NULL),
    ('fill-blank', 'cloze_mode', '2', 'Mixed', 2, NULL, 2, NULL, NULL, FALSE, NULL),
    ('fill-blank', 'cloze_meaning', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('fill-blank', 'cloze_meaning', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('spot-mistake', 'mistake_mode', '0', 'Identify and correct', 0, NULL, 0, NULL, NULL, TRUE, NULL),
    ('spot-mistake', 'mistake_mode', '1', 'Identify only', 1, NULL, 1, NULL, NULL, FALSE, NULL),
    ('spot-mistake', 'mistake_mode', '2', 'Mixed', 2, NULL, 2, NULL, NULL, FALSE, NULL),
    ('spot-mistake', 'mistake_meaning', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('spot-mistake', 'mistake_meaning', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('audio-dictation', 'dictation_replays', '0', 'Unlimited', 0, NULL, 0, NULL, NULL, TRUE, NULL),
    ('audio-dictation', 'dictation_replays', '1', '1', 1, NULL, 1, NULL, NULL, FALSE, NULL),
    ('audio-dictation', 'dictation_replays', '2', '2', 2, NULL, 2, NULL, NULL, FALSE, NULL),
    ('audio-dictation', 'dictation_replays', '3', '3', 3, NULL, 3, NULL, NULL, FALSE, NULL),
    ('audio-dictation', 'dictation_strict', 'false', 'False', 0, FALSE, NULL, NULL, NULL, TRUE, NULL),
    ('audio-dictation', 'dictation_strict', 'true', 'True', 1, TRUE, NULL, NULL, NULL, FALSE, NULL),
    ('speaking', 'show_pinyin', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('speaking', 'show_pinyin', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL),
    ('speaking', 'show_meaning', 'false', 'False', 0, FALSE, NULL, NULL, NULL, FALSE, NULL),
    ('speaking', 'show_meaning', 'true', 'True', 1, TRUE, NULL, NULL, NULL, TRUE, NULL);

INSERT INTO exercise_parameter_exclusions (
    exercise_code,
    parameter_code,
    option_code,
    other_parameter_code,
    other_option_code
) VALUES
    ('type', 'prompt_kind', 'hanzi', 'answer_kind', 'hanzi'),
    ('type', 'prompt_kind', 'hanzi', 'answer_kind', 'chinese_meaning'),
    ('type', 'prompt_kind', 'pinyin', 'answer_kind', 'pinyin'),
    ('type', 'prompt_kind', 'english_meaning', 'answer_kind', 'english_gloss'),
    ('image-vocabulary', 'grid_size', '2', 'correct_count', '4'),
    ('story-builder', 'passage_sentences', '5', 'story_gaps', '6');

INSERT INTO exercise_parameter_visibility (
    exercise_code,
    parameter_code,
    controller_code,
    controller_option_code
) VALUES
    ('write-hanzi', 'prefill', 'writing_mode', 'remaining'),
    ('write-hanzi', 'prefill', 'writing_mode', 'mixed'),
    ('matching', 'reverse_matching', 'formats', 'eng-pinyin'),
    ('matching', 'reverse_matching', 'formats', 'pinyin-hanzi'),
    ('matching', 'reverse_matching', 'formats', 'hanzi-eng');

INSERT INTO exercise_presets (
    exercise_code,
    code,
    title,
    ordinal
) VALUES
    ('matching', 'character-reading', 'Match characters and readings', 0),
    ('multiple-choice', 'listening-recognition', 'Listening recognition', 0),
    ('type', 'hanzi-from-pinyin', 'Type Hanzi from Pinyin', 0);

INSERT INTO exercise_preset_values (
    exercise_code,
    preset_code,
    parameter_code,
    option_code,
    ordinal
) VALUES
    ('matching', 'character-reading', 'formats', 'pinyin-hanzi', 0),
    ('multiple-choice', 'listening-recognition', 'formats', 'audio-to-hanzi', 0),
    ('type', 'hanzi-from-pinyin', 'prompt_kind', 'pinyin', 0),
    ('type', 'hanzi-from-pinyin', 'answer_kind', 'hanzi', 0);

INSERT INTO learning_target_types (
    code,
    recognition_domain
) VALUES
    ('lexical_entry', 'vocabulary'),
    ('grammar_construction', 'grammar'),
    ('graphic_unit', 'hanzi'),
    ('graphic_index_category', 'radical'),
    ('pronunciation_lesson', 'pinyin');

INSERT INTO collection_types (
    code,
    label,
    display_order
) VALUES
    ('vocabulary', 'Words', 1),
    ('character', 'Hanzi', 2),
    ('radical', 'Radicals', 3),
    ('grammar', 'Grammar', 4),
    ('pinyin', 'Pinyin', 5);

INSERT INTO collection_type_targets (
    collection_kind,
    target_type
) VALUES
    ('vocabulary', 'lexical_entry'),
    ('grammar', 'grammar_construction'),
    ('character', 'graphic_unit'),
    ('radical', 'graphic_index_category'),
    ('pinyin', 'pronunciation_lesson');

INSERT INTO dictionary_capabilities (
    capability_code,
    coverage
)
SELECT code, 'unknown' FROM dictionary_capability_types;

INSERT INTO exercise_implementation_plugins (
    implementation_id,
    plugin_id
)
SELECT id, 1 FROM exercise_implementations WHERE code IN ('write-hanzi', 'build-hanzi');
