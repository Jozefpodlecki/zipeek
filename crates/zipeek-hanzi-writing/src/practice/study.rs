use zipeek_handwriting::WritingSession;

use crate::reference_medians;

#[derive(Clone, PartialEq)]
pub struct StrokeStudy {
    pub session: WritingSession,
    pub paths: Vec<String>,
}

impl StrokeStudy {
    pub fn from_reference(paths: Vec<String>, medians: &[Vec<[f64; 2]>]) -> Result<Self, String> {
        if paths.iter().any(|path| path.len() > 100_000) {
            return Err("Reference stroke outline exceeds the supported limit".to_owned());
        }
        let medians = reference_medians(medians, paths.len())
            .map_err(|error| format!("Invalid stroke-reference geometry: {error:?}"))?;
        let session = WritingSession::new(medians)
            .ok_or_else(|| "No usable stroke geometry is available".to_owned())?;
        if paths.iter().any(|path| path.trim().is_empty()) {
            return Err("Reference contains an empty stroke outline".to_owned());
        }
        Ok(Self { session, paths })
    }
}
