# Parts of speech

The canonical `GrammaticalClass` enum in `zipeek-data-protocol/src/model.rs` and the generator's reference catalogue define sixteen classes: noun, proper noun, verb, adjective, adverb, pronoun, numeral, classifier, preposition, conjunction, particle, auxiliary, interjection, onomatopoeia, localizer and time word.

Assign classes to individual senses manually. Expression kind, abbreviations, named-entity domains, stylistic qualifiers and review status are separate dimensions. Do not automatically map historical classification labels into the current taxonomy. Leave a classification absent when the source evidence does not support a confident decision.

Classifiers may be lexical entries themselves; the classifier relationship on a noun sense targets the appropriate classifier entry and sense. See [editorial workflow](../editorial-workflow.md).
