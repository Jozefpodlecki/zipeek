use super::ImageVocabularyOptions;
use super::candidates_from_dictionary;
use zipeek_core::*;

use super::toggle_selection;

use std::collections::BTreeSet;

use super::{ImageQuestionError, ImageQuestionMode, VisualWord, prepare};

fn words() -> Vec<VisualWord> {
    let fixtures = [
        ("猫", "cat"),
        ("狗", "dog"),
        ("苹果", "apple"),
        ("自行车", "bicycle"),
        ("汽车", "car"),
        ("房子", "house"),
        ("花", "flower"),
        ("树", "tree"),
    ];
    fixtures
        .into_iter()
        .enumerate()
        .map(|(index, (hanzi, english))| VisualWord {
            assessed: None,
            id: index as i32 + 1,
            hanzi: hanzi.to_owned(),
            english: english.to_owned(),
        })
        .collect()
}

#[test]
fn one_of_three_is_reproducible_and_grades_single_selection() {
    let mut words = words();
    let question = prepare(&words, ImageQuestionMode::OneOfThree, 42).unwrap();
    words.reverse();
    assert_eq!(
        question,
        prepare(&words, ImageQuestionMode::OneOfThree, 42).unwrap()
    );
    assert_eq!(question.options.len(), 3);
    assert_eq!(question.correct_ids.len(), 1);
    assert_eq!(question.grade(&question.correct_ids), Ok(true));
    assert_eq!(
        question.grade(&BTreeSet::new()),
        Err(ImageQuestionError::InvalidSelection)
    );
    let wrong = question
        .options
        .iter()
        .find(|option| !question.correct_ids.contains(&option.id))
        .unwrap();
    assert_eq!(question.grade(&BTreeSet::from([wrong.id])), Ok(false));
    assert_eq!(
        question.grade(&BTreeSet::from([
            wrong.id,
            *question.correct_ids.first().unwrap()
        ])),
        Err(ImageQuestionError::InvalidSelection)
    );
}

#[test]
fn multi_select_requires_every_correct_word_and_no_distractors() {
    let question = prepare(&words(), ImageQuestionMode::SelectAll, 9).unwrap();
    assert_eq!(question.correct_ids.len(), 2);
    assert_eq!(question.grade(&question.correct_ids), Ok(true));
    let one = BTreeSet::from([*question.correct_ids.first().unwrap()]);
    assert_eq!(question.grade(&one), Ok(false));
    let extra = question
        .options
        .iter()
        .find(|option| !question.correct_ids.contains(&option.id))
        .unwrap()
        .id;
    let mut over_selected = question.correct_ids.clone();
    over_selected.insert(extra);
    assert_eq!(question.grade(&over_selected), Ok(false));
    assert_eq!(
        question.grade(&BTreeSet::from([999])),
        Err(ImageQuestionError::InvalidSelection)
    );
}

#[test]
fn rejects_undersized_and_duplicate_pools() {
    assert_eq!(
        prepare(&words()[..2], ImageQuestionMode::OneOfThree, 1),
        Err(ImageQuestionError::NotEnoughVisualWords)
    );
    let mut pool = words();
    pool.push(pool[0].clone());
    assert_eq!(
        prepare(&pool, ImageQuestionMode::SelectAll, 1),
        Err(ImageQuestionError::DuplicateWordId)
    );
}

#[test]
fn refuses_ambiguous_glosses_and_requires_distinct_visual_choices() {
    let mut pool = words();
    pool[0].english = "classifier for animals".to_owned();
    pool[1].english = "cat".to_owned();
    pool[2].english = "CAT".to_owned();
    pool[3].english = "object 3".to_owned();
    pool[4].english = "variant of a noun".to_owned();
    pool[5].english = "surname Smith".to_owned();
    let question = prepare(&pool, ImageQuestionMode::OneOfThree, 3).unwrap();
    assert!(
        question
            .options
            .iter()
            .all(|option| option.english != "object 3")
    );
    assert!(
        question
            .options
            .iter()
            .all(|option| !option.english.starts_with("classifier"))
    );
    assert_eq!(
        question
            .options
            .iter()
            .filter(|option| option.english.eq_ignore_ascii_case("cat"))
            .count(),
        1
    );
    assert_eq!(
        prepare(&pool, ImageQuestionMode::SelectAll, 3),
        Err(ImageQuestionError::NotEnoughVisualWords)
    );
}

#[test]
fn generated_prompt_only_names_correct_visual_subjects() {
    let question = prepare(&words(), ImageQuestionMode::SelectAll, 23).unwrap();
    for option in &question.options {
        if question.correct_ids.contains(&option.id) {
            assert!(question.prompt.contains(&option.english));
        }
    }
    assert!(
        question
            .prompt
            .starts_with("Depict these concrete subjects clearly")
    );
}

#[test]
fn duplicate_identifier_is_rejected_even_if_one_gloss_is_ineligible() {
    let mut pool = words();
    let mut duplicate = pool[0].clone();
    duplicate.english = "classifier for cats".to_owned();
    pool.push(duplicate);
    assert_eq!(
        prepare(&pool, ImageQuestionMode::OneOfThree, 11),
        Err(ImageQuestionError::DuplicateWordId)
    );
}

