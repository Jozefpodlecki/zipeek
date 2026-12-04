use crate::platform::database::queries::DbError;

use super::CourseRepository;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinyinLesson {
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

impl CourseRepository {
    pub async fn pinyin_lessons(&self) -> Result<Vec<PinyinLesson>, DbError> {
        let rows: Vec<LessonRow> = self
            .0
            .query(
                r#"
SELECT
    l.id AS slug, l.module_id,
    m.title AS module_title, m.description AS module_description,
    l.display_order, l.title, l.summary, l.explanation,
    e.example_order, e.example_text, e.explanation AS example_explanation
FROM course_lessons l
JOIN course_modules m ON m.course_id = l.course_id AND m.module_id = l.module_id
JOIN course_lesson_examples e ON e.course_id = l.course_id AND e.lesson_id = l.id
WHERE l.course_id = 'pinyin'
ORDER BY l.display_order, e.example_order
"#,
                vec![],
            )
            .await?;
        decode_lessons(rows)
    }
}

fn decode_lessons(mut rows: Vec<LessonRow>) -> Result<Vec<PinyinLesson>, DbError> {
    let invalid =
        || DbError::Decode("Incomplete or invalid Pinyin course; regenerate the dictionary".into());
    rows.sort_by_key(|row| (row.display_order, row.example_order));
    if rows.len() != 48 {
        return Err(invalid());
    }
    let mut lessons = Vec::with_capacity(12);
    for (index, group) in rows.chunks_exact(4).enumerate() {
        let first = &group[0];
        if group.iter().enumerate().any(|(example_index, row)| {
            row.display_order != index + 1
                || row.module_id != index / 2 + 1
                || row.example_order != example_index + 1
                || row.slug != first.slug
                || row.title != first.title
                || row.summary != first.summary
                || row.module_title != first.module_title
                || row.module_description != first.module_description
                || row.explanation != first.explanation
                || row.example_text.trim().is_empty()
                || row.example_explanation.trim().is_empty()
        }) || [
            first.slug.as_str(),
            first.title.as_str(),
            first.summary.as_str(),
            first.explanation.as_str(),
            first.module_title.as_str(),
            first.module_description.as_str(),
        ]
        .iter()
        .any(|text| text.trim().is_empty())
        {
            return Err(invalid());
        }
        lessons.push(PinyinLesson {
            slug: first.slug.clone(),
            title: first.title.clone(),
            summary: first.summary.clone(),
            module_title: first.module_title.clone(),
            module_description: first.module_description.clone(),
            explanation: first.explanation.clone(),
            examples: group
                .iter()
                .map(|row| (row.example_text.clone(), row.example_explanation.clone()))
                .collect(),
        });
    }
    Ok(lessons)
}
