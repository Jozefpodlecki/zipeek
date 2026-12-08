pub mod catalog;
pub mod error;
pub mod storage;
mod transfer;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use catalog::{ModelPack, ModelSlot};
use error::{DownloadError, Result};
use zipeek_ai_server::local_model::{
    ModelOrigin, ModelResolutionError, ModelResolver, ResolvedModel,
};

#[derive(Clone, Copy, Default, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadPhase {
    #[default]
    Missing,
    Downloading,
    Verifying,
    Installed,
    Cancelled,
    Failed,
}

#[derive(Clone, Default, Serialize)]
pub struct DownloadStatus {
    pub phase: DownloadPhase,
    pub received: u64,
    pub total: u64,
    pub error: Option<String>,
}

#[derive(Serialize)]
pub struct ModelView {
    #[serde(flatten)]
    pub pack: ModelPack,
    pub status: DownloadStatus,
    pub selected: bool,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Selection {
    Managed { id: String },
    External { path: PathBuf },
}

#[derive(Serialize)]
pub struct ModelOverview {
    pub ai_resolution: AiModelResolution,
    pub packs: Vec<ModelView>,
    pub selections: HashMap<ModelSlot, String>,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AiModelResolution {
    Detected { path: PathBuf, origin: ModelOrigin },
    Missing,
    Invalid { message: String },
}

#[derive(Clone)]
pub struct NativeDownloads(Arc<DownloadsInner>);

struct DownloadsInner {
    closing: AtomicBool,
    root: PathBuf,
    packs: Vec<ModelPack>,
    statuses: Mutex<HashMap<String, DownloadStatus>>,
    cancellation: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl NativeDownloads {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let root = app
            .path()
            .app_local_data_dir()
            .map_err(|e| DownloadError::Io(e.to_string()))?;
        fs::create_dir_all(&root)?;
        let root = fs::canonicalize(root)?;
        Ok(Self(Arc::new(DownloadsInner {
            closing: AtomicBool::new(false),
            root,
            packs: catalog::bundled()?,
            statuses: Mutex::new(HashMap::new()),
            cancellation: Mutex::new(HashMap::new()),
        })))
    }

    fn pack(&self, id: &str) -> Result<ModelPack> {
        self.0
            .packs
            .iter()
            .find(|pack| pack.id == id)
            .cloned()
            .ok_or_else(|| DownloadError::Invalid("Unknown model pack".into()))
    }

    fn installed(&self, pack: &ModelPack) -> PathBuf {
        self.0
            .root
            .join("models")
            .join(&pack.id)
            .join(&pack.revision)
    }

    fn read_selections(&self) -> Result<HashMap<ModelSlot, Selection>> {
        let path = self.0.root.join("model-selections.json");
        let Some(size) = storage::regular(&path)? else {
            return Ok(HashMap::new());
        };
        if size > 64 * 1024 {
            return Err(DownloadError::Invalid(
                "Model selections are too large".into(),
            ));
        }
        serde_json::from_slice(&fs::read(path)?).map_err(|error| {
            DownloadError::Invalid(format!("Cannot read model selections: {error}"))
        })
    }

    fn set_status(
        &self,
        id: &str,
        phase: DownloadPhase,
        received: u64,
        total: u64,
        error: Option<String>,
    ) {
        if let Ok(mut statuses) = self.0.statuses.lock() {
            statuses.insert(
                id.to_owned(),
                DownloadStatus {
                    phase,
                    received,
                    total,
                    error,
                },
            );
        }
    }

    fn verify_pack(&self, pack: &ModelPack, cancel: &AtomicBool) -> Result<PathBuf> {
        if !self.installed(pack).is_dir() {
            return Err(DownloadError::Invalid(
                "Download this model before selecting it".into(),
            ));
        }
        let root = storage::directory(
            &self.0.root,
            Path::new("models")
                .join(&pack.id)
                .join(&pack.revision)
                .as_path(),
        )?;
        for file in &pack.files {
            let relative = Path::new(&file.path);
            if let Some(parent) = relative.parent() {
                storage::directory(&root, parent)?;
            }
            transfer::verify(&root.join(relative), file, cancel)?;
        }
        Ok(if pack.entry == "." {
            root
        } else {
            root.join(&pack.entry)
        })
    }

