use std::collections::BTreeSet;

use super::eligibility::{confusable, eligible_words};
use super::model::{ImageQuestion, ImageQuestionError, ImageQuestionMode, VisualWord};

pub fn prepare(
    words: &[VisualWord],
    mode: ImageQuestionMode,
    seed: u64,
) -> Result<ImageQuestion, ImageQuestionError> {
    let mut eligible = eligible_words(words)?;
    let required = match mode {
        ImageQuestionMode::OneOfThree => 3,
        ImageQuestionMode::SelectAll => 4,
        ImageQuestionMode::Grid(options) if options.valid() => options.choice_count(),
        ImageQuestionMode::Grid(_) => return Err(ImageQuestionError::InvalidQuestion),
    };
    if eligible.len() < required {
        return Err(ImageQuestionError::NotEnoughVisualWords);
    }

    let mut rng = seed;
    for index in (1..eligible.len()).rev() {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        eligible.swap(index, (rng as usize) % (index + 1));
    }
    let count = match mode {
        ImageQuestionMode::OneOfThree => 3,
        ImageQuestionMode::SelectAll => eligible.len().min(6),
        ImageQuestionMode::Grid(options) => options.choice_count(),
    };
    let mut options: Vec<VisualWord> = Vec::with_capacity(count);
    for candidate in eligible {
        if !options
            .iter()
            .any(|existing| confusable(&existing.english, &candidate.english))
        {
            options.push(candidate);
            if options.len() == count {
                break;
            }
        }
    }
    if options.len() != count {
        return Err(ImageQuestionError::NotEnoughVisualWords);
    }
    let target_count = mode.required_count();
    let correct_ids = options[..target_count]
        .iter()
        .map(|word| word.id)
        .collect::<BTreeSet<_>>();
    let subjects = options[..target_count]
        .iter()
        .map(|word| word.english.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let prompt = format!("Depict these concrete subjects clearly: {subjects}");

    options.rotate_left(((seed >> 12) as usize) % count);
    let question = ImageQuestion {
        mode,
        options,
        correct_ids,
        prompt,
    };
    question.validate()?;
    Ok(question)
}
