use super::super::value::{Row, cell, row};
use crate::lexical::LexicalImportError;
use zipeek_core::cedict::{display_pronunciation, normalize_pronunciation};
use zipeek_data_protocol::{Hsk3Band, LexicalEntry, SourceReference};

fn is_han(character: char) -> bool {
    matches!(u32::from(character), 0x3007 | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2A6DF | 0x2A700..=0x2B73F | 0x2B740..=0x2B81F | 0x2B820..=0x2CEAF | 0x2CEB0..=0x2EBEF | 0x2EBF0..=0x2EE5F | 0x2F800..=0x2FA1F | 0x30000..=0x3134F | 0x31350..=0x323AF | 0x323B0..=0x3347F)
}

fn source_row(
    entry: u32,
    sense: Option<u32>,
    form: Option<usize>,
    order: usize,
    source: &SourceReference,
) -> Result<Row, LexicalImportError> {
    Ok(row![
        entry,
        sense,
        form,
        order,
        source.snapshot_id.get(),
        source.record_id.get(),
        &source.original_text
    ])
}

pub fn entries_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    rows.push(row![
        id,
        &entry.simplified,
        &entry.traditional,
        display_pronunciation(&entry.pinyin),
        normalize_pronunciation(&entry.pinyin),
        entry.frequency_rank,
        entry.kind,
        entry.expression_subtype,
        &entry.literal_gloss,
        &entry.origin,
        &entry.story,
        entry.review_status,
        entry.simplified.chars().filter(|c| is_han(*c)).count(),
        entry.simplified.chars().count()
    ]);
    Ok(())
}

pub fn senses_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, sense) in entry.senses.iter().enumerate() {
        rows.push(row![
            sense.id.get(),
            id,
            index + 1,
            &sense.definition,
            &sense.definition_zh,
            &sense.usage_note
        ]);
    }
    Ok(())
}

pub fn glosses_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, gloss) in sense.glosses.iter().enumerate() {
            rows.push(row![sid, index + 1, gloss]);
        }
    }
    Ok(())
}

pub fn sense_pos_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for code in &sense.parts_of_speech {
            rows.push(row![sid, code]);
        }
    }
    Ok(())
}

pub fn sense_categories_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for category in &sense.category_ids {
            rows.push(row![sid, category.get()]);
        }
    }
    Ok(())
}

pub fn sense_qualifiers_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for qualifier in &sense.qualifiers {
            rows.push(row![sid, qualifier]);
        }
    }
    Ok(())
}

pub fn sense_regions_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for region in &sense.regions {
            rows.push(row![sid, region]);
        }
    }
    Ok(())
}

pub fn forms_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, form) in entry.forms.iter().enumerate() {
        rows.push(row![
            id,
            index + 1,
            form.kind,
            &form.simplified,
            &form.traditional,
            normalize_pronunciation(&form.pinyin)
        ]);
    }
    Ok(())
}

pub fn form_senses_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, form) in entry.forms.iter().enumerate() {
        for sense in &form.sense_ids {
            rows.push(row![id, index + 1, sense.get()]);
        }
    }
    Ok(())
}

pub fn classifiers_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, target) in sense.classifiers.iter().enumerate() {
            rows.push(row![
                sid,
                index + 1,
                target.entry_id.get(),
                target.sense_id.map(|v| v.get())
            ]);
        }
    }
    Ok(())
}

pub fn grammar_links_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for grammar in &sense.grammar {
            rows.push(row![
                sid,
                grammar.pattern_id.get(),
                grammar.role,
                &grammar.note
            ]);
        }
    }
    Ok(())
}

pub fn relations_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, relation) in entry.relations.iter().enumerate() {
        rows.push(row![
            id,
            Option::<u32>::None,
            index + 1,
            relation.kind,
            relation.target.entry_id.get(),
            relation.target.sense_id.map(|v| v.get())
        ]);
    }
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, relation) in sense.relations.iter().enumerate() {
            rows.push(row![
                id,
                sid,
                index + 1,
                relation.kind,
                relation.target.entry_id.get(),
                relation.target.sense_id.map(|v| v.get())
            ]);
        }
    }
    Ok(())
}

pub fn source_references_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, source) in entry.sources.iter().enumerate() {
        rows.push(source_row(id, None, None, index + 1, source)?);
    }
    for (form_index, form) in entry.forms.iter().enumerate() {
        for (index, source) in form.sources.iter().enumerate() {
            rows.push(source_row(
                id,
                None,
                Some(form_index + 1),
                index + 1,
                source,
            )?);
        }
    }
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, source) in sense.sources.iter().enumerate() {
            rows.push(source_row(id, Some(sid), None, index + 1, source)?);
        }
    }
    Ok(())
}

fn hsk3_level_code(level: Hsk3Band) -> String {
    match level {
        Hsk3Band::SevenToNine => "7-9".to_owned(),
        _ => (level as i32).to_string(),
    }
}

pub fn entry_proficiency_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    if let Some(hsk) = &entry.hsk {
        if let Some(level) = hsk.hsk2 {
            rows.push(row![entry.id.get(), "hsk2", (level as i32).to_string()]);
        }
        if let Some(level) = hsk.hsk3 {
            rows.push(row![entry.id.get(), "hsk3", hsk3_level_code(level)]);
        }
    }
    Ok(())
}

pub fn form_proficiency_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for (index, form) in entry.forms.iter().enumerate() {
        if let Some(hsk) = &form.hsk {
            if let Some(level) = hsk.hsk2 {
                rows.push(row![entry.id.get(), index + 1, "hsk2", (level as i32).to_string()]);
            }
            if let Some(level) = hsk.hsk3 {
                rows.push(row![entry.id.get(), index + 1, "hsk3", hsk3_level_code(level)]);
            }
        }
    }
    Ok(())
}
