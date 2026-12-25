use std::collections::HashSet;
use std::process::id as process_id;
use super::*;
use std::env;
use std::sync::atomic::AtomicU64;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn downloads() -> NativeDownloads {
    let root = env::temp_dir().join(format!(
        "zipeek-models-{}-{}",
        process_id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    NativeDownloads(Arc::new(DownloadsInner {
        closing: AtomicBool::new(false),
        root,
        packs: catalog::bundled().unwrap(),
        statuses: Mutex::new(HashMap::new()),
        cancellation: Mutex::new(HashMap::new()),
        model_access: Arc::default(),
    }))
}

#[test]
fn bundled_packs_are_pinned_complete_and_distinct() {
    let packs = catalog::bundled().unwrap();
    assert_eq!(packs.len(), 4);
    assert_eq!(
        packs
            .iter()
            .map(|p| p.slot)
            .collect::<HashSet<_>>()
            .len(),
        4
    );
    let stt = packs.iter().find(|p| p.slot == ModelSlot::Stt).unwrap();
    assert!(stt.files.iter().any(|f| f.path == "merges.txt"));
    let tts = packs.iter().find(|p| p.slot == ModelSlot::Tts).unwrap();
    assert!(
        tts.files
            .iter()
            .any(|f| f.path == "speech_tokenizer/model.safetensors")
    );
    let image = packs.iter().find(|p| p.slot == ModelSlot::Image).unwrap();
    for file in [
        "clip/tokenizer.json",
        "clip2/tokenizer.json",
        "vae/diffusion_pytorch_model.safetensors",
    ] {
        assert!(image.files.iter().any(|f| f.path == file));
    }
}

#[test]
fn catalogue_rejects_unsafe_paths_mutable_revisions_and_duplicate_destinations() {
    for path in [
        "../model",
        "C:/model",
        "/model",
        "dir\\model",
        "dir/../model",
        "CON",
        "NUL.txt",
        "model.",
        "dir//model",
        ".hidden/model",
    ] {
        assert!(catalog::relative_path(path).is_err(), "{path}");
    }
    let pack = catalog::bundled().unwrap().remove(0);
    let mut invalid = pack.clone();
    invalid.files[0].url = "https://huggingface.co/user/model/resolve/main/model.gguf".into();
    assert!(invalid.validate().is_err());
    invalid = pack.clone();
    invalid.files.push(invalid.files[0].clone());
    assert!(invalid.validate().is_err());
    for url in [
        "http://example.com/model",
        "https://user:secret@example.com/model",
        "file:///model",
    ] {
        assert!(catalog::https_url(url).is_err());
    }
}

#[test]
fn operation_lock_excludes_other_instances_and_releases_on_drop() {
    let models = downloads();
    let lock = storage::lock(&models.0.root).unwrap();
    assert!(matches!(
        storage::lock(&models.0.root),
        Err(DownloadError::Busy)
    ));
    drop(lock);
    drop(storage::lock(&models.0.root).unwrap());
    fs::remove_dir_all(&models.0.root).unwrap();
}

#[test]
fn missing_pack_cannot_be_selected_and_does_not_create_an_installation() {
    let models = downloads();
    let pack = models.0.packs[0].clone();
    assert!(models.select(&pack.id).is_err());
    assert!(!models.installed(&pack).exists());
    assert!(models.read_selections().unwrap().is_empty());
    fs::remove_dir_all(&models.0.root).unwrap();
}

#[test]
fn selections_replace_atomically_and_keep_other_service_choices() {
    let models = downloads();
    models
        .save_selection(
            ModelSlot::Ai,
            Selection::External {
                path: PathBuf::from("C:/first.gguf"),
            },
        )
        .unwrap();
    models
        .save_selection(
            ModelSlot::Stt,
            Selection::External {
                path: PathBuf::from("C:/speech/model.safetensors"),
            },
        )
        .unwrap();
    models
        .save_selection(
            ModelSlot::Ai,
            Selection::External {
                path: PathBuf::from("C:/second.gguf"),
            },
        )
        .unwrap();
    let selections = models.read_selections().unwrap();
    assert_eq!(selections.len(), 2);
    assert!(
        matches!(selections.get(&ModelSlot::Ai), Some(Selection::External { path }) if path == Path::new("C:/second.gguf"))
    );
    assert!(!models.0.root.join("model-selections.pending").exists());
    fs::remove_dir_all(&models.0.root).unwrap();
}

#[test]
fn publication_replaces_only_after_staging_and_retains_prior_bytes() {
    let models = downloads();
    let staging = models.0.root.join("staging");
    fs::create_dir(&staging).unwrap();
    fs::write(staging.join("asset"), b"verified").unwrap();
    let parent = models.0.root.join("installed");
    fs::create_dir(&parent).unwrap();
    fs::create_dir(parent.join("revision")).unwrap();
    fs::write(parent.join("revision/asset"), b"previous").unwrap();
    publish(&staging, &parent, "revision").unwrap();
    assert_eq!(
        fs::read(parent.join("revision/asset")).unwrap(),
        b"verified"
    );
    assert_eq!(
        fs::read(parent.join("revision-replaced/asset")).unwrap(),
        b"previous"
    );
    fs::remove_dir_all(&models.0.root).unwrap();
}

#[test]
fn confirmed_reset_clears_model_preferences_and_preserves_weights() {
    let models = downloads();
    models
        .save_selection(
            ModelSlot::Ai,
            Selection::External {
                path: PathBuf::from("C:/existing.gguf"),
            },
        )
        .unwrap();
    let directory = models.0.root.join("models");
    fs::create_dir(&directory).unwrap();
    fs::write(directory.join("weights"), b"keep").unwrap();
    let operation = models.reset_preferences().unwrap();
    assert!(models.read_selections().unwrap().is_empty());
    assert_eq!(fs::read(directory.join("weights")).unwrap(), b"keep");
    assert!(matches!(
        storage::lock(&models.0.root),
        Err(DownloadError::Busy)
    ));
    drop(operation);
    fs::remove_dir_all(&models.0.root).unwrap();
}