    fn resolve_ai(
        &self,
        selection: Option<&Selection>,
    ) -> std::result::Result<ResolvedModel, DownloadError> {
        let explicit = match selection {
            Some(Selection::Managed { id }) => {
                let pack = self.pack(id)?;
                if pack.slot != ModelSlot::Ai {
                    return Err(DownloadError::Invalid(
                        "Model selection service mismatch".into(),
                    ));
                }
                Some((
                    self.installed(&pack).join(&pack.entry),
                    ModelOrigin::Managed,
                ))
            }
            Some(Selection::External { path }) => Some((path.clone(), ModelOrigin::External)),
            None => None,
        };
        ModelResolver::resolve(explicit).map_err(|error| DownloadError::Invalid(error.to_string()))
    }

    fn ai_overview(&self, selection: Option<&Selection>) -> AiModelResolution {
        if selection.is_none()
            && matches!(
                ModelResolver::resolve(None),
                Err(ModelResolutionError::Missing)
            )
        {
            return AiModelResolution::Missing;
        }
        match self.resolve_ai(selection) {
            Ok(model) => AiModelResolution::Detected {
                path: model.path.into_path(),
                origin: model.origin,
            },
            Err(error) => AiModelResolution::Invalid {
                message: error.to_string(),
            },
        }
    }

    pub fn overview(&self) -> Result<ModelOverview> {
        let selections = self.read_selections()?;
        let mut labels = HashMap::new();
        for (slot, selection) in &selections {
            labels.insert(
                *slot,
                match selection {
                    Selection::Managed { id } => self.pack(id)?.name,
                    Selection::External { path } => path.display().to_string(),
                },
            );
        }
        let statuses = self.0.statuses.lock().map_err(|_| DownloadError::Busy)?;
        let mut packs = Vec::new();
        for pack in &self.0.packs {
            let root = self.installed(pack);
            let mut complete = true;
            for file in &pack.files {
                if storage::regular(&root.join(&file.path))? != Some(file.size) {
                    complete = false;
                }
            }
            let status = statuses
                .get(&pack.id)
                .cloned()
                .unwrap_or_else(|| DownloadStatus {
                    phase: if complete {
                        DownloadPhase::Installed
                    } else {
                        DownloadPhase::Missing
                    },
                    total: pack.total(),
                    received: if complete { pack.total() } else { 0 },
                    error: None,
                });
            packs.push(ModelView {
                pack: pack.clone(), status,
                selected: matches!(selections.get(&pack.slot), Some(Selection::Managed { id }) if id == &pack.id),
            });
        }
        Ok(ModelOverview {
            ai_resolution: self.ai_overview(selections.get(&ModelSlot::Ai)),
            packs,
            selections: labels,
        })
    }

