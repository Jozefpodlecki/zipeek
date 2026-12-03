pub(super) fn waveform_bar(peak: f32, index: usize, count: usize, progress: f64) -> (f32, bool) {
    let height = 3.0 + peak.clamp(0.0, 1.0) * 23.0;
    let played = count > 0 && (index as f64 + 0.5) / count as f64 <= progress;
    (height, played)
}


