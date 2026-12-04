use std::{fs, path::Path};

#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldState {
    Start,
    Unquoted,
    Quoted,
    Closed,
}

pub fn read(path: &Path, header: &[&str]) -> Vec<Vec<String>> {
    println!("cargo:rerun-if-changed={}", path.display());
    let text =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut rows = parse(&text)
        .unwrap_or_else(|reason| panic!("{}: {reason}", path.display()))
        .into_iter();
    let columns = rows.next().expect("CSV requires a header");
    assert!(
        columns
            .iter()
            .map(String::as_str)
            .eq(header.iter().copied()),
        "Unexpected CSV header: {}",
        path.display()
    );
    rows.inspect(|row| {
        assert_eq!(
            row.len(),
            header.len(),
            "Incorrect column count: {}",
            path.display()
        );
    })
    .collect()
}

fn parse(text: &str) -> Result<Vec<Vec<String>>, &'static str> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut state = FieldState::Start;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if state == FieldState::Quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    state = FieldState::Closed;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if state == FieldState::Start => state = FieldState::Quoted,
            ',' => {
                row.push(std::mem::take(&mut field));
                state = FieldState::Start;
            }
            '\n' | '\r' => {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                state = FieldState::Start;
            }
            '"' => return Err("Unexpected quote in CSV field"),
            _ if state == FieldState::Closed => return Err("Unexpected text after closing quote"),
            _ => {
                field.push(ch);
                state = FieldState::Unquoted;
            }
        }
    }
    if state == FieldState::Quoted {
        return Err("Unterminated quoted CSV field");
    }
    if !row.is_empty() || state != FieldState::Start {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}
