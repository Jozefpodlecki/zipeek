#[path = "build/csv.rs"]
mod csv;

include!("src/grammar/functions.rs");

macro_rules! function_expression {
    ($($variant:ident => $key:literal,)*) => {
        fn function_expression(key: &str) -> String {
            match key {
                "" => "None".to_owned(),
                $($key => concat!("Some(GrammarFunction::", stringify!($variant), ")").to_owned(),)*
                _ => panic!("Unknown grammar function: {key}"),
            }
        }
    };
}

grammar_functions!(function_expression);

fn optional_text(value: &str) -> String {
    if value.is_empty() {
        "None".to_owned()
    } else {
        format!("Some({value:?})")
    }
}

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::PathBuf,
};

struct Category {
    name: String,
    description: String,
}
struct Pattern {
    label: String,
    pinyin: String,
    explanation: String,
    short_label: String,
    pattern: String,
    function: String,
}
struct Lesson {
    label: String,
    explanation: String,
    hanzi: String,
    pinyin: String,
    translation: String,
    pattern_id: usize,
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/csv.rs");
    println!("cargo:rerun-if-changed=src/grammar/functions.rs");
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../zipeek-db-gen/data/grammar");
    let course_root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../zipeek-db-gen/data/courses");
    let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut categories = BTreeMap::new();
    for row in csv::read(&root.join("categories.csv"), &["id", "name", "description"]) {
        let [id, name, description]: [String; 3] = row.try_into().unwrap();
        assert!(
            categories
                .insert(id.parse::<usize>().unwrap(), Category { name, description })
                .is_none()
        );
    }
    assert!(
        categories.keys().copied().eq(1..=100),
        "Grammar curriculum categories must be contiguous"
    );
    let mut patterns = BTreeMap::new();
    for row in csv::read(
        &root.join("patterns.csv"),
        &[
            "id",
            "label",
            "pinyin",
            "explanation",
            "provenance",
            "short_label",
            "pattern",
            "function",
        ],
    ) {
        let [
            id,
            label,
            pinyin,
            explanation,
            provenance,
            short_label,
            pattern,
            function,
        ]: [String; 8] = row.try_into().unwrap();
        assert!(
            !label.trim().is_empty()
                && !explanation.trim().is_empty()
                && !provenance.trim().is_empty()
                && (short_label.is_empty() == pattern.is_empty())
                && (pattern.is_empty() == function.is_empty())
                && (short_label.is_empty() || !short_label.trim().is_empty())
                && (pattern.is_empty() || !pattern.trim().is_empty())
        );
        assert!(
            patterns
                .insert(
                    id.parse::<usize>().unwrap(),
                    Pattern {
                        label,
                        pinyin,
                        explanation,
                        short_label,
                        pattern,
                        function,
                    }
                )
                .is_none()
        );
    }
    let mut membership = BTreeMap::new();
    for row in csv::read(
        &root.join("pattern_categories.csv"),
        &["pattern_id", "category_id"],
    ) {
        let id = row[0].parse::<usize>().unwrap();
        let category = row[1].parse::<usize>().unwrap();
        assert!(patterns.contains_key(&id) && categories.contains_key(&category) && id < 832);
        assert!(membership.insert(id, category).is_none());
    }
    assert_eq!(membership.len(), patterns.len());
    let mut course_categories = BTreeMap::new();
    for row in csv::read(
        &course_root.join("grammar_courses.csv"),
        &["id", "name", "description"],
    ) {
        let [id, name, description]: [String; 3] = row.try_into().unwrap();
        assert!(
            course_categories
                .insert(id.parse::<usize>().unwrap(), Category { name, description })
                .is_none()
        );
    }
    assert!(course_categories.keys().copied().eq(1..=100));
    let mut lessons = BTreeMap::new();
    let mut course_membership = BTreeMap::new();
    for row in csv::read(
        &course_root.join("grammar_lessons.csv"),
        &[
            "id",
            "category_id",
            "pattern_id",
            "label",
            "explanation",
            "hanzi",
            "pinyin",
            "translation",
        ],
    ) {
        let [
            id,
            category,
            pattern_id,
            label,
            explanation,
            hanzi,
            pinyin,
            translation,
        ]: [String; 8] = row.try_into().unwrap();
        let id = id.parse::<usize>().unwrap();
        let category = category.parse::<usize>().unwrap();
        let pattern_id = pattern_id.parse::<usize>().unwrap();
        assert!(
            course_categories.contains_key(&category)
                && id / 8 + 1 == category
                && patterns.contains_key(&pattern_id)
        );
        assert!(
            [&label, &explanation, &hanzi, &pinyin, &translation]
                .iter()
                .all(|text| !text.trim().is_empty())
        );
        assert!(course_membership.insert(id, category).is_none());
        assert!(
            lessons
                .insert(
                    id,
                    Lesson {
                        label,
                        explanation,
                        hanzi,
                        pinyin,
                        translation,
                        pattern_id
                    }
                )
                .is_none()
        );
    }
    assert_eq!(lessons.len(), 550);
    let mut relations = BTreeSet::new();
    for row in csv::read(
        &root.join("relations.csv"),
        &["pattern_id", "related_pattern_id", "relation"],
    ) {
        let left = row[0].parse::<usize>().unwrap();
        let right = row[1].parse::<usize>().unwrap();
        assert!(left != right && patterns.contains_key(&left) && patterns.contains_key(&right));
        assert!(matches!(row[2].as_str(), "related" | "prerequisite"));
        assert!(relations.insert((left, right, row[2].clone())));
    }
    let mut generated = String::new();
    let mut pinyin = String::from("static GRAMMAR_PINYIN: [&[Option<&str>]; 100] = [\n");
    let names = [
        "INTRO",
        "TIME_PLACE",
        "POSSESSION_QUANTITY",
        "DESCRIPTIONS",
        "WANTS_ABILITIES",
    ];
    let mut course_names = Vec::new();
    for (region, category) in &course_categories {
        let ids = course_membership
            .iter()
            .filter_map(|(&id, &member)| (member == *region).then_some(id))
            .collect::<Vec<_>>();
        assert!(
            (4..=8).contains(&ids.len())
                && ids
                    .iter()
                    .copied()
                    .eq((*region - 1) * 8..(*region - 1) * 8 + ids.len()),
            "Grammar region {region} has invalid ordered slots"
        );
        let name = names
            .get(*region - 1)
            .map(|name| (*name).to_owned())
            .unwrap_or_else(|| format!("COURSE_{region}"));
        course_names.push(name.clone());
        let id = format!("grammar-{region}");
        writeln!(generated, "{}const {name}: GrammarCourse = GrammarCourse {{ id: {id:?}, title: {:?}, description: {:?}, points: &[", if *region <= 5 { "pub " } else { "" }, category.name, category.description).unwrap();
        pinyin.push_str("    &[\n");
        for id in ids {
            let lesson = &lessons[&id];
            writeln!(generated, "    GrammarPoint {{ label: {:?}, explanation: {:?}, example: {:?}, translation: {:?} }},", lesson.label, lesson.explanation, lesson.hanzi, lesson.translation).unwrap();
            writeln!(pinyin, "        Some({:?}),", lesson.pinyin).unwrap();
        }
        generated.push_str("] };\n");
        pinyin.push_str("    ],\n");
    }
    writeln!(
        generated,
        "pub(super) static COURSES: [GrammarCourse; 100] = [{}];",
        course_names.join(", ")
    )
    .unwrap();
    generated.push_str("pub const GRAMMAR_REGION_PLAN: [&str; 100] = [\n");
    for category in course_categories.values() {
        writeln!(generated, "    {:?},", category.name).unwrap();
    }
    generated.push_str("];\n");
    pinyin.push_str("];\n");
    let mut catalogue = String::from("pub static GRAMMAR_PATTERNS: &[GrammarPattern] = &[\n");
    for (&id, pattern) in &patterns {
        let category_id = membership[&id];
        let category = &categories[&category_id];
        let example = lessons
            .values()
            .find(|lesson| lesson.pattern_id == id)
            .map_or_else(
                || "None".to_owned(),
                |lesson| format!("Some(({:?}, {:?}))", lesson.hanzi, lesson.translation),
            );
        writeln!(catalogue, "    GrammarPattern {{ id: {id}, category_id: {category_id}, category: {:?}, label: {:?}, pinyin: {:?}, explanation: {:?}, short_label: {}, pattern: {}, function: {}, example: {example} }},", category.name, pattern.label, pattern.pinyin, pattern.explanation, optional_text(&pattern.short_label), optional_text(&pattern.pattern), function_expression(&pattern.function)).unwrap();
    }
    catalogue.push_str("];\n");
    catalogue.push_str("pub static COURSE_PATTERN_IDS: &[(u16, u16)] = &[\n");
    for (&id, lesson) in &lessons {
        writeln!(catalogue, "    ({id}, {}),", lesson.pattern_id).unwrap();
    }
    catalogue.push_str("];\n");
    fs::write(output.join("grammar_catalogue.rs"), catalogue).unwrap();
    fs::write(output.join("grammar_courses.rs"), generated).unwrap();
    fs::write(output.join("grammar_pinyin.rs"), pinyin).unwrap();
}
