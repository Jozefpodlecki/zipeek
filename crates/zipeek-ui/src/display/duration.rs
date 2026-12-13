pub fn duration_label(ms: u64) -> String {
    if ms < 1000 { return format!("{ms} ms"); }
    if ms < 10_000 && ms % 1000 != 0 { return format!("{:.2}s", ms as f64 / 1000.0); }
    let seconds = ms.saturating_add(500) / 1000;
    let hours = seconds / 3600;
    let minutes = seconds / 60 % 60;
    let seconds = seconds % 60;
    if hours > 0 { format!("{hours}h {minutes}m {seconds}s") }
    else if minutes > 0 { format!("{minutes}m {seconds}s") }
    else { format!("{seconds}s") }
}

#[cfg(test)]
mod tests {
    use super::duration_label;

    #[test]
    fn formats_human_readable_duration() {
        assert_eq!(duration_label(450), "450 ms");
        assert_eq!(duration_label(1250), "1.25s");
        assert_eq!(duration_label(196787), "3m 17s");
        assert_eq!(duration_label(3725000), "1h 2m 5s");
    }
}
