use super::{Database, DbError};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PinyinLesson {
    pub slug: String,
    pub module_title: String,
    pub module_description: String,
    pub title: String,
    pub summary: String,
    pub explanation: String,
    pub examples: Vec<(String, String)>,
}

#[derive(Deserialize)]
struct LessonRow {
    slug: String,
    module_id: usize,
    module_title: String,
    module_description: String,
    display_order: usize,
    title: String,
    summary: String,
    explanation: String,
    example_order: usize,
    example_text: String,
    example_explanation: String,
}

impl Database {
    pub(crate) async fn pinyin_lessons(&self) -> Result<Vec<PinyinLesson>, DbError> {
        let rows: Vec<LessonRow> = self.query(
            "SELECT l.id AS slug, l.module_id, m.title AS module_title, m.description AS module_description, l.display_order, l.title, l.summary, l.explanation, e.example_order, e.example_text, e.explanation AS example_explanation FROM course_lessons l JOIN course_modules m ON m.course_id = l.course_id AND m.module_id = l.module_id JOIN course_lesson_examples e ON e.course_id = l.course_id AND e.lesson_id = l.id WHERE l.course_id = 'pinyin' ORDER BY l.display_order, e.example_order",
            vec![],
        ).await?;
        decode_lessons(rows)
    }
}

fn decode_lessons(mut rows: Vec<LessonRow>) -> Result<Vec<PinyinLesson>, DbError> {
    let invalid = || DbError::Decode("Incomplete or invalid Pinyin course; regenerate the dictionary".into());
    rows.sort_by_key(|row| (row.display_order, row.example_order));
    if rows.len() != 48 {
        return Err(invalid());
    }
    let mut lessons = Vec::with_capacity(12);
    for (index, group) in rows.chunks_exact(4).enumerate() {
        let first = &group[0];
        if group.iter().enumerate().any(|(example_index, row)| {
            row.display_order != index + 1 || row.module_id != index / 2 + 1
                || row.example_order != example_index + 1 || row.slug != first.slug
                || row.title != first.title || row.summary != first.summary
                || row.module_title != first.module_title || row.module_description != first.module_description
                || row.explanation != first.explanation
                || row.example_text.trim().is_empty() || row.example_explanation.trim().is_empty()
        }) || [first.slug.as_str(), first.title.as_str(), first.summary.as_str(), first.explanation.as_str(), first.module_title.as_str(), first.module_description.as_str()].iter().any(|text| text.trim().is_empty()) {
            return Err(invalid());
        }
        lessons.push(PinyinLesson {
            slug: first.slug.clone(), title: first.title.clone(), summary: first.summary.clone(),
            module_title: first.module_title.clone(), module_description: first.module_description.clone(),
            explanation: first.explanation.clone(),
            examples: group.iter().map(|row| (row.example_text.clone(), row.example_explanation.clone())).collect(),
        });
    }
    Ok(lessons)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<LessonRow> {
        (1..=12).flat_map(|lesson| (1..=4).map(move |example| LessonRow {
            slug: format!("lesson-{lesson}"), module_id: (lesson - 1) / 2 + 1,
            module_title: "Module".into(), module_description: "Module description".into(),
            display_order: lesson, title: "Title".into(), summary: "Summary".into(),
            explanation: "Explanation".into(), example_order: example,
            example_text: format!("Example {example}"), example_explanation: "Detail".into(),
        })).collect()
    }

    #[test]
    fn pinyin_rows_are_ordered_and_validated() {
        let mut valid = rows();
        valid.reverse();
        let decoded = decode_lessons(valid).unwrap();
        assert_eq!(decoded.len(), 12);
        assert_eq!(decoded[0].examples[0].0, "Example 1");
        let mut missing = rows();
        missing.pop();
        assert!(decode_lessons(missing).is_err());
        let mut duplicate = rows();
        duplicate[1].example_order = 1;
        assert!(decode_lessons(duplicate).is_err());
    }
}
