use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Error, ErrorKind};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use serde_json::Value;
use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS};
use windows_sys::Win32::System::ApplicationInstallationAndServicing::{
    MsiCloseHandle, MsiDatabaseOpenViewW, MsiOpenDatabaseW, MsiRecordGetStringW,
    MsiViewExecute, MsiViewFetch,
};
use xmltree::Element;

use super::MsiProfile;
use crate::error::Result;

struct Handle(u32);

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { MsiCloseHandle(self.0) };
    }
}

fn check(status: u32) -> Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(Error::from_raw_os_error(status as i32).into())
    }
}

fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(Error::new(ErrorKind::InvalidData, message.into()).into())
    }
}

impl Handle {
    fn open(path: &Path) -> Result<Self> {
        let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut handle = 0;
        check(unsafe { MsiOpenDatabaseW(path.as_ptr(), null(), &mut handle) })?;
        Ok(Self(handle))
    }

    fn string(&self, column: u32) -> Result<String> {
        let mut length = 0;
        let status = unsafe { MsiRecordGetStringW(self.0, column, null_mut(), &mut length) };
        if status != ERROR_MORE_DATA {
            check(status)?;
        }
        length += 1;
        let mut buffer = vec![0; length as usize];
        check(unsafe { MsiRecordGetStringW(self.0, column, buffer.as_mut_ptr(), &mut length) })?;
        Ok(String::from_utf16(&buffer[..length as usize])?)
    }

    fn rows(&self, query: &str, columns: u32) -> Result<Vec<Vec<String>>> {
        let query: Vec<u16> = query.encode_utf16().chain([0]).collect();
        let mut view = 0;
        check(unsafe { MsiDatabaseOpenViewW(self.0, query.as_ptr(), &mut view) })?;
        let view = Self(view);
        check(unsafe { MsiViewExecute(view.0, 0) })?;
        let mut rows = Vec::new();
        loop {
            let mut record = 0;
            let status = unsafe { MsiViewFetch(view.0, &mut record) };
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            check(status)?;
            let record = Self(record);
            rows.push((1..=columns).map(|column| record.string(column)).collect::<Result<_>>()?);
        }
        Ok(rows)
    }
}

fn long_name(name: &str) -> &str {
    name.rsplit('|').next().unwrap_or(name)
}

pub fn verify(root: &Path, path: &Path, profile: MsiProfile) -> Result<()> {
    let database = Handle::open(path)?;
    let app = root.join("crates/zipeek-app");
    let config: Value = serde_json::from_reader(File::open(app.join("tauri.conf.json"))?)?;
    let version = config["version"].as_str().ok_or("Missing application version")?;
    let properties: BTreeMap<_, _> = database.rows("SELECT `Property`, `Value` FROM `Property`", 2)?
        .into_iter().map(|row| (row[0].clone(), row[1].clone())).collect();
    for (key, expected) in [
        ("ProductName", "Zipeek"),
        ("Manufacturer", "jozef"),
        ("UpgradeCode", "{C6D95E5B-571B-5055-A1A4-690EE59887CB}"),
        ("ARPPRODUCTICON", "ProductIcon"),
        ("ProductVersion", version),
    ] {
        require(properties.get(key).is_some_and(|value| value.eq_ignore_ascii_case(expected)), format!("Unexpected MSI {key}"))?;
    }
    let components: BTreeMap<_, _> = database.rows("SELECT `Component`, `Directory_` FROM `Component`", 2)?
        .into_iter().map(|row| (row[0].clone(), row[1].clone())).collect();
    let mut files = BTreeMap::<String, Vec<String>>::new();
    for row in database.rows("SELECT `FileName`, `Component_` FROM `File`", 2)? {
        files.entry(long_name(&row[0]).to_ascii_lowercase()).or_default()
            .push(components.get(&row[1]).cloned().unwrap_or_default());
    }
    for name in ["zipeek-app.exe", "duckdb.dll", "hanzi.duckdb", "fts.duckdb_extension"] {
        require(files.get(name).is_some_and(|dirs| dirs.len() == 1 && !dirs[0].is_empty()), format!("Expected exactly one MSI resource in a valid component directory: {name}"))?;
    }
    for name in ["zipeek-ai-server.exe", "zipeek-image-server.exe", "zipeek-tts-stt.exe"] {
        match profile {
            MsiProfile::Standard => require(!files.contains_key(name), format!("Unexpected service in standard MSI: {name}"))?,
            MsiProfile::WithServices => require(files.get(name) == files.get("zipeek-app.exe"), format!("Bundled service must be installed beside Zipeek: {name}"))?,
        }
    }
    let shortcuts = database.rows("SELECT `Name` FROM `Shortcut`", 1)?;
    require(shortcuts.iter().any(|row| long_name(&row[0]).eq_ignore_ascii_case("Zipeek")), "Missing branded application shortcut")?;
    let binaries = database.rows("SELECT `Name` FROM `Binary`", 1)?;
    for name in ["WixUI_Bmp_Banner", "WixUI_Bmp_Dialog"] {
        require(binaries.iter().any(|row| row[0].eq_ignore_ascii_case(name)), format!("Missing wizard bitmap: {name}"))?;
    }
    let locale = Element::parse(File::open(app.join("installer/en-US.wxl"))?)?;
    let controls: BTreeMap<_, _> = database.rows("SELECT `Dialog_`, `Control`, `X`, `Y`, `Width`, `Height`, `Text` FROM `Control`", 7)?
        .into_iter().map(|row| (format!("{}/{}", row[0], row[1]), row)).collect();
    for element in locale.children.iter().filter_map(|node| node.as_element()).filter(|element| element.name == "UI") {
        let dialog = element.attributes.get("Dialog").ok_or("Missing localization Dialog")?;
        let control = element.attributes.get("Control").ok_or("Missing localization Control")?;
        let key = format!("{dialog}/{control}");
        let row = controls.get(&key).ok_or_else(|| format!("Missing localized MSI control: {key}"))?;
        for (index, dimension) in ["X", "Y", "Width", "Height"].iter().enumerate() {
            if let Some(expected) = element.attributes.get(*dimension) {
                require(row[index + 2].parse::<i32>()? == expected.parse::<i32>()?, format!("MSI localization geometry differs for {key} ({dimension})"))?;
            }
        }
    }
    for (key, id) in [
        ("WelcomeDlg/Title", "WelcomeDlgTitle"),
        ("MaintenanceWelcomeDlg/Title", "MaintenanceWelcomeDlgTitle"),
        ("MaintenanceTypeDlg/Title", "MaintenanceTypeDlgTitle"),
        ("InstallDirDlg/Title", "InstallDirDlgTitle"),
        ("VerifyReadyDlg/InstallTitle", "VerifyReadyDlgInstallTitle"),
        ("VerifyReadyDlg/RemoveTitle", "VerifyReadyDlgRemoveTitle"),
        ("ExitDialog/Title", "ExitDialogTitle"),
    ] {
        let title = locale.children.iter().filter_map(|node| node.as_element())
            .find(|element| element.name == "String" && element.attributes.get("Id").is_some_and(|value| value == id))
            .and_then(Element::get_text).ok_or_else(|| format!("Missing localization title: {id}"))?;
        require(controls.get(key).is_some_and(|row| row[6] == title.as_ref()), format!("MSI localized title differs for {key}"))?;
    }
    println!("Verified Zipeek MSI {version} ({profile:?}): identity, resources and localized wizard");
    Ok(())
}
