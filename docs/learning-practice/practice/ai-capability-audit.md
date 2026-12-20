# Practice AI capability audit

For future adaptive learning, see [AI Tutor activity contracts](../ai-tutor/activity-contracts.md). This audit describes existing Practice; it does not certify Tutor-compatible hosting, multimodal support or assistance-aware assessment.
Source-level review of the production Practice catalog and debug simulator, not a model-quality or browser acceptance report. The AI badges now describe required external services rather than hypothetical future features.

| Exercise ID | Content source | Answer assessment |
|---|---|---|
| matching | Dictionary only (including acquired material and personal Word Sets) | Local pair matching |
| multiple-choice | Dictionary | Local choice |
| type | Dictionary | Local text matching |
| character-builder | Dictionary | Local character order |
| build-hanzi | Dictionary decomposition layouts | Local spatial component placement |
| word-mosaics | Dictionary | Local matching |
| character-hunt | Dictionary | Local selection |
| listening-choice | Dictionary and pronunciation playback | Local choice |
| write-hanzi | Dictionary stroke geometry | Local geometry; not a scored session verdict |
| speaking | Selected vocabulary, local TTS reference, recording and local STT | Fixed/endless unscored practice; text recognition, not calibrated pronunciation grading |
| fill-blank | Authored questions | Local matching |
| audio-dictation | Authored questions and pronunciation playback | Local matching |
| sentence-builder | Authored questions or independently selected saved Sentence Sets | Local accepted text reconstruction with unique tile identities |
| spot-mistake | Authored questions | Local detection and repair; catalog still declares PracticeOnly while host supports assessed outcomes |
| sentence-transformation | AI-generated from sampled selected vocabulary, HSK metadata and grammar focus | Local matching against validated model-provided accepted answers |
| sentence-translation | AI-generated bilingual sentences | AI translation evaluator |
| phrase-builder | AI-generated phrase material | Local evaluation of validated content |
| dialogue-response | AI-generated dialogue and reply choices | Local assessment of generated choices |
| story-builder | AI-generated passage | Local assessment against generated content |
| reading-comprehension | AI-generated passage/questions | Local assessment against generated content |
| conversation-practice | AI-generated dialogue | Local assessment against generated content |
| image-vocabulary | AI scene and image generation | Local selection against generated content |
| test-exercise (debug) | Simulated | Unscored |

Matching is strictly local: its canonical vocabulary, readings, meanings, pair construction and scoring do not use a text-model provider. Speech playback is not evidence of text-model generation. Course activities and debug learner simulation have separate contracts; they are not covered by Practice AI badges.

Transformation now requires a configured model. Its model draft has a closed structured schema, bounded text, distinct tile IDs and accepted orders, locally resolved optional pronunciation with aligned tile readings, a supported target pattern and at least one retained selected vocabulary word. It is persisted with the session and reused on reload. Generation failure uses the existing retry/error state; there is no authored fallback. The three supported grammar patterns remain 是……的, 把 and 比. The existing authored questions are test fixtures only. HSK metadata guides generation but does not prove actual proficiency level; semantic equivalence, pinyin accuracy and grammar quality are not independently certified. Optional AI grading of other valid typed alternatives remains future work.

Translation, Transformation and Sentence Builder now share sentence prompt, answer assembly/drop zone, tile bank, reordering controls and icon actions. Their domain reducers and grading remain separate. The shared tile movement helper handles insertion before another tile or at the end.

Existing R716 in-progress transformation sessions do not contain the newly required generated instance and may be rejected by validation. Finish or discard those sessions before updating; start a new session after updating. No automatic deletion or history migration is implemented.

Both generated and saved-source Sentence Transformation use closed Hanzi-only model content contracts. Transformation preserves saved source Pinyin and enriches newly generated tiles in a single batched dictionary lookup; unresolved hints remain empty without invalidating accepted orders. No model-generated pronunciation is accepted in these generation responses.
