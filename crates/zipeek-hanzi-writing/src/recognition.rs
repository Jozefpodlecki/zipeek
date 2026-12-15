use zipeek_handwriting::{
    RecognitionError, RecognitionPolicy, RecognitionReference, Stroke, VerticalAxis,
};

pub const HANZI_RECOGNITION_POLICY: RecognitionPolicy = RecognitionPolicy {
    input_axis: VerticalAxis::Down,
    reference_axis: VerticalAxis::Up,
    max_input_strokes: 32,
    max_input_points: 20_000,
    max_candidates: 8,
    stroke_count_tolerance: 1,
    minimum_input_extent: 1.0,
    minimum_reference_extent: 1.0,
};

pub fn recognition_reference_range(stroke_count: usize) -> (usize, usize) {
    let policy = HANZI_RECOGNITION_POLICY;
    (
        stroke_count.saturating_sub(policy.stroke_count_tolerance),
        stroke_count
            .saturating_add(policy.stroke_count_tolerance)
            .min(policy.max_input_strokes),
    )
}

pub fn rank_recognition(
    input: &[Stroke],
    references: &[RecognitionReference],
) -> Result<Vec<String>, RecognitionError> {
    HANZI_RECOGNITION_POLICY.rank(input, references)
}

pub fn recognition_error_message(error: RecognitionError) -> &'static str {
    match error {
        RecognitionError::InputLimit => "Draw one character with no more than 32 strokes",
        RecognitionError::UnclearStrokes => "Draw clear strokes before recognizing",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_handwriting::recognition_strokes;

    #[test]
    fn reference_orientation_and_deterministic_ties() {
        let input = recognition_strokes(&[vec![[10.0, 20.0], [100.0, 80.0]]]).unwrap();
        let reference = || recognition_strokes(&[vec![[10.0, 80.0], [100.0, 20.0]]]).unwrap();
        let references = vec![
            RecognitionReference { label: "b".into(), strokes: reference() },
            RecognitionReference { label: "a".into(), strokes: reference() },
            RecognitionReference { label: "c".into(), strokes: input.clone() },
        ];
        assert_eq!(rank_recognition(&input, &references).unwrap(), ["a", "b", "c"]);
    }

    #[test]
    fn repository_range_preserves_hanzi_candidate_bounds() {
        assert_eq!(recognition_reference_range(0), (0, 1));
        assert_eq!(recognition_reference_range(5), (4, 6));
        assert_eq!(recognition_reference_range(32), (31, 32));
        assert_eq!(recognition_reference_range(34), (33, 32));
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
