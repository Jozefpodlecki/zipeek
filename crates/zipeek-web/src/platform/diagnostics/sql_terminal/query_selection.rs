use web_sys::HtmlTextAreaElement;

pub fn selected_statement(input: &HtmlTextAreaElement, draft: &str) -> Result<String, String> {
    if input.value() != draft {
        return Err("The SQL draft has changed; execute it again".to_owned());
    }
    let start = input
        .selection_start()
        .map_err(|_| "Cannot read SQL selection")?;
    let end = input
        .selection_end()
        .map_err(|_| "Cannot read SQL selection")?;
    match (start, end) {
        (Some(start), Some(end)) if start < end => {
            let units: Vec<u16> = draft.encode_utf16().collect();
            let range = units
                .get(start as usize..end as usize)
                .ok_or("SQL selection is outside the draft")?;
            String::from_utf16(range).map_err(|_| "SQL selection splits a character".to_owned())
        }
        (Some(_), Some(_)) | (None, None) => Ok(draft.to_owned()),
        _ => Err("Cannot read SQL selection".to_owned()),
    }
}
