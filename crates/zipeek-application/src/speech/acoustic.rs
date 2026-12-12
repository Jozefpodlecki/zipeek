const MIN_PITCH_ESTIMATES: usize = 5;
const LOW_SIGNAL_RMS: f32 = 0.008;
const NEAR_FULL_SCALE_NOTICE_FRACTION: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingNotice {
    LowSignalLevel,
    NearFullScaleSamples,
    NoPitchEstimates,
    LimitedPitchEstimates,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RelativePitch {
    points: Vec<(u32, Option<f32>)>,
}

impl RelativePitch {
    pub fn points(&self) -> &[(u32, Option<f32>)] {
        &self.points
    }

    pub fn shared_half_range<'a>(profiles: impl IntoIterator<Item = &'a Self>) -> u32 {
        let max = profiles
            .into_iter()
            .flat_map(|profile| &profile.points)
            .filter_map(|(_, value)| *value)
            .map(f32::abs)
            .fold(0.0, f32::max);
        ((max / 6.0).ceil().max(1.0) as u32) * 6
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcousticDescription {
    pub pitch_estimates: usize,
    pub frame_count: usize,
    pub notices: Vec<RecordingNotice>,
    pub relative_pitch: Option<RelativePitch>,
}

impl AcousticDescription {
    pub fn describe(
        rms: f32,
        near_full_scale_fraction: f32,
        points: &[(u32, Option<f32>)],
    ) -> Self {
        let mut frequencies: Vec<f32> = points
            .iter()
            .filter_map(|(_, value)| valid_frequency(*value))
            .map(f32::log2)
            .collect();
        let pitch_estimates = frequencies.len();
        let mut notices = Vec::new();
        if rms < LOW_SIGNAL_RMS {
            notices.push(RecordingNotice::LowSignalLevel);
        }
        if near_full_scale_fraction >= NEAR_FULL_SCALE_NOTICE_FRACTION {
            notices.push(RecordingNotice::NearFullScaleSamples);
        }
        if pitch_estimates == 0 {
            notices.push(RecordingNotice::NoPitchEstimates);
        } else if pitch_estimates < MIN_PITCH_ESTIMATES {
            notices.push(RecordingNotice::LimitedPitchEstimates);
        }
        let relative_pitch = if pitch_estimates >= MIN_PITCH_ESTIMATES {
            frequencies.sort_by(f32::total_cmp);
            let mid = pitch_estimates / 2;
            let baseline = if pitch_estimates % 2 == 0 {
                (frequencies[mid - 1] + frequencies[mid]) / 2.0
            } else {
                frequencies[mid]
            };
            Some(RelativePitch {
                points: points
                    .iter()
                    .map(|&(time, value)| {
                        (
                            time,
                            valid_frequency(value).map(|hz| 12.0 * (hz.log2() - baseline)),
                        )
                    })
                    .collect(),
            })
        } else {
            None
        };
        Self {
            pitch_estimates,
            frame_count: points.len(),
            notices,
            relative_pitch,
        }
    }
}

fn valid_frequency(value: Option<f32>) -> Option<f32> {
    value.filter(|hz| hz.is_finite() && *hz > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_pitch_is_independent_of_uniform_frequency_scaling() {
        let points = [
            (20, Some(100.0)),
            (60, Some(110.0)),
            (100, None),
            (140, Some(120.0)),
            (180, Some(130.0)),
            (220, Some(140.0)),
        ];
        let doubled: Vec<_> = points
            .iter()
            .map(|&(t, hz)| (t, hz.map(|v| v * 2.0)))
            .collect();
        let first = AcousticDescription::describe(0.1, 0.0, &points)
            .relative_pitch
            .unwrap();
        let second = AcousticDescription::describe(0.1, 0.0, &doubled)
            .relative_pitch
            .unwrap();
        for (&(time_a, a), &(time_b, b)) in first.points.iter().zip(&second.points) {
            assert_eq!(time_a, time_b);
            match (a, b) {
                (Some(a), Some(b)) => assert!((a - b).abs() < 0.0001),
                (None, None) => {}
                _ => panic!("Missing pitch must remain missing"),
            }
        }
        assert_eq!(first.points[2], (100, None));
        assert_eq!(first.points[3], (140, Some(0.0)));
        assert_eq!(RelativePitch::shared_half_range([&first, &second]), 6);
    }

    #[test]
    fn notices_do_not_invent_pitch_or_a_quality_score() {
        let quiet = AcousticDescription::describe(0.0, 0.0, &[(20, None)]);
        assert_eq!(
            quiet.notices,
            vec![
                RecordingNotice::LowSignalLevel,
                RecordingNotice::NoPitchEstimates
            ]
        );
        assert!(quiet.relative_pitch.is_none());
        let sparse =
            AcousticDescription::describe(0.2, 0.02, &[(20, Some(150.0)), (60, Some(f32::NAN))]);
        assert_eq!(sparse.pitch_estimates, 1);
        assert_eq!(sparse.frame_count, 2);
        assert_eq!(
            sparse.notices,
            vec![
                RecordingNotice::NearFullScaleSamples,
                RecordingNotice::LimitedPitchEstimates
            ]
        );
        assert!(sparse.relative_pitch.is_none());
    }

    #[test]
    fn even_median_is_geometric_and_scale_includes_extremes() {
        let points = [
            (20, Some(60.0)),
            (60, Some(100.0)),
            (100, Some(100.0)),
            (140, Some(200.0)),
            (180, Some(200.0)),
            (220, Some(500.0)),
        ];
        let profile = AcousticDescription::describe(0.1, 0.0, &points)
            .relative_pitch
            .unwrap();
        assert!((profile.points[2].1.unwrap() + 6.0).abs() < 0.001);
        assert!((profile.points[3].1.unwrap() - 6.0).abs() < 0.001);
        let range = RelativePitch::shared_half_range([&profile]);
        assert!(
            profile
                .points
                .iter()
                .filter_map(|(_, hz)| *hz)
                .all(|v| v.abs() <= range as f32)
        );
    }
}
