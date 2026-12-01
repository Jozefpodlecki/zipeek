use std::cmp::Ordering;

use crate::services::database::RecognitionStrokeReference;

const POINTS_PER_STROKE: usize = 8;
const MAX_INPUT_STROKES: usize = 32;
const MAX_INPUT_POINTS: usize = 20_000;
const MAX_CANDIDATES: usize = 8;

type Point = [f64; 2];
type Stroke = Vec<Point>;

fn normalize(strokes: &[Stroke], invert_y: bool) -> Option<Vec<Stroke>> {
    let points: Vec<Point> = strokes
        .iter()
        .flat_map(|stroke| stroke.iter().copied())
        .collect();
    if points.len() < 2 || points.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
        return None;
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) =
        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for point in &points {
        min_x = min_x.min(point[0]);
        max_x = max_x.max(point[0]);
        min_y = min_y.min(point[1]);
        max_y = max_y.max(point[1]);
    }
    let scale = (max_x - min_x).max(max_y - min_y);
    if scale < 1.0 {
        return None;
    }
    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;
    Some(strokes.iter().map(|stroke| stroke.iter().map(|p| {
        let y = if invert_y { center_y - p[1] } else { p[1] - center_y };
        [(p[0] - center_x) / scale + 0.5, y / scale + 0.5]
    }).collect()).collect())
}

fn sample(stroke: &[Point]) -> Option<[Point; POINTS_PER_STROKE]> {
    if stroke.len() < 2 {
        return None;
    }
    let mut lengths = Vec::with_capacity(stroke.len());
    lengths.push(0.0);
    for pair in stroke.windows(2) {
        let distance = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
        lengths.push(lengths.last().copied().unwrap_or_default() + distance);
    }
    let total = *lengths.last()?;
    if total < 0.0001 {
        return None;
    }
    let mut index = 1;
    Some(std::array::from_fn(|step| {
        let target = total * step as f64 / (POINTS_PER_STROKE - 1) as f64;
        while index + 1 < lengths.len() && lengths[index] < target {
            index += 1;
        }
        let begin = lengths[index - 1];
        let fraction = ((target - begin) / (lengths[index] - begin).max(0.000001)).clamp(0.0, 1.0);
        let a = stroke[index - 1];
        let b = stroke[index];
        [a[0] + (b[0] - a[0]) * fraction, a[1] + (b[1] - a[1]) * fraction]
    }))
}

fn descriptor(strokes: &[Stroke], invert_y: bool) -> Option<Vec<[Point; POINTS_PER_STROKE]>> {
    normalize(strokes, invert_y)?.iter().map(|stroke| sample(stroke)).collect()
}

fn score(a: &[[Point; POINTS_PER_STROKE]], b: &[[Point; POINTS_PER_STROKE]]) -> f64 {
    let matched = a.len().min(b.len());
    let mut distance = (a.len().abs_diff(b.len()) as f64) * 1.2;
    for (left, right) in a.iter().zip(b.iter()) {
        for (p, q) in left.iter().zip(right.iter()) {
            distance += (p[0] - q[0]).hypot(p[1] - q[1]);
        }
    }
    distance / (matched.max(1) * POINTS_PER_STROKE) as f64
}

pub(super) fn rank(
    input: &[Stroke],
    references: Vec<RecognitionStrokeReference>,
) -> Result<Vec<String>, &'static str> {
    if input.is_empty() || input.len() > MAX_INPUT_STROKES
        || input.iter().map(Vec::len).sum::<usize>() > MAX_INPUT_POINTS
    {
        return Err("Draw one character with no more than 32 strokes");
    }
    let input = descriptor(input, false).ok_or("Draw clear strokes before recognizing")?;
    let mut matches = Vec::new();
    for reference in references {
        let Ok(medians) = serde_json::from_str::<Vec<Stroke>>(&reference.medians_json) else {
            continue;
        };
        if medians.len().abs_diff(input.len()) > 1 {
            continue;
        }
        if let Some(candidate) = descriptor(&medians, true) {
            matches.push((score(&input, &candidate), reference.character));
        }
    }
    matches.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal).then_with(|| a.1.cmp(&b.1)));
    Ok(matches.into_iter().take(MAX_CANDIDATES).map(|(_, character)| character).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranks_a_matching_two_stroke_character_first() {
        let draw = vec![vec![[0., 0.], [10., 0.]], vec![[5., -5.], [5., 5.]]];
        let references = vec![
            RecognitionStrokeReference { character: "十".into(), medians_json: "[[[0,100],[10,100]],[[5,95],[5,105]]]".into() },
            RecognitionStrokeReference { character: "二".into(), medians_json: "[[[0,100],[10,100]],[[0,90],[10,90]]]".into() },
        ];
        assert_eq!(rank(&draw, references).unwrap()[0], "十");
    }

    #[test]
    fn invalid_input_and_corrupt_references_are_safe() {
        assert!(rank(&[], vec![]).is_err());
        assert!(rank(&[vec![[f64::NAN, 0.], [1., 1.]]], vec![]).is_err());
        assert!(rank(&[vec![[0., 0.], [1., 1.]]], vec![RecognitionStrokeReference { character: "十".into(), medians_json: "broken".into() }]).unwrap().is_empty());
    }
}
