use crate::markdown;
use std::collections::{BTreeMap, BTreeSet};

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct SearchIndex {
    pub paths: Vec<String>,
    pub terms: BTreeMap<String, Vec<(u32, u8)>>,
}

fn terms(text: &str) -> BTreeSet<String> {
    text.to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .map(str::to_owned)
        .collect()
}

impl SearchIndex {
    pub fn add(&mut self, path: &str, title: &str, markdown: &str) {
        let id = self.paths.len() as u32;
        self.paths.push(path.to_owned());
        let mut heading = false;
        let mut body = String::new();
        let mut headings = String::new();
        for event in Parser::new_ext(markdown, markdown::options()) {
            match event {
                Event::Start(Tag::Heading { .. }) => heading = true,
                Event::End(TagEnd::Heading(_)) => heading = false,
                Event::Text(text) | Event::Code(text) => {
                    body.push_str(&text);
                    body.push(' ');
                    if heading {
                        headings.push_str(&text);
                        headings.push(' ');
                    }
                }
                _ => body.push(' '),
            }
        }
        let mut weights = BTreeMap::new();
        for (text, weight) in [(&body[..], 1), (path, 2), (&headings[..], 3), (title, 4)] {
            for term in terms(text) {
                weights.insert(term, weight);
            }
        }
        for (term, weight) in weights {
            self.terms.entry(term).or_default().push((id, weight));
        }
    }

    pub fn search(&self, query: &str) -> BTreeMap<String, u32> {
        let mut result: Option<BTreeMap<u32, u32>> = None;
        for term in terms(query) {
            let mut matches = BTreeMap::<u32, u32>::new();
            for (word, postings) in self.terms.range(term.clone()..) {
                if !word.starts_with(&term) {
                    break;
                }
                for (id, weight) in postings {
                    let score = u32::from(*weight) * 2 + if word == &term { 1 } else { 0 };
                    let current = matches.entry(*id).or_default();
                    *current = (*current).max(score);
                }
            }
            result = Some(match result {
                None => matches,
                Some(mut previous) => {
                    previous.retain(|path, score| {
                        if let Some(next) = matches.get(path) {
                            *score += next;
                            true
                        } else {
                            false
                        }
                    });
                    previous
                }
            });
        }
        result
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(id, score)| {
                self.paths
                    .get(id as usize)
                    .map(|path| (path.clone(), score))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefix_and_multi_term_search_rank_headings() {
        let mut index = SearchIndex::default();
        index.add("a.md", "DuckDB", "# Storage\nLexical data");
        index.add("b.md", "Other", "DuckDB lexical data");
        index.add("c.md", "Other", "DuckDB only");
        let result = index.search("DUCK lex");
        assert_eq!(result.len(), 2);
        assert!(result["a.md"] > result["b.md"]);
        assert!(index.search("missing").is_empty());
    }
}
