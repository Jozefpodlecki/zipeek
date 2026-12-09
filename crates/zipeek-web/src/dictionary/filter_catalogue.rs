use zipeek_services::dictionary::{BrowseFilter, LexicalFilter};
use crate::dictionary::{BrowseEntryType, BrowseField, BrowseFilterKind, BrowseFilterMetadata};
use std::iter::once;
use zipeek_core::HskSystem;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterChoice {
    filter: BrowseFilter,
    label: String,
    search_keys: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterCatalogue(Vec<FilterChoice>);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterChoices(Vec<FilterChoice>);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MatchRank {
    Exact,
    Prefix,
    Substring,
}

impl FilterChoice {
    fn new(filter: BrowseFilter, label: String, terms: &[&str]) -> Self {
        let search_keys = once(label.as_str())
            .chain(terms.iter().copied())
            .map(str::to_lowercase)
            .collect();
        Self {
            filter,
            label,
            search_keys,
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn filter(&self) -> &BrowseFilter {
        &self.filter
    }

    pub fn lexical_filter(&self) -> Option<&LexicalFilter> {
        match &self.filter {
            BrowseFilter::Lexical(filter) => Some(filter),
            BrowseFilter::Field(_) => None,
        }
    }

    fn match_rank(&self, query: &str) -> Option<MatchRank> {
        if query.is_empty() {
            return Some(MatchRank::Exact);
        }
        self.search_keys
            .iter()
            .filter_map(|key| {
                if key == query {
                    Some(MatchRank::Exact)
                } else if key.starts_with(query) {
                    Some(MatchRank::Prefix)
                } else if key.contains(query) {
                    Some(MatchRank::Substring)
                } else {
                    None
                }
            })
            .min()
    }
}

impl FilterChoices {
    const MAX_LEN: usize = 10;

    pub fn iter(&self) -> impl Iterator<Item = &FilterChoice> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&FilterChoice> {
        self.0.get(index)
    }
}

impl FilterCatalogue {
    pub fn from_metadata(metadata: &[BrowseFilterMetadata]) -> Self {
        let mut choices = Vec::new();
        for (value, label) in BrowseEntryType::OPTIONS {
            let terms: &[&str] = match value {
                BrowseEntryType::Idiom => &["idiom", "成语"],
                BrowseEntryType::Proverb => &["proverb", "谚语"],
                _ => &[],
            };
            choices.push(FilterChoice::new(
                BrowseFilter::Lexical(LexicalFilter::EntryType(value)),
                label.to_owned(),
                terms,
            ));
        }
        for (value, label) in BrowseField::OPTIONS {
            choices.push(FilterChoice::new(
                BrowseFilter::Field(value),
                label.to_owned(),
                &[],
            ));
        }
        for system in HskSystem::ALL {
            for level in system.levels() {
                choices.push(FilterChoice::new(
                    BrowseFilter::Lexical(LexicalFilter::Hsk(*level)),
                    level.badge_label(),
                    &[],
                ));
            }
        }
        for item in metadata {
            let (filter, prefix) = match item.kind {
                BrowseFilterKind::PartOfSpeech => (
                    BrowseFilter::Lexical(LexicalFilter::PartOfSpeech(item.value.clone())),
                    "Part of speech",
                ),
                BrowseFilterKind::Category => (
                    BrowseFilter::Lexical(LexicalFilter::Category(item.value.clone())),
                    "Topic",
                ),
                BrowseFilterKind::ExpressionSubtype => (
                    BrowseFilter::Lexical(LexicalFilter::ExpressionSubtype(item.value.clone())),
                    "Expression",
                ),
            };
            let leaf = item.label.rsplit(" / ").next().unwrap_or(&item.label);
            choices.push(FilterChoice::new(
                filter,
                format!("{prefix}: {}", item.label),
                &[&item.value, &item.label, leaf],
            ));
        }
        Self(choices)
    }

    pub fn search(&self, query: &str, selected: &[BrowseFilter]) -> FilterChoices {
        self.search_where(query, selected, |_| true)
    }

    pub fn search_lexical(&self, query: &str, selected: &[BrowseFilter]) -> FilterChoices {
        self.search_where(query, selected, |choice| choice.lexical_filter().is_some())
    }

    fn search_where(
        &self,
        query: &str,
        selected: &[BrowseFilter],
        accepts: impl Fn(&FilterChoice) -> bool,
    ) -> FilterChoices {
        let query = query.trim().to_lowercase();
        let mut matches: Vec<_> = self
            .0
            .iter()
            .filter(|choice| accepts(choice) && !selected.contains(choice.filter()))
            .filter_map(|choice| choice.match_rank(&query).map(|rank| (rank, choice)))
            .collect();
        matches.sort_by_key(|(rank, _)| *rank);
        FilterChoices(
            matches
                .into_iter()
                .take(FilterChoices::MAX_LEN)
                .map(|(_, choice)| choice.clone())
                .collect(),
        )
    }

    pub fn label(&self, filter: &BrowseFilter) -> Option<&str> {
        self.0
            .iter()
            .find(|choice| choice.filter() == filter)
            .map(FilterChoice::label)
    }
}
