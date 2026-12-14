use std::{error::Error, fmt};

use crate::{GeometryError, Point, Stroke, resample};

const POINTS_PER_STROKE: usize = 8;
const MAX_INPUT_STROKES: usize = 32;
const MAX_INPUT_POINTS: usize = 20_000;
const MAX_CANDIDATES: usize = 8;

pub struct RecognitionReference {
    pub character: String,
    pub strokes: Vec<Stroke>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecognitionError {
    InputLimit,
    UnclearStrokes,
}

impl fmt::Display for RecognitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InputLimit => "Draw one character with no more than 32 strokes",
            Self::UnclearStrokes => "Draw clear strokes before recognizing",
        })
    }
}

impl Error for RecognitionError {}

pub fn recognition_strokes(input: &[Vec<[f64; 2]>]) -> Result<Vec<Stroke>, GeometryError> {
    input.iter().map(|points| {
        let points = points.iter().map(|point| Point::new(point[0], point[1]))
            .collect::<Result<Vec<_>, _>>()?;
        Stroke::new(points)
    }).collect()
}

fn descriptor(strokes: &[Stroke], invert_y: bool) -> Option<Vec<Stroke>> {
    let mut points = strokes.iter().flat_map(|stroke| &stroke.points);
    let first = *points.next()?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.x, first.x, first.y, first.y);
    let mut count = 1;
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() { return None; }
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
        count += 1;
    }
    let scale = (max_x - min_x).max(max_y - min_y);
    if count < 2 || !scale.is_finite() || scale < 1.0 { return None; }
    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;
    strokes.iter().map(|stroke| {
        if stroke.points.len() < 2 { return None; }
        let points = stroke.points.iter().map(|point| {
            let y = if invert_y { center_y - point.y } else { point.y - center_y };
            Point::new((point.x - center_x) / scale + 0.5, y / scale + 0.5)
        }).collect::<Result<Vec<_>, _>>().ok()?;
        let normalized = Stroke::new(points).ok()?;
        if normalized.length() < 0.0001 { return None; }
        resample(&normalized, POINTS_PER_STROKE).ok()
    }).collect()
}

fn score(left: &[Stroke], right: &[Stroke]) -> f64 {
    let distance = left.len().abs_diff(right.len()) as f64 * 1.2
        + left.iter().zip(right).flat_map(|(left, right)| left.points.iter().zip(&right.points))
            .map(|(left, right)| left.distance(*right)).sum::<f64>();
    distance / (left.len().min(right.len()).max(1) * POINTS_PER_STROKE) as f64
}

pub fn rank_recognition(input: &[Stroke], references: &[RecognitionReference]) -> Result<Vec<String>, RecognitionError> {
    if input.is_empty() || input.len() > MAX_INPUT_STROKES
        || input.iter().map(|stroke| stroke.points.len()).sum::<usize>() > MAX_INPUT_POINTS {
        return Err(RecognitionError::InputLimit);
    }
    let input = descriptor(input, false).ok_or(RecognitionError::UnclearStrokes)?;
    let mut matches = references.iter().filter(|reference| reference.strokes.len().abs_diff(input.len()) <= 1)
        .filter_map(|reference| descriptor(&reference.strokes, true).map(|candidate| (score(&input, &candidate), &reference.character)))
        .collect::<Vec<_>>();
    matches.sort_by(|left, right| left.0.total_cmp(&right.0).then_with(|| left.1.cmp(right.1)));
    Ok(matches.into_iter().take(MAX_CANDIDATES).map(|(_, character)| character.clone()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_orientation_and_deterministic_ties() {
        let input = recognition_strokes(&[vec![[10.0, 20.0], [100.0, 80.0]]]).unwrap();
        let reference = || recognition_strokes(&[vec![[10.0, 80.0], [100.0, 20.0]]]).unwrap();
        let references = vec![
            RecognitionReference { character: "b".into(), strokes: reference() },
            RecognitionReference { character: "a".into(), strokes: reference() },
            RecognitionReference { character: "c".into(), strokes: input.clone() },
        ];
        assert_eq!(rank_recognition(&input, &references).unwrap(), ["a", "b", "c"]);
    }

    #[test]
    fn empty_degenerate_and_nonfinite_inputs_do_not_rank() {
        assert_eq!(rank_recognition(&[], &[]), Err(RecognitionError::InputLimit));
        let point = recognition_strokes(&[vec![[1.0, 1.0], [1.0, 1.0]]]).unwrap();
        assert_eq!(rank_recognition(&point, &[]), Err(RecognitionError::UnclearStrokes));
        assert!(recognition_strokes(&[vec![[f64::NAN, 1.0]]]).is_err());
        assert!(recognition_strokes(&[vec![]]).is_err());
    }
}
