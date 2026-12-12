use std::str;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU32,
    sync::LazyLock,
};
use thiserror::Error;
#[cfg(test)]
use zipeek_ai_protocol::prompts::classification::CategoryDefinition;

const HEADER: &str = "id,slug,label,parent_id,taxonomy_version,status,description";
pub const TAXONOMY_VERSION: u32 = 4;

#[derive(Debug, Error)]
pub enum CatalogueError {
    #[error("invalid categories.csv header")]
    Header,
    #[error("categories.csv contains no categories")]
    Empty,
    #[error("categories.csv row {row}: {reason}")]
    Row { row: usize, reason: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CategoryId(NonZeroU32);

impl CategoryId {
    fn parse(value: &str) -> Option<Self> {
        value.parse::<NonZeroU32>().ok().map(Self)
    }
}

struct Catalogue {
    levels: Vec<Vec<CategoryId>>,
    #[cfg(test)]
    codes: Vec<&'static str>,
    #[cfg(test)]
    definitions: Vec<CategoryDefinition>,
}

static CATALOGUE: LazyLock<Result<Catalogue, CatalogueError>> =
    LazyLock::new(|| parse_catalogue(super::CATEGORY_SOURCE));

pub(super) fn validate() -> Result<(), &'static CatalogueError> {
    CATALOGUE.as_ref().map(|_| ())
}

#[cfg(test)]
pub fn categories() -> &'static [&'static str] {
    &CATALOGUE
        .as_ref()
        .expect("invalid embedded category catalogue")
        .codes
}

#[cfg(test)]
pub fn category_definitions() -> &'static [CategoryDefinition] {
    &CATALOGUE
        .as_ref()
        .expect("invalid embedded category catalogue")
        .definitions
}

