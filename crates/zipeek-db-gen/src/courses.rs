use zipeek_assets::inputs::VerifiedInputs;
use crate::{
    grammar::GrammarImportError,
    staged_csv::StagedCsv,
};
use zipeek_db::native::{Connection, DatabaseSession};

struct CourseSource {
    name: &'static str,
    header: &'static str,
    types: &'static str,
    statements: &'static [&'static str],
}

const SOURCES: &[CourseSource] = &[
    CourseSource {
        name: "course-catalogue",
        header: "id,display_order,title,subtitle,icon,accent",
        types: "{'id':'VARCHAR','display_order':'INTEGER','title':'VARCHAR','subtitle':'VARCHAR','icon':'VARCHAR','accent':'VARCHAR'}",
        statements: &[
            "INSERT INTO courses SELECT id, display_order, title, subtitle, icon, accent FROM source",
        ],
    },
    CourseSource {
        name: "course-pinyin-modules",
        header: "id,title,description",
        types: "{'id':'INTEGER','title':'VARCHAR','description':'VARCHAR'}",
        statements: &[
            "INSERT INTO course_modules SELECT 'pinyin', id, id, title, description FROM source",
        ],
    },
    CourseSource {
        name: "course-pinyin-lessons",
        header: "id,module_id,display_order,title,summary,explanation",
        types: "{'id':'VARCHAR','module_id':'INTEGER','display_order':'INTEGER','title':'VARCHAR','summary':'VARCHAR','explanation':'VARCHAR'}",
        statements: &[
            "INSERT INTO course_lessons SELECT 'pinyin', id, module_id, display_order, title, summary, explanation FROM source",
        ],
    },
    CourseSource {
        name: "course-pinyin-examples",
        header: "lesson_id,example_order,example_text,explanation",
        types: "{'lesson_id':'VARCHAR','example_order':'INTEGER','example_text':'VARCHAR','explanation':'VARCHAR'}",
        statements: &[
            "INSERT INTO course_lesson_examples SELECT 'pinyin', lesson_id, example_order, example_text, explanation, NULL, NULL, NULL FROM source",
        ],
    },
    CourseSource {
        name: "course-grammar-modules",
        header: "id,name,description",
        types: "{'id':'INTEGER','name':'VARCHAR','description':'VARCHAR'}",
        statements: &[
            "INSERT INTO course_modules SELECT 'grammar', id, id, name, description FROM source",
        ],
    },
    CourseSource {
        name: "course-grammar-lessons",
        header: "id,category_id,pattern_id,label,explanation,hanzi,pinyin,translation",
        types: "{'id':'INTEGER','category_id':'INTEGER','pattern_id':'INTEGER','label':'VARCHAR','explanation':'VARCHAR','hanzi':'VARCHAR','pinyin':'VARCHAR','translation':'VARCHAR'}",
        statements: &[
            "INSERT INTO course_lessons SELECT 'grammar', CAST(id AS VARCHAR), category_id, id + 1, label, NULL, explanation FROM source",
            "INSERT INTO course_lesson_examples SELECT 'grammar', CAST(id AS VARCHAR), 1, hanzi, NULL, hanzi, pinyin, translation FROM source",
            "INSERT INTO course_lesson_grammar SELECT 'grammar', CAST(id AS VARCHAR), pattern_id FROM source",
        ],
    },
];

pub(crate) fn import_courses(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<(), GrammarImportError> {
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    for source in SOURCES {
        let bytes = inputs
            .source(source.name)
            .ok_or(GrammarImportError::MissingSource(source.name))?
            .file()
            .bytes();
        let text = std::str::from_utf8(bytes)
            .map_err(|_| GrammarImportError::InvalidHeader(source.name))?;
        let expected = source
            .header
            .split(',')
            .map(|name| format!("\"{name}\""))
            .collect::<Vec<_>>()
            .join(",");
        let header = text.lines().next().unwrap_or_default();
        if header != expected && header != source.header {
            return Err(GrammarImportError::InvalidHeader(source.name));
        }
        let staged = StagedCsv::new(bytes)?;
        let path = staged.escaped_path()?;
        let reader = format!(
            "read_csv('{path}', header = false, skip = 1, auto_detect = false, delim = ',', quote = '\"', escape = '\"', strict_mode = true, null_padding = false, ignore_errors = false, columns = {})",
            source.types,
        );
        for statement in source.statements {
            let (insert, _) = statement
                .rsplit_once("FROM source")
                .expect("course source statement");
            transaction.execute(&format!("{insert}FROM {reader}"))?;
        }
    }
    if crate::grammar::count(connection, "SELECT count(*) FROM courses")? != 6
        || crate::grammar::count(
            connection,
            "SELECT count(*) FROM course_modules WHERE course_id = 'pinyin'",
        )? != 6
        || crate::grammar::count(
            connection,
            "SELECT count(*) FROM course_lessons WHERE course_id = 'pinyin'",
        )? != 12
        || crate::grammar::count(
            connection,
            "SELECT count(*) FROM course_modules WHERE course_id = 'grammar'",
        )? != 100
        || crate::grammar::count(
            connection,
            "SELECT count(*) FROM course_lessons WHERE course_id = 'grammar'",
        )? != 550
        || crate::grammar::count(connection, "SELECT count(*) FROM course_lesson_grammar")? != 550
        || crate::grammar::count(connection, "SELECT count(*) FROM course_lesson_examples")? != 598
        || crate::grammar::count(
            connection,
            "SELECT count(*) FROM course_lessons l WHERE length(trim(l.title)) = 0 OR length(trim(l.explanation)) = 0 OR (SELECT count(*) FROM course_lesson_examples e WHERE e.course_id = l.course_id AND e.lesson_id = l.id) <> CASE WHEN l.course_id = 'pinyin' THEN 4 ELSE 1 END",
        )? != 0
    {
        return Err(GrammarImportError::InvalidCatalogue);
    }
    transaction.commit()?;
    Ok(())
}