    fn run(&self, pack: &ModelPack, cancel: &AtomicBool) -> Result<()> {
        let _lock = storage::lock(&self.0.root)?;
        if self.installed(pack).exists() {
            match self.verify_pack(pack, cancel) {
                Ok(_) => return Ok(()),
                Err(DownloadError::Cancelled) => return Err(DownloadError::Cancelled),
                Err(_) => {}
            }
        }
        let relative = Path::new("model-downloads")
            .join(&pack.id)
            .join(&pack.revision);
        let staging = storage::directory(&self.0.root, &relative)?;
        let available = fs2::available_space(&staging)?;
        let mut existing = 0u64;
        for file in &pack.files {
            existing = existing.saturating_add(
                storage::regular(&staging.join(&file.path))?
                    .unwrap_or(0)
                    .min(file.size),
            );
        }
        if available
            < pack
                .total()
                .saturating_sub(existing)
                .saturating_add(64 * 1024 * 1024)
        {
            return Err(DownloadError::Invalid(
                "Not enough free disk space for this model".into(),
            ));
        }
        let client = transfer::client()?;
        let mut completed = 0;
        for file in &pack.files {
            if let Some(parent) = Path::new(&file.path).parent() {
                storage::directory(&staging, parent)?;
            }
            transfer::download(
                &client,
                file,
                &staging.join(&file.path),
                cancel,
                |received| {
                    self.set_status(
                        &pack.id,
                        DownloadPhase::Downloading,
                        completed + received,
                        pack.total(),
                        None,
                    );
                },
            )?;
            completed += file.size;
        }
        self.set_status(
            &pack.id,
            DownloadPhase::Verifying,
            completed,
            pack.total(),
            None,
        );
        for file in &pack.files {
            transfer::verify(&staging.join(&file.path), file, cancel)?;
        }
        let parent =
            storage::directory(&self.0.root, Path::new("models").join(&pack.id).as_path())?;
        publish(&staging, &parent, &pack.revision)?;
        Ok(())
    }

    pub fn start(&self, id: &str) -> Result<()> {
        if self.0.closing.load(Ordering::Acquire) {
            return Err(DownloadError::Invalid("Zipeek is closing".into()));
        }
        let pack = self.pack(id)?;
        let cancel = Arc::new(AtomicBool::new(false));
        let mut pending = self
            .0
            .cancellation
            .lock()
            .map_err(|_| DownloadError::Busy)?;
        if self.0.closing.load(Ordering::Acquire) {
            return Err(DownloadError::Invalid("Zipeek is closing".into()));
        }
        if !pending.is_empty() {
            return Err(DownloadError::Busy);
        }
        pending.insert(id.to_owned(), cancel.clone());
        drop(pending);
        self.set_status(id, DownloadPhase::Downloading, 0, pack.total(), None);
        let downloads = self.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let result = downloads.run(&pack, &cancel);
            let (phase, error) = match result {
                Ok(()) => (DownloadPhase::Installed, None),
                Err(DownloadError::Cancelled) => (DownloadPhase::Cancelled, None),
                Err(error) => (DownloadPhase::Failed, Some(error.to_string())),
            };
            let received = downloads
                .0
                .statuses
                .lock()
                .ok()
                .and_then(|s| s.get(&pack.id).map(|s| s.received))
                .unwrap_or(0);
            downloads.set_status(
                &pack.id,
                phase,
                if phase == DownloadPhase::Installed {
                    pack.total()
                } else {
                    received
                },
                pack.total(),
                error,
            );
            if let Ok(mut pending) = downloads.0.cancellation.lock() {
                pending.remove(&pack.id);
            }
        });
        Ok(())
    }

    pub fn cancel(&self, id: &str) -> Result<()> {
        self.pack(id)?;
        let pending = self
            .0
            .cancellation
            .lock()
            .map_err(|_| DownloadError::Busy)?;
        if let Some(cancel) = pending.get(id) {
            cancel.store(true, Ordering::Release);
        }
        Ok(())
    }

    fn save_selection(&self, slot: ModelSlot, selection: Selection) -> Result<()> {
        let mut selections = self.read_selections()?;
        selections.insert(slot, selection);
        let path = self.0.root.join("model-selections.json");
        let temporary = self.0.root.join("model-selections.pending");
        storage::regular(&temporary)?;
        fs::write(
            &temporary,
            serde_json::to_vec(&selections).map_err(|e| DownloadError::Invalid(e.to_string()))?,
        )?;
        fs::OpenOptions::new()
            .write(true)
            .open(&temporary)?
            .sync_all()?;
        storage::regular(&path)?;
        fs::rename(&temporary, &path)?;
        Ok(())
    }

