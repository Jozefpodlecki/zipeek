use serde::Deserialize;

use crate::route::Route;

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

#[cfg(test)]
mod tests {
    use super::{HeadingQuery, heading_target};

    #[test]
    fn heading_targets_are_bounded() {
        assert_eq!(
            heading_target(HeadingQuery {
                heading: "你好-heading".into()
            }),
            Some("你好-heading".into())
        );
        assert_eq!(
            heading_target(HeadingQuery {
                heading: "a/b".into()
            }),
            None
        );
        assert_eq!(
            heading_target(HeadingQuery {
                heading: "a".repeat(513)
            }),
            None
        );
    }
}
