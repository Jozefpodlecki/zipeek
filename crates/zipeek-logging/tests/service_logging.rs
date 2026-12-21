use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

use zipeek_logging::{AiService, init_service};

fn child(root: &Path, service: &str) -> Command {
    fs::create_dir_all(root).unwrap();
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .current_dir(root)
        .args(["--exact", "service_child", "--nocapture"])
        .env("ZIPEEK_LOGGING_TEST_SERVICE", service)
        .env("LOCALAPPDATA", root)
        .env("XDG_STATE_HOME", root)
        .env("HOME", root);
    for name in [
        "RUST_LOG",
        "ZIPEEK_LOG_FILE",
        "ZIPEEK_LOG_FILTER",
        "ZIPEEK_LOG_FORMAT",
        "ZIPEEK_LOG_ROTATION",
        "ZIPEEK_LOG_PER_RUN",
    ] {
        command.env_remove(name);
    }
    command
}

fn root(label: &str) -> PathBuf {
    env::temp_dir().join(format!(
        "zipeek-service-logging-{label}-{}-{}",
        process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn service_child() {
    let Ok(name) = env::var("ZIPEEK_LOGGING_TEST_SERVICE") else {
        return;
    };
    let service = match name.as_str() {
        "speech" => AiService::Speech,
        "language" => AiService::Language,
        "image" => AiService::Image,
        _ => panic!("unknown test service"),
    };
    let _guard = init_service(service, "info").unwrap();
    tracing::info!(service = service.name(), "service starting");
    tracing::debug!("filtered diagnostic");
    tracing::error!(category = "model_load", "model initialization failed");
    tracing::info!("service stopped");
}

#[test]
fn default_service_logs_are_separate_json_and_append_across_restarts() {
    let root = root("defaults");
    for _ in 0..2 {
        let children = ["speech", "language", "image"].map(|service| {
            child(&root, service)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        });
        for child in children {
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(String::from_utf8_lossy(&output.stderr).contains("service starting"));
        }
    }
    let logs = if cfg!(target_os = "macos") {
        root.join("Library/Logs/Zipeek/logs")
    } else {
        root.join("Zipeek/logs")
    };
    let entries: Vec<_> = fs::read_dir(logs).unwrap().collect();
    assert_eq!(entries.len(), 3);
    for entry in entries {
        let entry = entry.unwrap();
        assert!(entry.file_name().to_str().unwrap().contains(".jsonl."));
        let text = fs::read_to_string(entry.path()).unwrap();
        assert_eq!(text.lines().count(), 6);
        assert!(
            text.lines()
                .all(|line| line.starts_with('{') && line.ends_with('}'))
        );
        assert!(text.contains("model initialization failed"));
        assert!(!text.contains("filtered diagnostic"));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn explicit_file_text_filter_and_per_run_overrides_work() {
    let root = root("overrides");
    for _ in 0..2 {
        let output = child(&root, "speech")
            .env("ZIPEEK_LOG_FILE", root.join("override.log"))
            .env("ZIPEEK_LOG_FORMAT", "text")
            .env("ZIPEEK_LOG_ROTATION", "never")
            .env("ZIPEEK_LOG_PER_RUN", "true")
            .env("ZIPEEK_LOG_FILTER", "error")
            .output()
            .unwrap();
        assert!(output.status.success());
    }
    let entries: Vec<_> = fs::read_dir(&root).unwrap().collect();
    assert_eq!(entries.len(), 2);
    for entry in entries {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(text.contains("model initialization failed"));
        assert!(!text.starts_with('{'));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unwritable_destination_fails_explicitly() {
    let root = root("invalid");
    fs::create_dir_all(&root).unwrap();
    let output = child(&root, "speech")
        .env("ZIPEEK_LOG_FILE", &root)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("service starting"));
    fs::remove_dir_all(root).unwrap();
}