    pub fn select(&self, id: &str) -> Result<()> {
        let _lock = storage::lock(&self.0.root)?;
        let pack = self.pack(id)?;
        self.verify_pack(&pack, &AtomicBool::new(false))?;
        self.save_selection(pack.slot, Selection::Managed { id: pack.id })
    }

    pub fn external(&self, slot: ModelSlot, path: PathBuf) -> Result<()> {
        let _lock = storage::lock(&self.0.root)?;
        validate_external(slot, &path)?;
        self.save_selection(slot, Selection::External { path })
    }

    pub fn environment(&self, service: &str) -> Result<HashMap<String, PathBuf>> {
        let _lock = storage::lock(&self.0.root)?;
        let mut result = HashMap::new();
        for (slot, selection) in self.read_selections()? {
            if slot.service() != service {
                continue;
            }
            let path = match selection {
                Selection::Managed { id } => {
                    let pack = self.pack(&id)?;
                    if pack.slot != slot {
                        return Err(DownloadError::Invalid(
                            "Model selection service mismatch".into(),
                        ));
                    }
                    self.verify_pack(&pack, &AtomicBool::new(false))?
                }
                Selection::External { path } => {
                    validate_external(slot, &path)?;
                    path
                }
            };
            result.insert(slot.variable().to_owned(), path);
        }
        if service == "ai" {
            let selections = self.read_selections()?;
            let resolved = self.resolve_ai(selections.get(&ModelSlot::Ai))?;
            result.insert(
                ModelSlot::Ai.variable().to_owned(),
                resolved.path.into_path(),
            );
        }
        Ok(result)
    }

    pub fn cancel_all(&self) {
        self.0.closing.store(true, Ordering::Release);
        if let Ok(pending) = self.0.cancellation.lock() {
            for cancel in pending.values() {
                cancel.store(true, Ordering::Release);
            }
        }
    }

    pub fn reset_preferences(&self) -> Result<fs::File> {
        let operation = storage::lock(&self.0.root)?;
        for name in ["model-selections.json", "model-selections.pending"] {
            let path = self.0.root.join(name);
            if storage::regular(&path)?.is_some() {
                fs::remove_file(path)?;
            }
        }
        Ok(operation)
    }
}

