use crate::cli;
use crate::database;
use crate::error::Result as ErrorResult;
use std::{fs, path::Path};

pub fn web_frontend(root: &Path) -> ErrorResult<()> {
    let web = root.join(cli::WEB_ROOT);
    let source = fs::read_to_string(web.join("index.html"))?;
    let asset = database::installed_web_asset(root)?;
    let html = database::update_html(&source, &asset)?;
    fs::write(web.join("index.web.html"), html)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::cli;

    use super::*;
    use std::{
        env::temp_dir,
        fs::{read_to_string, remove_dir_all},
        process::id,
        time::{SystemTime, UNIX_EPOCH},
    };
    #[test]
    fn web_entry_requires_installed_manifest() {
        let directory = temp_dir().join(format!(
            "zipeek-web-entry-{}-{}",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let web = directory.join(cli::WEB_ROOT);
        fs::create_dir_all(&web).unwrap();
        let template = web.join("index.html");
        fs::write(&template, "template").unwrap();
        assert!(web_frontend(&directory).is_err());
        assert!(!web.join("index.web.html").exists());
        assert_eq!(read_to_string(&template).unwrap(), "template");
        remove_dir_all(directory).unwrap();
    }
}
