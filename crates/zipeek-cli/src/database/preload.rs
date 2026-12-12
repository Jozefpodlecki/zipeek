use super::manifest::{ValidatedBundle, installed_database_name, validate};
use crate::cli;
use crate::error::Result;
use std::path::Path;

pub fn update_html(html: &str, dictionary_asset: &str) -> Result<String> {
    if !installed_database_name(dictionary_asset) {
        return Err("Invalid dictionary preload filename".into());
    }
    let manifest_marker = "id=\"dictionary-manifest-preload\"";
    let marker = "id=\"dictionary-preload\"";
    for (id, href) in [
        (manifest_marker, "href=\"hanzi.manifest.json\""),
        (marker, "href=\"\""),
    ] {
        if html.matches(id).count() != 1 {
            return Err(format!("Expected one {id} link in index.html").into());
        }
        let start = html.find(id).unwrap();
        let tag_start = html[..start].rfind('<').ok_or("Missing preload link")?;
        let end = start + html[start..].find('>').ok_or("Unterminated preload link")?;
        let link = &html[tag_start..end];
        if !link.starts_with("<link")
            || !link.contains("rel=\"preload\"")
            || !link.contains("as=\"fetch\"")
            || !link.contains(href)
        {
            return Err(format!("Invalid {id} link in index.html").into());
        }
    }
    let start = html.find(marker).unwrap();
    let tag_start = html[..start].rfind('<').unwrap();
    let end = start + html[start..].find('>').unwrap();
    let href = tag_start + html[tag_start..end].find("href=\"\"").unwrap();
    let mut updated = html.to_owned();
    updated.replace_range(
        href..href + "href=\"\"".len(),
        &format!("href=\"{dictionary_asset}\""),
    );
    Ok(updated)
}

pub fn installed_web_asset(root: &Path) -> Result<String> {
    let bundle = root.join(cli::STATIC_ROOT);
    let ValidatedBundle {
        database,
        compressed,
        ..
    } = validate(root, &bundle, false)?;
    Ok(compressed.unwrap_or(database))
}