fn publish(staging: &Path, parent: &Path, revision: &str) -> Result<()> {
    let destination = parent.join(revision);
    let previous = parent.join(format!("{revision}-replaced"));
    if previous.exists() {
        return Err(DownloadError::Invalid(
            "A previous model repair needs review before replacing this pack".into(),
        ));
    }
    let replacing = destination.exists();
    if replacing {
        fs::rename(&destination, &previous)?;
    }
    if let Err(error) = fs::rename(staging, &destination) {
        if replacing {
            fs::rename(&previous, &destination)?;
        }
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;

fn validate_external(slot: ModelSlot, path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(DownloadError::Invalid(
            "Select an absolute model path".into(),
        ));
    }
    match slot {
        ModelSlot::Image => {
            for relative in [
                "base/unet/diffusion_pytorch_model.fp16.safetensors",
                "base/text_encoder/model.fp16.safetensors",
                "base/text_encoder_2/model.fp16.safetensors",
                "vae/diffusion_pytorch_model.safetensors",
                "clip/tokenizer.json",
                "clip2/tokenizer.json",
            ] {
                if storage::regular(&path.join(relative))?.unwrap_or(0) == 0 {
                    return Err(DownloadError::Invalid(format!(
                        "Image model is missing {relative}"
                    )));
                }
            }
        }
        ModelSlot::Ai => {
            if storage::regular(path)?.is_none() {
                return Err(DownloadError::Invalid("Select a GGUF model file".into()));
            }
            zipeek_ai_server::local_model::ModelPath::new(path.to_owned())
                .map_err(|error| DownloadError::Invalid(error.to_string()))?;
        }
        ModelSlot::Tts | ModelSlot::Stt => {
            if path.file_name().and_then(|s| s.to_str()) != Some("model.safetensors")
                || storage::regular(path)?.unwrap_or(0) == 0
            {
                return Err(DownloadError::Invalid(
                    "Select the model.safetensors checkpoint".into(),
                ));
            }
            let parent = path
                .parent()
                .ok_or_else(|| DownloadError::Invalid("Model directory missing".into()))?;
            for name in [
                "config.json",
                "generation_config.json",
                "preprocessor_config.json",
                "vocab.json",
                "merges.txt",
            ] {
                if storage::regular(&parent.join(name))?.unwrap_or(0) == 0 {
                    return Err(DownloadError::Invalid(format!(
                        "Speech model is missing {name}"
                    )));
                }
            }
            if slot == ModelSlot::Tts {
                for name in [
                    "tokenizer_config.json",
                    "speech_tokenizer/config.json",
                    "speech_tokenizer/model.safetensors",
                    "speech_tokenizer/preprocessor_config.json",
                ] {
                    if storage::regular(&parent.join(name))?.unwrap_or(0) == 0 {
                        return Err(DownloadError::Invalid(format!(
                            "Speech model is missing {name}"
                        )));
                    }
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn model_overview(downloads: State<'_, NativeDownloads>) -> Result<ModelOverview> {
    let downloads = downloads.inner().clone();
    tauri::async_runtime::spawn_blocking(move || downloads.overview())
        .await
        .map_err(|e| DownloadError::Io(e.to_string()))?
}

#[tauri::command]
pub fn model_download(id: String, downloads: State<'_, NativeDownloads>) -> Result<()> {
    downloads.start(&id)
}

#[tauri::command]
pub fn model_cancel(id: String, downloads: State<'_, NativeDownloads>) -> Result<()> {
    downloads.cancel(&id)
}

#[tauri::command]
pub async fn model_select(id: String, downloads: State<'_, NativeDownloads>) -> Result<()> {
    let downloads = downloads.inner().clone();
    tauri::async_runtime::spawn_blocking(move || downloads.select(&id))
        .await
        .map_err(|e| DownloadError::Io(e.to_string()))?
}

#[tauri::command]
pub async fn model_choose_existing(
    slot: ModelSlot,
    downloads: State<'_, NativeDownloads>,
) -> Result<()> {
    let downloads = downloads.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = rfd::FileDialog::new().set_title("Choose existing local model");
        let path = match slot {
            ModelSlot::Image => dialog.pick_folder(),
            ModelSlot::Ai => dialog.add_filter("GGUF model", &["gguf"]).pick_file(),
            _ => dialog
                .add_filter("Safetensors model", &["safetensors"])
                .pick_file(),
        };
        if let Some(path) = path {
            downloads.external(slot, path)?;
        }
        Ok(())
    })
    .await
    .map_err(|e| DownloadError::Io(e.to_string()))?
}

#[tauri::command]
pub async fn reveal_ai_model(downloads: State<'_, NativeDownloads>) -> Result<()> {
    let downloads = downloads.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let selections = downloads.read_selections()?;
        let model = downloads.resolve_ai(selections.get(&ModelSlot::Ai))?;
        let path = model.path.as_path();
        use std::process::Command;
        #[cfg(target_os = "windows")]
        let result = Command::new("explorer.exe")
            .arg("/select,")
            .arg(path)
            .spawn();
        #[cfg(target_os = "macos")]
        let result = Command::new("open").arg("-R").arg(path).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let result = Command::new("xdg-open")
            .arg(
                path.parent()
                    .ok_or_else(|| DownloadError::Invalid("Model directory unavailable".into()))?,
            )
            .spawn();
        result
            .map(|_| ())
            .map_err(|error| DownloadError::Io(error.to_string()))
    })
    .await
    .map_err(|error| DownloadError::Io(error.to_string()))?
}
