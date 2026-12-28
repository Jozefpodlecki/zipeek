use zipeek_handwriting::MatchConfig;

pub const HANZI_STROKE_MATCHING_POLICY: MatchConfig = MatchConfig {
    samples: 32,
    maximum_start_error: 0.15,
    maximum_end_error: 0.16,
    maximum_average_error: 0.105,
    maximum_peak_error: 0.16,
    minimum_length_ratio: 0.45,
    maximum_length_ratio: 1.9,
};
