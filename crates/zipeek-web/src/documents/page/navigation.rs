use serde::Deserialize;

use crate::app::routing::Route;

#[derive(Deserialize)]
pub struct HeadingQuery {
    pub heading: String,
}

pub fn heading_target(query: HeadingQuery) -> Option<String> {
    let heading = query.heading;
    (!heading.is_empty()
        && heading.len() <= 512
        && heading.chars().all(|ch| ch.is_alphanumeric() || ch == '-'))
    .then_some(heading)
}

pub fn doc_route(path: &str) -> Route {
    Route::DocsArticle {
        file: path.replace('/', "~"),
    }
}

