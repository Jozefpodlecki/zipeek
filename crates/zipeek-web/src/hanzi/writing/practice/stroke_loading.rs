use crate::platform::database::queries::GlyphReference;
use crate::platform::database::queries::WordQueryService;
use zipeek_hanzi_writing::{WritingSession, reference_medians};

#[derive(Clone, PartialEq)]
pub(super) struct StrokeStudy {
    pub session: WritingSession,
    pub paths: Vec<String>,
}

impl StrokeStudy {
    pub fn parse(json: &str) -> Result<Self, String> {
        let asset: GlyphReference = serde_json::from_str(json)
            .map_err(|error| format!("Invalid stroke-reference JSON: {error}"))?;
        Self::from_asset(asset)
    }

    pub fn from_asset(asset: GlyphReference) -> Result<Self, String> {
        if asset.strokes.iter().any(|path| path.len() > 100_000) {
            return Err("Reference stroke outline exceeds the supported limit".to_owned());
        }
        let medians = reference_medians(&asset.medians, asset.strokes.len())
            .map_err(|error| format!("Invalid stroke-reference geometry: {error:?}"))?;
        let session = WritingSession::new(medians)
            .ok_or_else(|| "No usable stroke geometry is available".to_owned())?;
        if asset.strokes.iter().any(|path| path.trim().is_empty()) {
            return Err("Reference contains an empty stroke outline".to_owned());
        }
        Ok(Self {
            session,
            paths: asset.strokes,
        })
    }
}

pub(super) async fn load(
    queries: &WordQueryService,
    character: &str,
) -> Result<StrokeStudy, String> {
    let mut characters = character.chars();
    let hanzi = characters
        .next()
        .ok_or_else(|| "No character selected".to_owned())?;
    if characters.next().is_some() {
        return Err("Select one character at a time".to_owned());
    }
    StrokeStudy::from_asset(
        queries
            .stroke_reference(hanzi)
            .await
            .map_err(|error| error.to_string())?,
    )
}