pub fn category_levels() -> impl Iterator<Item = String> {
    CATALOGUE
        .as_ref()
        .expect("invalid embedded category catalogue")
        .levels
        .iter()
        .map(|level| {
            level
                .iter()
                .map(|id| id.0.to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
}

fn parse_record(mut line: &'static str) -> Result<Vec<Cow<'static, str>>, &'static str> {
    let mut fields = Vec::new();
    loop {
        let (value, rest) = if let Some(quoted) = line.strip_prefix('"') {
            let mut offset = 0;
            loop {
                let end = offset
                    + quoted[offset..]
                        .find('"')
                        .ok_or("unterminated quoted field")?;
                if quoted.as_bytes().get(end + 1) == Some(&b'"') {
                    offset = end + 2;
                    continue;
                }
                let raw = &quoted[..end];
                let value = if offset == 0 {
                    Cow::Borrowed(raw)
                } else {
                    Cow::Owned(raw.replace("\"\"", "\""))
                };
                break (value, &quoted[end + 1..]);
            }
        } else {
            let end = line.find(',').unwrap_or(line.len());
            let raw = &line[..end];
            if raw.contains('"') {
                return Err("quote in unquoted field");
            }
            (Cow::Borrowed(raw), &line[end..])
        };
        fields.push(value);
        if rest.is_empty() {
            return Ok(fields);
        }
        line = rest
            .strip_prefix(',')
            .ok_or("unexpected character after quoted field")?;
    }
}

fn parse_catalogue(bytes: &'static [u8]) -> Result<Catalogue, CatalogueError> {
    let text = str::from_utf8(bytes).map_err(|_| CatalogueError::Header)?;
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(CatalogueError::Header);
    }
    let mut slugs = BTreeSet::new();
    let mut identities = BTreeMap::new();
    #[cfg(test)]
    let mut rows = Vec::new();
    for (index, line) in lines.enumerate() {
        let row = index + 2;
        let fail = |reason| CatalogueError::Row { row, reason };
        let [id, slug, label, parent, version, status, description]: [_; 7] = parse_record(line)
            .map_err(fail)?
            .try_into()
            .map_err(|_| fail("expected seven fields"))?;
        let id = CategoryId::parse(&id).ok_or_else(|| fail("invalid category id"))?;
        let parent = if parent.is_empty() {
            None
        } else {
            Some(CategoryId::parse(&parent).ok_or_else(|| fail("invalid parent id"))?)
        };
        if identities.insert(id, (row, parent, slug.clone())).is_some() {
            return Err(fail("duplicate category id"));
        }
        if version.parse::<u32>().ok() != Some(TAXONOMY_VERSION) {
            return Err(fail("unsupported taxonomy version"));
        }
        if slug.is_empty()
            || !slug.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
            || !slugs.insert(slug.clone())
        {
            return Err(fail("invalid or duplicate category slug"));
        }
        if label.trim().is_empty()
            || !description.starts_with("Include: ")
            || !description.contains(" Exclude: ")
        {
            return Err(fail("missing label or explicit semantic boundaries"));
        }
        if !matches!(status.as_ref(), "active" | "retired") {
            return Err(fail("invalid category status"));
        }
        #[cfg(test)]
        rows.push((id, slug, label, parent, status, description));
    }
    if identities.is_empty() {
        return Err(CatalogueError::Empty);
    }
    let mut levels: Vec<Vec<CategoryId>> = Vec::new();
    for (id, (row, parent, _)) in &identities {
        let fail = |reason| CatalogueError::Row { row: *row, reason };
        let mut seen = BTreeSet::from([*id]);
        let mut next = *parent;
        let mut depth = 0;
        while let Some(ancestor) = next {
            if !seen.insert(ancestor) {
                return Err(fail("cyclic category hierarchy"));
            }
            next = identities
                .get(&ancestor)
                .ok_or_else(|| fail("unknown parent id"))?
                .1;
            depth += 1;
        }
        if levels.len() <= depth {
            levels.resize_with(depth + 1, Vec::new);
        }
        levels[depth].push(*id);
    }
    #[cfg(test)]
    fn retain(value: Cow<'static, str>) -> &'static str {
        match value {
            Cow::Borrowed(s) => s,
            Cow::Owned(s) => Box::leak(s.into_boxed_str()),
        }
    }
    #[cfg(test)]
    let definitions: Vec<_> = rows
        .into_iter()
        .filter(|(_, _, _, _, status, _)| status == "active")
        .map(
            |(_, slug, label, parent, _, description)| CategoryDefinition {
                slug: retain(slug),
                label: retain(label),
                parent_slug: parent.map(|id| retain(identities[&id].2.clone())),
                description: retain(description),
            },
        )
        .collect();
    #[cfg(test)]
    let codes = definitions.iter().map(|category| category.slug).collect();
    Ok(Catalogue {
        #[cfg(test)]
        codes,
        #[cfg(test)]
        definitions,
        levels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_fields_and_empty_parent() {
        let fields =
            parse_record("food,Food,3,,\"Include: a, b and \"\"c\"\". Exclude: d.\"").unwrap();
        assert_eq!(fields[3], "");
        assert_eq!(fields[4], "Include: a, b and \"c\". Exclude: d.");
        assert!(parse_record("\"bad\"suffix").is_err());
    }

    #[test]
    fn hierarchy_is_order_independent_and_cycles_are_rejected() {
        let valid = b"id,slug,label,parent_id,taxonomy_version,status,description\n3,leaf,Leaf,2,4,active,Include: a. Exclude: b.\n1,root,Root,,4,active,Include: a. Exclude: b.\n2,child,Child,1,4,active,Include: a. Exclude: b.";
        let catalogue = parse_catalogue(valid).unwrap();
        assert_eq!(catalogue.levels.len(), 3);
        assert_eq!(catalogue.definitions[0].parent_slug, Some("child"));
        let cycle = b"id,slug,label,parent_id,taxonomy_version,status,description\n1,a,A,2,4,active,Include: a. Exclude: b.\n2,b,B,1,4,active,Include: a. Exclude: b.";
        assert!(matches!(
            parse_catalogue(cycle),
            Err(CatalogueError::Row { .. })
        ));
        let duplicate = b"id,slug,label,parent_id,taxonomy_version,status,description\n1,a,A,,4,active,Include: a. Exclude: b.\n1,b,B,,4,active,Include: a. Exclude: b.";
        assert!(matches!(
            parse_catalogue(duplicate),
            Err(CatalogueError::Row { .. })
        ));
    }

    #[test]
    fn invalid_catalogue_is_rejected() {
        assert!(matches!(
            parse_catalogue(b"wrong"),
            Err(CatalogueError::Header)
        ));
        assert!(matches!(
            parse_catalogue(b"id,slug,label,parent_id,taxonomy_version,status,description\n"),
            Err(CatalogueError::Empty)
        ));
        assert!(matches!(parse_catalogue(b"id,slug,label,parent_id,taxonomy_version,status,description\n1,child,Child,99,4,active,Include: a. Exclude: b."), Err(CatalogueError::Row { row: 2, .. })));
    }
}
