use std::{collections::BTreeSet, env, fmt::Write as _, fs, path::PathBuf};

const HEADER: &str = "slug,label,taxonomy_version,parent_slug,description";

fn parse_record(line: &str) -> Result<Vec<String>, &'static str> {
    let mut fields = Vec::new();
    let mut chars = line.chars().peekable();
    loop {
        let mut value = String::new();
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next() {
                    Some('"') if chars.peek() == Some(&'"') => {
                        chars.next();
                        value.push('"');
                    }
                    Some('"') => break,
                    Some(character) => value.push(character),
                    None => return Err("unterminated quoted field"),
                }
            }
            if chars.peek().is_some_and(|character| *character != ',') {
                return Err("unexpected character after quoted field");
            }
        } else {
            while let Some(&character) = chars.peek() {
                if character == ',' {
                    break;
                }
                if character == '"' {
                    return Err("quote in unquoted field");
                }
                value.push(character);
                chars.next();
            }
        }
        fields.push(value);
        if chars.next().is_none() {
            return Ok(fields);
        }
    }
}

fn main() {
    let path = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("crate directory"))
        .join("data/categories.csv");
    println!("cargo:rerun-if-changed={}", path.display());
    let source = fs::read_to_string(&path).expect("read categories.csv");
    let mut lines = source.lines();
    assert_eq!(lines.next(), Some(HEADER), "invalid categories.csv header");
    let mut version = None;
    let mut slugs = BTreeSet::new();
    let mut roots = BTreeSet::new();
    let mut codes = String::new();
    let mut definitions = String::new();
    for (index, line) in lines.enumerate() {
        let row = index + 2;
        let fields = parse_record(line)
            .unwrap_or_else(|error| panic!("categories.csv row {row}: {error}"));
        let [slug, label, raw_version, parent, description]: [String; 5] = fields
            .try_into()
            .unwrap_or_else(|_| panic!("categories.csv row {row}: expected five fields"));
        let row_version: u32 = raw_version
            .parse()
            .unwrap_or_else(|_| panic!("categories.csv row {row}: invalid taxonomy version"));
        assert!(row_version > 0 && row_version <= i32::MAX as u32, "invalid taxonomy version at row {row}");
        if let Some(previous) = version {
            assert_eq!(previous, row_version, "mixed taxonomy versions at row {row}");
        }
        version = Some(row_version);
        assert!(
            !slug.is_empty()
                && slug.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
                && slugs.insert(slug.clone()),
            "invalid or duplicate category slug at row {row}: {slug}"
        );
        assert!(
            !label.trim().is_empty()
                && description.starts_with("Include: ")
                && description.contains(" Exclude: "),
            "missing label or explicit semantic boundaries at row {row}"
        );
        let parent_value = if parent.is_empty() {
            roots.insert(slug.clone());
            "None".to_owned()
        } else {
            assert!(roots.contains(&parent), "unknown or non-root parent at row {row}: {parent}");
            format!("Some({parent:?})")
        };
        writeln!(codes, "    {slug:?},").expect("write category code");
        writeln!(
            definitions,
            "    CategoryDefinition {{ slug: {slug:?}, label: {label:?}, parent_slug: {parent_value}, description: {description:?} }},"
        ).expect("write category definition");
    }
    let version = version.expect("categories.csv must not be empty");
    let generated = format!(
        "pub(crate) const TAXONOMY_VERSION: u32 = {version};\npub(crate) const CATEGORIES: &[&str] = &[\n{codes}];\npub(crate) const CATEGORY_DEFINITIONS: &[CategoryDefinition] = &[\n{definitions}];\n"
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output directory"))
        .join("category_catalogue.rs");
    fs::write(output, generated).expect("write generated category catalogue");
}
