use zipeek_exercises::cloud_match::CloudPair;

use crate::platform::database::queries::WordQueryService;

use super::super::pairs::make_pairs;

pub async fn load_pairs(
    words: &WordQueryService,
    source: &str,
    standard: u8,
    level: u8,
    ids: Vec<i32>,
) -> Result<Vec<CloudPair>, String> {
    let words = if source == "hsk" {
        words.game_words_for_hsk(standard, level)
            .await
            .map_err(|error| error.to_string())?
    } else {
        words
            .by_ids(ids)
            .await
            .map_err(|error| error.to_string())?
    };
    Ok(make_pairs(words))
}
