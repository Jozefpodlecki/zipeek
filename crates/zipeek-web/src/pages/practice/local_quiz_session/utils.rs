pub(super) fn waveform_bar(peak: f32, index: usize, count: usize, progress: f64) -> (f32, bool) {
    let height = 3.0 + peak.clamp(0.0, 1.0) * 23.0;
    let played = count > 0 && (index as f64 + 0.5) / count as f64 <= progress;
    (height, played)
}

#[cfg(test)]
mod waveform_tests {
    use super::waveform_bar;

    #[test]
    fn waveform_progress_tracks_each_segment() {
        assert_eq!(waveform_bar(0.5, 0, 4, 0.0), (14.5, false));
        assert_eq!(waveform_bar(0.5, 0, 4, 0.25), (14.5, true));
        assert!(!waveform_bar(0.5, 3, 4, 0.25).1);
        assert!(waveform_bar(0.5, 3, 4, 1.0).1);
        assert!(!waveform_bar(0.5, 0, 0, 1.0).1);
    }
}

