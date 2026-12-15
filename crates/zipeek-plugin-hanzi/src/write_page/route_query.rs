use crate::studio::StudioMode;
use std::collections::HashMap;

use yew_router::prelude::Location;
use zipeek_core::WordId;

pub fn selected_word_id(location: Option<&Location>) -> Option<WordId> {
    location
        .and_then(|location| location.query::<HashMap<String, String>>().ok())
        .and_then(|query| {
            query
                .get(StudioMode::WORD_ID_QUERY)
                .and_then(|id| id.parse::<i64>().ok())
        })
        .and_then(|id| WordId::try_from(id).ok())
}
