use std::collections::BTreeSet;

use super::eligibility::*;
use super::model::*;

pub fn prepare_assessed(words: &[VisualWord], mode: ImageQuestionMode, seed: u64) -> Result<ImageQuestion, ImageQuestionError> {
    let admitted = words.iter().filter(|word| word.assessed.as_ref().is_some_and(AssessedVisual::standalone)).cloned().collect::<Vec<_>>();
    let mut pool=eligible_words(&admitted)?;
    let count=match mode {
        ImageQuestionMode::OneOfThree=>3,
        ImageQuestionMode::SelectAll=>pool.len().min(6).max(4),
        ImageQuestionMode::Grid(options) if options.valid()=>options.choice_count(),
        _=>return Err(ImageQuestionError::InvalidQuestion),
    };
    if pool.len()<count { return Err(ImageQuestionError::NotEnoughVisualWords); }
    let mut state=seed;
    for index in (1..pool.len()).rev() {
        state^=state<<13;state^=state>>7;state^=state<<17;
        pool.swap(index,(state as usize)%(index+1));
    }
    let bounded=pool.len()>=ASSESSED_VISUAL_SEARCH_LIMIT;
    pool.truncate(ASSESSED_VISUAL_SEARCH_LIMIT);
    let mut selected=Vec::new();
    let mut budget=10_000;
    if !search_assessed(&pool,0,count,&mut selected,&mut budget) {
        return Err(if budget==0 || bounded { ImageQuestionError::SearchBudgetExhausted } else { ImageQuestionError::NotEnoughVisualWords });
    }
    let selected=selected.into_iter().map(|index| pool[index].clone()).collect::<Vec<_>>();
    prepare(&selected,mode,seed)
}

fn compatible(left: &VisualWord,right: &VisualWord)->bool {
    !confusable(left.subject(),right.subject()) && !left.assessed.as_ref().zip(right.assessed.as_ref()).is_some_and(|(left,right)|
        left.family_ids.iter().any(|id| right.family_ids.contains(id)))
}

fn search_assessed(pool:&[VisualWord],start:usize,count:usize,selected:&mut Vec<usize>,budget:&mut usize)->bool {
    if selected.len()==count { return true; }
    if pool.len().saturating_sub(start)<count-selected.len() { return false; }
    for index in start..pool.len() {
        if *budget==0 { return false; } *budget-=1;
        if selected.iter().all(|&other| compatible(&pool[index],&pool[other])) {
            selected.push(index);
            if search_assessed(pool,index+1,count,selected,budget) { return true; }
            selected.pop();
        }
    }
    false
}

pub fn prepare(
    words: &[VisualWord],
    mode: ImageQuestionMode,
    seed: u64,
) -> Result<ImageQuestion, ImageQuestionError> {
    let required = match mode {
        ImageQuestionMode::OneOfThree => 3,
        ImageQuestionMode::SelectAll => 4,
        ImageQuestionMode::Grid(options) if options.valid() => options.choice_count(),
        ImageQuestionMode::Grid(_) => return Err(ImageQuestionError::InvalidQuestion),
    };
    let mut options = compatible_candidates(words, seed)?;
    if options.len() < required {
        return Err(ImageQuestionError::NotEnoughVisualWords);
    }
    let count = match mode {
        ImageQuestionMode::OneOfThree => 3,
        ImageQuestionMode::SelectAll => eligible_words(words)?.len().min(6),
        ImageQuestionMode::Grid(options) => options.choice_count(),
    };
    if options.len() < count {
        return Err(ImageQuestionError::NotEnoughVisualWords);
    }
    options.truncate(count);
    let target_count = mode.required_count();
    let correct_ids = options[..target_count]
        .iter()
        .map(|word| word.id)
        .collect::<BTreeSet<_>>();
    let subjects = options[..target_count]
        .iter()
        .map(VisualWord::subject)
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

pub fn compatible_candidates(
    words: &[VisualWord],
    seed: u64,
) -> Result<Vec<VisualWord>, ImageQuestionError> {
    let mut eligible = eligible_words(words)?;
    let mut rng = seed;
    for index in (1..eligible.len()).rev() {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        eligible.swap(index, (rng as usize) % (index + 1));
    }
    let mut options: Vec<VisualWord> = Vec::new();
    for candidate in eligible {
        if !options
            .iter()
            .any(|existing| !compatible(existing,&candidate))
        {
            options.push(candidate);
        }
    }
    Ok(options)
}
