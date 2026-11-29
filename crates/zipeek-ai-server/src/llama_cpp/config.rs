use std::env::{current_dir, var_os};
use std::fs::read_dir;
use std::env::current_exe;
use std::env::var;

use std::path::PathBuf;

pub struct LocalModelConfig {
    pub path: PathBuf,
    pub gpu_layers: u32,
    pub context_tokens: u32,
}

impl LocalModelConfig {
    pub fn from_environment() -> Result<Self, String> {
        let path = match var_os("ZIPEEK_AI_MODEL_PATH") {
            Some(path) => PathBuf::from(path),
            None => find_model_in_directory()?,
        };
        if !path.is_file() || path.extension().and_then(|ext| ext.to_str()) != Some("gguf") {
            return Err(format!("GGUF model not found at {}", path.display()));
        }
        let gpu_layers = number_from_env("ZIPEEK_AI_GPU_LAYERS", 0)?;
        let context_tokens = number_from_env("ZIPEEK_AI_CONTEXT", 8192)?;
        if !(512..=131_072).contains(&context_tokens) {
            return Err("ZIPEEK_AI_CONTEXT must be between 512 and 131072".into());
        }
        Ok(Self {
            path,
            gpu_layers,
            context_tokens,
        })
    }
}

fn number_from_env(name: &str, default: u32) -> Result<u32, String> {
    var(name)
        .map(|text| text.parse::<u32>().map_err(|_| format!("Invalid {name}")))
        .unwrap_or(Ok(default))
}

fn find_model_in_directory() -> Result<PathBuf, String> {
    let cwd = current_dir().map_err(|error| error.to_string())?;
    let executable_directory = current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from));
    let path = [
        Some(cwd.join("models/ai")),
        executable_directory.map(|directory| directory.join("models/ai")),
    ]
    .into_iter()
    .flatten()
    .find(|candidate| candidate.is_dir())
    .ok_or("Configure ZIPEEK_AI_MODEL_PATH or install one GGUF in models/ai")?;
    let mut models = read_dir(&path)
        .map_err(|error| error.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|candidate| {
            candidate.is_file()
                && candidate
                    .extension()
                    .and_then(|extension| extension.to_str())
                    == Some("gguf")
        });
    let model = models.next().ok_or("No GGUF model found in models/ai")?;
    if models.next().is_some() {
        return Err("Multiple GGUF files found; set ZIPEEK_AI_MODEL_PATH explicitly".into());
    }
    Ok(model)
}
