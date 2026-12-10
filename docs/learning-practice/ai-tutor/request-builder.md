# Tutor Request Builder

Requirements AT-09–12, AT-14. This is not the existing Sentence Builder exercise. It is constrained learner-to-tutor communication using application-owned, localisable templates with typed parameters. No arbitrary natural-language message composer or free-form prompt submission (including voice transcription as a general message channel). Open text, handwriting and speech answers remain available where required by exercise contracts.

## Request catalogue

| Example displayed template | Parameter authority |
| --- | --- |
| I want to practise [skill] / using [exercise]. | Pedagogy skill and exercise catalogue |
| Give me [quantity] more examples of [word] / about [topic]. | Bounded count, canonical word or semantic category |
| Explain [grammar] / my last mistake. | Curated grammar or current activity/outcome identity |
| What is the difference between [word A] and [word B]? | Distinct canonical vocabulary references |
| I want to revise [material]. | Recent/weak/previous material from learning history |
| Make the activities [easier / harder / more varied]. | Typed adjustments within pedagogy constraints |
| Show me [Pinyin / translation / hint]. | Actual presentation capabilities and assistance rules |
| Let's learn about [topic]. | Valid semantic categories |
| I am struggling with [skill]. | Supported capability |
| Skip this activity [optional reason]. | Predefined reasons (difficulty, repetition, preference etc.) |
| Report [issue] for this activity. | Predefined content report categories |

Templates can include multiple typed slots, quantity and presentation preferences. Human-readable sentences are representations of validated intentions, not authoritative prompts. Search/autocomplete accepts Hanzi, Pinyin and English as filters only; unmatched text cannot be submitted as a request. Bind stable canonical IDs, not labels; validate current eligibility, distinctness, scope and parameter combinations on dispatch. Stale options fail safely or refresh.

Provide a comprehensive builder plus context-sensitive shortcuts (explain last mistake, compare selected distractor and target, practise differently). AI may suggest instances of existing templates; application validates before offering them. Contextual choices refer to current activity/response identity; stale suggestions cannot apply to another activity silently. Localise template labels, support keyboard and accessible autocomplete, expose preview and disabled invalid send states.

## Execution

Local requests (e.g. reveal Pinyin, adjust assistance or retrieve revision candidates) should execute deterministically where possible. Requests requiring contextual explanation, examples or planning use the AI gateway. Respect temporary requests as plan preferences, not silent changes to global Settings. Keep active exercise and partial answer on tutor interaction; assistance effects are governed by the assessment contract. When AI is unavailable, keep local requests functional and explain unavailable operations without pretending a generated response exists.