#[test]
fn corrupted_generated_question_is_rejected_before_grading() {
    let mut question = prepare(&words(), ImageQuestionMode::OneOfThree, 3).unwrap();
    assert!(question.validate().is_ok());
    question.correct_ids = BTreeSet::from([999]);
    assert_eq!(
        question.validate(),
        Err(ImageQuestionError::InvalidQuestion)
    );
    assert_eq!(
        question.grade(&BTreeSet::from([999])),
        Err(ImageQuestionError::InvalidQuestion)
    );
}

#[test]
fn corrupted_choice_text_is_rejected_even_if_answer_ids_are_valid() {
    let mut question = prepare(&words(), ImageQuestionMode::OneOfThree, 3).unwrap();
    question.options[0].english = "description".repeat(30);
    assert_eq!(
        question.validate(),
        Err(ImageQuestionError::InvalidQuestion)
    );
    let mut question = prepare(&words(), ImageQuestionMode::OneOfThree, 3).unwrap();
    question.options[0].hanzi = "字".repeat(37);
    assert_eq!(
        question.validate(),
        Err(ImageQuestionError::InvalidQuestion)
    );
}

#[test]
fn ineligible_overlong_hanzi_cannot_enter_image_question() {
    let mut candidates = words();
    candidates[0].hanzi = "词".repeat(40);
    let question = prepare(&candidates, ImageQuestionMode::OneOfThree, 11).unwrap();
    assert!(!question.options.iter().any(|choice| choice.id == 1));
}

#[test]
fn configured_grid_sizes_and_answer_counts_are_deterministic() {
    let pool = (1..=24)
        .map(|id| VisualWord {
            assessed: None,
            id,
            hanzi: format!("字{id}"),
            english: format!("object {}", char::from(b'a' + (id - 1) as u8)),
        })
        .collect::<Vec<_>>();
    for (size, targets) in [(2, 1), (3, 4), (4, 4)] {
        let mode = ImageQuestionMode::Grid(ImageVocabularyOptions {
            grid_size: size,
            correct_count: targets,
        });
        let a = prepare(&pool, mode, 91).unwrap();
        let b = prepare(&pool, mode, 91).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.options.len(), usize::from(size).pow(2));
        assert_eq!(a.correct_ids.len(), usize::from(targets));
        assert_eq!(a.grade(&a.correct_ids), Ok(true));
    }
}

#[test]
fn configured_grids_reject_invalid_dimensions_and_counts() {
    for (size, targets) in [(1, 1), (2, 0), (2, 4), (3, 9), (4, 5), (4, 9), (5, 1)] {
        let options = ImageVocabularyOptions {
            grid_size: size,
            correct_count: targets,
        };
        assert!(!options.valid());
    }
    let mode = ImageQuestionMode::Grid(ImageVocabularyOptions {
        grid_size: 2,
        correct_count: 1,
    });
    let current = BTreeSet::from([1]);
    assert_eq!(toggle_selection(&current, mode, 2), BTreeSet::from([2]));
    let mode = ImageQuestionMode::Grid(ImageVocabularyOptions {
        grid_size: 3,
        correct_count: 2,
    });
    let current = BTreeSet::from([1, 2]);
    assert_eq!(toggle_selection(&current, mode, 3), current);
}

#[test]
fn nonvisual_idioms_and_abstract_concepts_are_not_picture_answers() {
    let mut pool = words();
    pool[0].english = "not knowing anything at all (idiom)".to_owned();
    pool[1].english = "subordinate".to_owned();
    pool[2].english = "to look".to_owned();
    pool[3].english = "one glance".to_owned();
    let question = prepare(&pool, ImageQuestionMode::OneOfThree, 22).unwrap();
    assert!(question.options.iter().all(|word| word.id > 4));
}

#[test]
fn confusable_targets_and_distractors_are_not_selected_together() {
    let mut pool = words();
    pool.push(VisualWord {
            assessed: None,
        id: 99,
        hanzi: "小狗".into(),
        english: "puppy".into(),
    });
    pool.push(VisualWord {
            assessed: None,
        id: 100,
        hanzi: "小猫".into(),
        english: "kitten".into(),
    });
    for seed in 0..32 {
        let question = prepare(&pool, ImageQuestionMode::SelectAll, seed).unwrap();
        let meanings = question
            .options
            .iter()
            .map(|word| word.english.as_str())
            .collect::<Vec<_>>();
        assert!(!(meanings.contains(&"dog") && meanings.contains(&"puppy")));
        assert!(!(meanings.contains(&"cat") && meanings.contains(&"kitten")));
    }
}

#[test]
fn dictionary_visual_candidates_require_concrete_nouns() {
    let make = |id: i64, english: &str, pos: PartOfSpeech| Word {
        id: WordId::try_from(id).unwrap(),
        simplified: format!("字{id}"),
        traditional: None,
        pinyin: "zì".to_owned(),
        pinyin_numeric: None,
        english: Some(english.to_owned()),
        part_of_speech: vec![pos],
        hsk2_level: None,
        hsk3_level: None,
        frequency: None,
    };
    let words = vec![
        make(1, "apple", PartOfSpeech::Noun),
        make(2, "to look", PartOfSpeech::Verb),
        make(
            3,
            "not knowing anything at all (idiom)",
            PartOfSpeech::Idiom,
        ),
        make(4, "subordinate", PartOfSpeech::Noun),
        make(5, "camera", PartOfSpeech::Noun),
    ];
    let candidates = candidates_from_dictionary(&words);
    assert_eq!(
        candidates
            .iter()
            .map(|word| word.english.as_str())
            .collect::<Vec<_>>(),
        vec!["apple", "camera"]
    );
}
