use std::{error::Error, fmt};

use crate::{GeometryError, Point, Stroke, resample};

const POINTS_PER_STROKE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalAxis {
    Down,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecognitionPolicy {
    pub input_axis: VerticalAxis,
    pub reference_axis: VerticalAxis,
    pub max_input_strokes: usize,
    pub max_input_points: usize,
    pub max_candidates: usize,
    pub stroke_count_tolerance: usize,
    pub minimum_input_extent: f64,
    pub minimum_reference_extent: f64,
}

pub struct RecognitionReference {
    pub label: String,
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
            Self::InputLimit => "Drawing exceeds recognition input limits or is empty",
            Self::UnclearStrokes => "Draw clear strokes before recognizing",
        })
    }
}

impl Error for RecognitionError {}

pub fn recognition_strokes(input: &[Vec<[f64; 2]>]) -> Result<Vec<Stroke>, GeometryError> {
    input
        .iter()
        .map(|points| {
            let points = points
                .iter()
                .map(|point| Point::new(point[0], point[1]))
                .collect::<Result<Vec<_>, _>>()?;
            Stroke::new(points)
        })
        .collect()
}

fn descriptor(strokes: &[Stroke], axis: VerticalAxis, minimum_extent: f64) -> Option<Vec<Stroke>> {
    let mut points = strokes.iter().flat_map(|stroke| &stroke.points);
    let first = *points.next()?;
    if !first.x.is_finite() || !first.y.is_finite() {
        return None;
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.x, first.x, first.y, first.y);
    let mut count = 1;
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() {
            return None;
        }
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
        count += 1;
    }
    let scale = (max_x - min_x).max(max_y - min_y);
    if count < 2 || !scale.is_finite() || scale <= 0.0 || scale < minimum_extent {
        return None;
    }
    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;
    strokes
        .iter()
        .map(|stroke| {
            if stroke.points.len() < 2 {
                return None;
            }
            let points = stroke
                .points
                .iter()
                .map(|point| {
                    let y = match axis {
                        VerticalAxis::Down => point.y - center_y,
                        VerticalAxis::Up => center_y - point.y,
                    };
                    Point::new((point.x - center_x) / scale + 0.5, y / scale + 0.5)
                })
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            let normalized = Stroke::new(points).ok()?;
            if normalized.length() < 0.0001 {
                return None;
            }
            resample(&normalized, POINTS_PER_STROKE).ok()
        })
        .collect()
}

fn score(left: &[Stroke], right: &[Stroke]) -> f64 {
    let distance = left.len().abs_diff(right.len()) as f64 * 1.2
        + left
            .iter()
            .zip(right)
            .flat_map(|(left, right)| left.points.iter().zip(&right.points))
            .map(|(left, right)| left.distance(*right))
            .sum::<f64>();
    distance / (left.len().min(right.len()).max(1) * POINTS_PER_STROKE) as f64
}

impl RecognitionPolicy {
    pub fn rank(
        &self,
        input: &[Stroke],
        references: &[RecognitionReference],
    ) -> Result<Vec<String>, RecognitionError> {
        if input.is_empty()
            || input.len() > self.max_input_strokes
            || input.iter().map(|stroke| stroke.points.len()).sum::<usize>() > self.max_input_points
        {
            return Err(RecognitionError::InputLimit);
        }
        let input = descriptor(input, self.input_axis, self.minimum_input_extent)
            .ok_or(RecognitionError::UnclearStrokes)?;
        let mut matches = references
            .iter()
            .filter(|reference| {
                reference.strokes.len().abs_diff(input.len()) <= self.stroke_count_tolerance
            })
            .filter_map(|reference| {
                descriptor(&reference.strokes, self.reference_axis, self.minimum_reference_extent)
                    .map(|candidate| (score(&input, &candidate), &reference.label))
            })
            .collect::<Vec<_>>();
        matches.sort_by(|left, right| {
            left.0.total_cmp(&right.0).then_with(|| left.1.cmp(right.1))
        });
        Ok(matches
            .into_iter()
            .take(self.max_candidates)
            .map(|(_, label)| label.clone())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalized_same_axis_references_use_explicit_extent_and_limits() {
        let input = recognition_strokes(&[vec![[0.1, 0.2], [0.9, 0.8]]]).unwrap();
        let policy = RecognitionPolicy {
            input_axis: VerticalAxis::Down,
            reference_axis: VerticalAxis::Down,
            max_input_strokes: 2,
            max_input_points: 4,
            max_candidates: 1,
            stroke_count_tolerance: 0,
            minimum_input_extent: 0.01,
            minimum_reference_extent: 0.01,
        };
        let references = [
            RecognitionReference { label: "b".into(), strokes: input.clone() },
            RecognitionReference { label: "a".into(), strokes: input.clone() },
            RecognitionReference { label: "excluded".into(), strokes: vec![input[0].clone(), input[0].clone()] },
        ];
        assert_eq!(policy.rank(&input, &references).unwrap(), ["a"]);
        assert_eq!(policy.rank(&[], &references), Err(RecognitionError::InputLimit));
    }
}
