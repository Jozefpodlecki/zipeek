use std::{
    env, fs,
    fs::OpenOptions,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::id,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use zipeek_db::resource_settings::*;

static NEXT_SAVE: AtomicU64 = AtomicU64::new(0);

pub struct ResourceSettingsStore {
    path: PathBuf,
    status: Mutex<DatabaseResourceStatus>,
}

impl ResourceSettingsStore {
    pub fn open(root: &Path) -> Result<Self, String> {
        let path = root.join("database-resources.json");
        let android = cfg!(target_os = "android");
        let defaults = DatabaseResourceSettings::defaults(android);
        let limits = ResourcePreferenceLimits::for_platform(android);
        let (saved, recovery_required) = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<DatabaseResourceSettings>(&bytes)
                .map_err(|error| error.to_string())
                .and_then(|settings| {
                    limits.validate(settings)?;
                    Ok(settings)
                }) {
                Ok(settings) => (settings, false),
                Err(error) => {
                    eprintln!(
                        "WARN Invalid database resource preferences; using platform defaults: {error}"
                    );
                    (defaults, true)
                }
            },
            Err(error) if error.kind() == ErrorKind::NotFound => (defaults, false),
            Err(error) => return Err(format!("Read database resource settings: {error}")),
        };
        let (startup, environment_overrides) = resolve_environment(saved)?;
        Ok(Self {
            path,
            status: Mutex::new(DatabaseResourceStatus {
                saved,
                startup,
                defaults,
                limits,
                environment_overrides,
                recovery_required,
            }),
        })
    }

    pub fn status(&self) -> Result<DatabaseResourceStatus, String> {
        self.status
            .lock()
            .map(|status| *status)
            .map_err(|_| "Database resource settings lock unavailable".into())
    }

    pub fn restore_defaults(&self) -> Result<DatabaseResourceStatus, String> {
        self.save(self.status()?.defaults)
    }

    pub fn save(
        &self,
        settings: DatabaseResourceSettings,
    ) -> Result<DatabaseResourceStatus, String> {
        let mut status = self
            .status
            .lock()
            .map_err(|_| "Database resource settings lock unavailable")?;
        status.limits.validate(settings)?;
        let parent = self
            .path
            .parent()
            .ok_or("Database resource settings path has no parent")?;
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();
        let sequence = NEXT_SAVE.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(
            "database-resources.{}-{timestamp}-{sequence}.tmp",
            id()
        ));
        let bytes = serde_json::to_vec_pretty(&settings).map_err(|error| error.to_string())?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| error.to_string())?;
        let written = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        if let Err(error) = written {
            let _ = fs::remove_file(&temporary);
            return Err(error.to_string());
        }
        if let Err(error) = fs::rename(&temporary, &self.path) {
            let _ = fs::remove_file(&temporary);
            return Err(error.to_string());
        }
        status.saved = settings;
        status.recovery_required = false;
        Ok(*status)
    }
}

fn override_number(name: &str) -> Result<Option<u32>, String> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .map(Some)
            .map_err(|_| format!("Invalid {name}")),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("Invalid {name}: {error}")),
    }
}

fn override_flag(name: &str) -> Result<Option<bool>, String> {
    match env::var(name) {
        Ok(value) if value == "1" => Ok(Some(true)),
        Ok(value) if value == "0" => Ok(Some(false)),
        Ok(_) => Err(format!("Invalid {name}: expected 0 or 1")),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("Invalid {name}: {error}")),
    }
}

fn resolve_environment(
    mut settings: DatabaseResourceSettings,
) -> Result<(DatabaseResourceSettings, bool), String> {
    let memory = override_number("ZIPEEK_DUCKDB_MEMORY_MIB")?;
    let spill = override_number("ZIPEEK_DUCKDB_SPILL_MIB")?;
    let threads = override_number("ZIPEEK_DUCKDB_THREADS")?;
    let profile = override_flag("ZIPEEK_DUCKDB_QUERY_PROFILE")?;
    let trace = override_flag("ZIPEEK_DUCKDB_QUERY_TRACE")?;
    let plan_mode = match env::var("ZIPEEK_DUCKDB_SEARCH_PLAN_MODE") {
        Ok(value) => Some(
            SearchPlanMode::parse(&value)
                .map_err(|error| format!("Invalid ZIPEEK_DUCKDB_SEARCH_PLAN_MODE: {error}"))?,
        ),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(format!("Invalid ZIPEEK_DUCKDB_SEARCH_PLAN_MODE: {error}")),
    };
    for budget in [&mut settings.dictionary, &mut settings.personal] {
        budget.memory_mib = memory.unwrap_or(budget.memory_mib);
        budget.spill_mib = spill.unwrap_or(budget.spill_mib);
        budget.threads = threads.unwrap_or(budget.threads);
    }
    settings.profile = profile.unwrap_or(settings.profile);
    settings.trace = trace.unwrap_or(settings.trace);
    settings.search_plan_mode = plan_mode.unwrap_or(settings.search_plan_mode);
    settings.validate()?;
    Ok((
        settings,
        memory.is_some()
            || spill.is_some()
            || threads.is_some()
            || profile.is_some()
            || trace.is_some()
            || plan_mode.is_some(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sequence = NEXT_SAVE.fetch_add(1, Ordering::Relaxed);
        env::temp_dir().join(format!(
            "zipeek-resource-settings-{}-{timestamp}-{sequence}",
            id()
        ))
    }

    #[test]
    fn saved_preferences_do_not_mutate_the_startup_snapshot() {
        let root = fixture();
        let store = ResourceSettingsStore::open(&root).unwrap();
        let original = store.status().unwrap();
        let mut settings = original.saved;
        settings.dictionary.memory_mib = 512;
        settings.profile = true;
        settings.search_plan_mode = SearchPlanMode::ExplainOnly;
        let status = store.save(settings).unwrap();
        assert_eq!(status.saved, settings);
        assert_eq!(status.startup, original.startup);
        assert_eq!(
            ResourceSettingsStore::open(&root)
                .unwrap()
                .status()
                .unwrap()
                .saved,
            settings
        );
        let reset = store.restore_defaults().unwrap();
        assert_eq!(reset.saved, original.defaults);
        assert_eq!(reset.startup, original.startup);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_preferences_can_be_repaired_without_erasing_database_files() {
        let root = fixture();
        fs::create_dir_all(&root).unwrap();
        let path = root.join("database-resources.json");
        let personal = root.join("zipeek-personal.duckdb");
        fs::write(&path, b"invalid json").unwrap();
        fs::write(&personal, b"personal fixture").unwrap();
        let store = ResourceSettingsStore::open(&root).unwrap();
        let status = store.status().unwrap();
        assert!(status.recovery_required);
        assert_eq!(status.saved, status.defaults);
        assert_eq!(fs::read(&path).unwrap(), b"invalid json");
        assert!(!store.restore_defaults().unwrap().recovery_required);
        assert_eq!(fs::read(personal).unwrap(), b"personal fixture");
        fs::remove_dir_all(root).unwrap();
    }
}
