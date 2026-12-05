use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
};

use serde_json::Value;

use super::{
    fingerprint::digest,
    inputs::{check_version, license, web_root},
    prepare::publish,
};
use crate::error::Result;

struct FontPackage {
    package: &'static str,
    directory: &'static str,
    styles: &'static [&'static str],
}

const FONTS: [FontPackage; 5] = [
    FontPackage {
        package: "@fontsource-variable/inter",
        directory: "inter",
        styles: &["index.css"],
    },
    FontPackage {
        package: "@fontsource-variable/roboto",
        directory: "roboto",
        styles: &["index.css", "wght-italic.css"],
    },
    FontPackage {
        package: "@fontsource-variable/oswald",
        directory: "oswald",
        styles: &["index.css"],
    },
    FontPackage {
        package: "@fontsource/cormorant-garamond",
        directory: "cormorant-garamond",
        styles: &["600.css"],
    },
    FontPackage {
        package: "@fontsource/ma-shan-zheng",
        directory: "ma-shan-zheng",
        styles: &["index.css"],
    },
];

fn source_files(web: &Path) -> Result<BTreeMap<PathBuf, PathBuf>> {
    let manifest: Value = serde_json::from_slice(&fs::read(web.join("package.json"))?)?;
    let mut files = BTreeMap::new();
    for font in &FONTS {
        let source = web.join("node_modules").join(font.package);
        let version = manifest["dependencies"][font.package]
            .as_str()
            .ok_or_else(|| format!("Missing pinned font dependency {}", font.package))?;
        check_version(&source, version)?;
        let destination = Path::new(font.directory);
        files.insert(destination.join("LICENSE"), license(&source, None)?);
        for &style in font.styles {
            let path = source.join(style);
            let css = fs::read_to_string(&path)?;
            files.insert(destination.join(style), path);
            let mut font_count = 0;
            for fragment in css.split("url(").skip(1) {
                let (url, _) = fragment
                    .split_once(')')
                    .ok_or("Invalid font stylesheet URL")?;
                let relative = url.trim().trim_matches(['\'', '"']);
                let filename = relative
                    .strip_prefix("./files/")
                    .or_else(|| relative.strip_prefix("files/"))
                    .ok_or_else(|| format!("Unexpected external font URL: {relative}"))?;
                let file = Path::new(filename);
                if !matches!(file.components().next(), Some(Component::Normal(_)))
                    || file.components().count() != 1
                    || filename.contains('/')
                    || filename.contains('\\')
                    || filename.contains(':')
                    || !matches!(
                        file.extension().and_then(|value| value.to_str()),
                        Some("woff" | "woff2")
                    )
                {
                    return Err(format!("Invalid font asset: {relative}").into());
                }
                let input = source.join("files").join(file);
                if !input.is_file() {
                    return Err(format!(
                        "Missing font file {}; run cargo make setup",
                        input.display()
                    )
                    .into());
                }
                files.insert(destination.join("files").join(file), input);
                font_count += 1;
            }
            if font_count == 0 {
                return Err(format!("No font assets referenced by {}", style).into());
            }
        }
    }
    Ok(files)
}

fn current(output: &Path, sources: &BTreeMap<PathBuf, PathBuf>) -> Result<()> {
    for (relative, source) in sources {
        let target = output.join(relative);
        if !target.is_file() || digest(&target)? != digest(source)? {
            return Err(format!(
                "Missing or stale font asset {}; run cargo make prepare-assets",
                target.display()
            )
            .into());
        }
    }
    Ok(())
}

pub fn verify(root: &Path) -> Result<()> {
    let web = web_root(root);
    current(&web.join("static/vendor/fonts"), &source_files(&web)?)
}

pub fn prepare(root: &Path) -> Result<()> {
    let web = web_root(root);
    let output = web.join("static/vendor/fonts");
    let sources = source_files(&web)?;
    if current(&output, &sources).is_ok() {
        println!("Font assets already current");
        return Ok(());
    }
    let stage = output.with_extension("zipeek-staging");
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    let result = (|| -> Result<()> {
        for (relative, source) in &sources {
            let target = stage.join(relative);
            fs::create_dir_all(target.parent().ok_or("Missing font asset directory")?)?;
            fs::copy(source, target)?;
        }
        current(&stage, &sources)?;
        publish(&stage, &output)
    })();
    if result.is_err() && stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    result?;
    println!("Prepared local font assets");
    Ok(())
}
