use crate::hanzi::HanziRepository;
use zipeek_hanzi_writing::practice::StrokeStudy;

pub async fn load(queries: &HanziRepository, character: &str) -> Result<StrokeStudy, String> {
    let mut characters = character.chars();
    let hanzi = characters
        .next()
        .ok_or_else(|| "No character selected".to_owned())?;
    if characters.next().is_some() {
        return Err("Select one character at a time".to_owned());
    }
    let asset = queries
        .stroke_reference(hanzi)
        .await
        .map_err(|error| error.to_string())?;
    StrokeStudy::from_reference(asset.strokes, &asset.medians)
}
