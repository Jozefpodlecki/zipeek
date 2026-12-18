use super::*;

#[test]
fn assessed_preparation_requires_metadata_and_uses_families_and_canonical_subjects() {
    let mut pool = vec![
        VisualWord { id: 1, hanzi: "a".into(), english: "first meaning".into(), assessed: None },
        VisualWord { id: 2, hanzi: "b".into(), english: "second meaning".into(), assessed: None },
        VisualWord { id: 3, hanzi: "c".into(), english: "third meaning".into(), assessed: None },
    ];
    assert_eq!(prepare_assessed(&pool, ImageQuestionMode::OneOfThree, 7), Err(ImageQuestionError::NotEnoughVisualWords));
    for (word, subject) in pool.iter_mut().zip(["a bright red ball", "an open wooden box", "a running horse"]) {
        word.assessed = Some(AssessedVisual { sense_id: word.id as u32, representation_id: format!("{:064x}",word.id),
            subject: subject.into(), family_ids: vec![format!("{:064x}",word.id+1000)], contextual: false });
    }
    let question=prepare_assessed(&pool, ImageQuestionMode::OneOfThree, 7).unwrap();
    let target=question.options.iter().find(|word| question.correct_ids.contains(&word.id)).unwrap();
    assert!(question.prompt.contains(target.subject()));
    assert_ne!(target.subject(),target.english);
    let shared=pool[0].assessed.as_ref().unwrap().family_ids.clone();
    pool[1].assessed.as_mut().unwrap().family_ids=shared;
    assert_eq!(prepare_assessed(&pool, ImageQuestionMode::OneOfThree, 7), Err(ImageQuestionError::NotEnoughVisualWords));
    pool[1].assessed.as_mut().unwrap().family_ids=vec!["f".repeat(64)];
    pool[1].assessed.as_mut().unwrap().contextual=true;
    assert_eq!(prepare_assessed(&pool, ImageQuestionMode::OneOfThree, 7), Err(ImageQuestionError::NotEnoughVisualWords));
}
