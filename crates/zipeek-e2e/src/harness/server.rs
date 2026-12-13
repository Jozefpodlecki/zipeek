#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::thread::sleep;

#[cfg(test)]
use crate::harness::artifacts::run_directory;
use std::fs;
use std::{
    fs::File,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

#[cfg(test)]
use std::io::{Read, Write};

use super::ai_fixture::AiFixtureServer;
use super::{Harness, HarnessResult};

#[derive(Clone, Copy)]
pub enum SuiteKind {
    Root,
    Pages,
    OfficialPages,
}

impl SuiteKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Pages => "pages",
            Self::OfficialPages => "official-pages",
        }
    }
}

pub(super) struct OwnedProcess {
    child: Child,
    log: PathBuf,
}

pub(super) enum OwnedServer {
    Process(OwnedProcess),
    Ai(AiFixtureServer),
}

pub(super) struct OfficialPagesBrowser {
    pub port: u16,
    pub certificate_pin: String,
}

pub(super) struct BuiltWeb {
    pub servers: Vec<OwnedServer>,
    pub dist: Option<PathBuf>,
    pub adapter_url: String,
    pub ai_url: String,
    pub official_pages: Option<OfficialPagesBrowser>,
}

impl OwnedServer {
    pub(super) fn stop(&mut self) -> HarnessResult<()> {
        match self {
            Self::Process(process) => process.stop(),
            Self::Ai(server) => server.stop(),
        }
    }
}

fn hidden(command: &mut Command) {
    #[cfg(windows)]
    {
        command.creation_flags(0x08000000);
    }
    #[cfg(unix)]
    {
        command.process_group(0);
    }
}

impl OwnedProcess {
    pub(super) fn spawn(command: &mut Command, log: &Path) -> HarnessResult<Self> {
        hidden(command);
        let output = File::create(log)?;
        command
            .stdout(Stdio::from(output.try_clone()?))
            .stderr(Stdio::from(output))
            .stdin(Stdio::null());
        let child = command
            .spawn()
            .map_err(|error| format!("Cannot spawn {command:?}: {error}; log {}", log.display()))?;
        let process = Self {
            child,
            log: log.to_owned(),
        };
        fs::write(log.with_extension("pid"), process.child.id().to_string())?;
        Ok(process)
    }

    pub(super) fn stop(&mut self) -> HarnessResult<()> {
        if self.child.try_wait()?.is_some() {
            return Ok(());
        }
        #[cfg(windows)]
        {
            let mut command = Command::new("taskkill");
            command.args(["/PID", &self.child.id().to_string(), "/T", "/F"]);
            hidden(&mut command);
            let result = command.output()?;
            if !result.status.success() && self.child.try_wait()?.is_none() {
                self.child.kill()?;
                self.child.wait()?;
                return Err(format!(
                    "Tree cleanup denied for owned PID {}; direct child reaped: {}",
                    self.child.id(),
                    String::from_utf8_lossy(&result.stderr)
                )
                .into());
            }
        }
        #[cfg(unix)]
        {
            let result = Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", self.child.id())])
                .status()?;
            if !result.success() && self.child.try_wait()?.is_none() {
                return Err(format!("Failed to stop process group {}", self.child.id()).into());
            }
        }
        self.child.wait()?;
        fs::write(
            self.log.with_extension("reaped"),
            self.child.id().to_string(),
        )?;
        Ok(())
    }

    fn ready(&mut self, port: u16, timeout: Duration) -> HarnessResult<()> {
        self.wait_ready(port, timeout, |_, _| true)
    }

    pub(super) fn check_running(&mut self) -> HarnessResult<()> {
        if let Some(status) = self.child.try_wait()? {
            return Err(format!(
                "Owned server exited with {status}; see {}",
                self.log.display()
            )
            .into());
        }
        Ok(())
    }

    #[cfg(test)]
    fn http_ready(&mut self, port: u16, timeout: Duration) -> HarnessResult<()> {
        self.wait_ready(port, timeout, |mut stream, remaining| {
            if remaining.is_zero() {
                return false;
            }
            let wait = remaining.min(Duration::from_millis(200));
            let mut status = [0u8; 12];
            stream.set_read_timeout(Some(wait)).is_ok()
                && stream.set_write_timeout(Some(wait)).is_ok()
                && stream
                    .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
                    .is_ok()
                && stream.read_exact(&mut status).is_ok()
                && matches!(&status, b"HTTP/1.1 200" | b"HTTP/1.0 200")
        })
    }

    fn wait_ready(
        &mut self,
        port: u16,
        timeout: Duration,
        mut probe: impl FnMut(TcpStream, Duration) -> bool,
    ) -> HarnessResult<()> {
        let deadline = Instant::now() + timeout;
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let mut backoff = Duration::from_millis(100);
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Err(format!(
                    "Server exited with {status}; {}\n{}",
                    self.log.display(),
                    fs::read_to_string(&self.log)?
                )
                .into());
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(format!(
                    "Server readiness timed out on {address}; {}\n{}",
                    self.log.display(),
                    fs::read_to_string(&self.log)?
                )
                .into());
            }
            if TcpStream::connect_timeout(&address, remaining.min(Duration::from_millis(200)))
                .is_ok_and(|stream| {
                    probe(stream, deadline.saturating_duration_since(Instant::now()))
                })
            {
                return Ok(());
            }
            sleep(backoff.min(deadline.saturating_duration_since(Instant::now())));
            backoff = (backoff * 2).min(Duration::from_secs(2));
        }
    }

    fn complete(&mut self, timeout: Duration) -> HarnessResult<()> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "Build exited with {status}; {}\n{}",
                        self.log.display(),
                        fs::read_to_string(&self.log)?
                    )
                    .into())
                };
            }
            if Instant::now() >= deadline {
                return Err(format!("Build timed out; see {}", self.log.display()).into());
            }
            sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            eprintln!("Owned process cleanup failed: {error}");
        }
    }
}

fn available_port() -> HarnessResult<u16> {
    Ok(TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port())
}

fn fixture_command(dist: &Path, prefix: &str, port: u16) -> Command {
    let root = Harness::workspace();
    let mut command = Command::new("node");
    command
        .arg(root.join("zipeek-e2e/fixtures/pages-server.cjs"))
        .arg(dist)
        .arg(port.to_string())
        .arg(prefix)
        .arg(&root);
    command
}

fn fixture(dist: &Path, prefix: &str, output: &Path) -> HarnessResult<(OwnedProcess, String)> {
    let port = available_port()?;
    let mut command = fixture_command(dist, prefix, port);
    let mut process = OwnedProcess::spawn(&mut command, &output.join("fixture-server.log"))?;
    process.ready(port, Duration::from_secs(30))?;
    Ok((process, format!("http://127.0.0.1:{port}{prefix}")))
}

fn official_pages_fixture(
    dist: &Path,
    output: &Path,
) -> HarnessResult<(OwnedProcess, OfficialPagesBrowser)> {
    let key = output.join("official-pages-key.pem");
    let certificate = output.join("official-pages-cert.pem");
    let pin = output.join("official-pages-pin.txt");
    let mut command = Command::new("openssl");
    command
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-subj",
            "/CN=jozefpodlecki.dev",
            "-addext",
            "subjectAltName=DNS:jozefpodlecki.dev",
            "-keyout",
        ])
        .arg(&key)
        .arg("-out")
        .arg(&certificate);
    let mut generator = OwnedProcess::spawn(&mut command, &output.join("official-pages-cert.log"))?;
    generator.complete(Duration::from_secs(30))?;

    let port = available_port()?;
    let mut command = fixture_command(dist, "/zipeek", port);
    command.arg(&key).arg(&certificate).arg(&pin);
    let mut process = OwnedProcess::spawn(&mut command, &output.join("official-pages-server.log"))?;
    process.ready(port, Duration::from_secs(30))?;
    let certificate_pin = fs::read_to_string(&pin)?.trim().to_owned();
    if certificate_pin.len() != 44 {
        return Err("Invalid official Pages fixture certificate pin".into());
    }
    fs::remove_file(key)?;
    fs::remove_file(certificate)?;
    Ok((
        process,
        OfficialPagesBrowser {
            port,
            certificate_pin,
        },
    ))
}

fn dictionary_asset(root: &Path) -> HarnessResult<(String, u64)> {
    let static_dir = root.join("zipeek-web/static");
    let manifest_path = static_dir.join("hanzi.manifest.json");
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|error| {
        format!(
            "E2E dictionary preflight: cannot read {}: {error}. Run `cargo make db-generate`, `cargo make db-compress`, and `cargo make db-install`.",
            manifest_path.display()
        )
    })?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest_text).map_err(|error| {
        format!(
            "E2E dictionary preflight: invalid {}: {error}",
            manifest_path.display()
        )
    })?;
    let files = manifest["files"]
        .as_array()
        .ok_or("E2E dictionary preflight: manifest.files must be an array")?;
    let compressed = files
        .iter()
        .filter(|entry| {
            entry["path"]
                .as_str()
                .is_some_and(|path| path.ends_with(".duckdb.gz"))
        })
        .collect::<Vec<_>>();
    if compressed.len() != 1 {
        return Err(format!(
            "E2E dictionary preflight: expected one compressed DuckDB entry in {}, found {}",
            manifest_path.display(),
            compressed.len()
        )
        .into());
    }
    let entry = compressed[0];
    let filename = entry["path"]
        .as_str()
        .ok_or("E2E dictionary preflight: compressed entry has no path")?;
    if !filename.starts_with("hanzi-")
        || !filename.ends_with(".duckdb.gz")
        || !filename
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
    {
        return Err(format!(
            "E2E dictionary preflight: invalid dictionary asset name {filename:?}"
        )
        .into());
    }
    let expected_size = entry["size_bytes"]
        .as_u64()
        .filter(|size| *size > 0)
        .ok_or("E2E dictionary preflight: compressed database size must be positive")?;
    verify_dictionary_file(&static_dir, filename, expected_size)?;
    Ok((filename.to_owned(), expected_size))
}

fn verify_dictionary_file(
    directory: &Path,
    filename: &str,
    expected_size: u64,
) -> HarnessResult<()> {
    let path = directory.join(filename);
    let size = fs::metadata(&path).map_err(|error| {
        format!(
            "E2E dictionary preflight: {} unavailable: {error}. Run `cargo make db-generate`, `cargo make db-compress`, and `cargo make db-install`.",
            path.display()
        )
    })?.len();
    if size != expected_size {
        return Err(format!(
            "E2E dictionary preflight: {} has {size} bytes, manifest requires {expected_size}. Run `cargo make db-compress` and `cargo make db-install`.",
            path.display()
        ).into());
    }
    Ok(())
}

fn verify_web_prerequisites(root: &Path) -> HarnessResult<()> {
    let web = root.join("zipeek-web");
    if !web.join("Trunk.toml").is_file() {
        return Err(format!(
            "Missing Trunk.toml in {}; check the workspace layout",
            web.display()
        )
        .into());
    }
    for relative in ["../zipeek-core", "../../Cargo.toml", "../../Cargo.lock"] {
        let target = web.join(relative);
        if !target.exists() {
            return Err(format!(
                "Trunk watch prerequisite missing: {}; check crates/zipeek-web/Trunk.toml",
                target.display()
            )
            .into());
        }
    }
    let output = Command::new("node")
        .current_dir(&web)
        .args([
            "-e",
            "require.resolve('esbuild'); require.resolve('@duckdb/duckdb-wasm'); require.resolve('chart.js')",
        ])
        .output()
        .map_err(|error| format!("Node.js is required for Trunk pre-build hooks: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Web build dependencies unavailable in {}. Run `cd crates/zipeek-web; npm ci --ignore-scripts` before E2E tests. Node said: {}",
            web.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ).into());
    }
    Ok(())
}

pub(super) fn start(kind: SuiteKind, output: &Path) -> HarnessResult<BuiltWeb> {
    let root = Harness::workspace();
    let (dictionary_name, dictionary_size) = dictionary_asset(&root)?;
    verify_web_prerequisites(&root)?;
    let web = root.join("zipeek-web");
    fs::copy(web.join("index.html"), web.join("index.web.html"))?;
    let dist = output.join("dist");
    let mut command = Command::new("trunk");
    command
        .current_dir(root.join("zipeek-web"))
        .args([
            "build",
            "index.web.html",
            "--html-output",
            "index.html",
            "--features",
            "release-e2e",
            "--dist",
        ])
        .arg(&dist);
    if matches!(kind, SuiteKind::Pages | SuiteKind::OfficialPages) {
        command.args(["--public-url", "/zipeek/"]);
    }
    command.env("ZIPEEK_E2E_SPEECH", "1");
    let mut build = OwnedProcess::spawn(&mut command, &output.join("build.log"))?;
    build.complete(Duration::from_secs(300))?;
    verify_dictionary_file(&dist, &dictionary_name, dictionary_size)?;
    let prefix = if matches!(kind, SuiteKind::Pages | SuiteKind::OfficialPages) {
        "/zipeek"
    } else {
        ""
    };
    let (fixture, adapter_url) = fixture(&dist, prefix, output)?;
    let ai = AiFixtureServer::start()?;
    let ai_url = ai.url();

    let mut servers = vec![OwnedServer::Process(fixture), OwnedServer::Ai(ai)];
    let official_pages = if matches!(kind, SuiteKind::OfficialPages) {
        let (server, browser) = official_pages_fixture(&dist, output)?;
        servers.push(OwnedServer::Process(server));
        Some(browser)
    } else {
        None
    };
    Ok(BuiltWeb {
        servers,
        dist: matches!(kind, SuiteKind::Root).then_some(dist),
        adapter_url,
        ai_url,
        official_pages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::process::id;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;

    #[test]
    fn dictionary_preflight_rejects_missing_and_incorrect_assets() -> HarnessResult<()> {
        let root = temp_dir().join(format!(
            "zipeek-e2e-db-preflight-{}-{}",
            id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let static_dir = root.join("zipeek-web/static");
        fs::create_dir_all(&static_dir)?;
        let missing = dictionary_asset(&root).unwrap_err().to_string();
        assert!(missing.contains("db-install"), "{missing}");
        fs::write(static_dir.join("hanzi.manifest.json"), "not json")?;
        assert!(
            dictionary_asset(&root)
                .unwrap_err()
                .to_string()
                .contains("invalid")
        );
        fs::write(
            static_dir.join("hanzi.manifest.json"),
            r#"{"files":[{"path":"hanzi-test.duckdb.gz","size_bytes":4}]}"#,
        )?;
        let missing = dictionary_asset(&root).unwrap_err().to_string();
        assert!(missing.contains("hanzi-test.duckdb.gz"), "{missing}");
        fs::write(static_dir.join("hanzi-test.duckdb.gz"), b"abc")?;
        assert!(
            dictionary_asset(&root)
                .unwrap_err()
                .to_string()
                .contains("3 bytes")
        );
        fs::write(static_dir.join("hanzi-test.duckdb.gz"), b"abcd")?;
        assert_eq!(dictionary_asset(&root)?, ("hanzi-test.duckdb.gz".into(), 4));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn dictionary_preflight_rejects_unsafe_manifest_paths() -> HarnessResult<()> {
        let root = temp_dir().join(format!("zipeek-e2e-db-unsafe-{}", id()));
        let static_dir = root.join("zipeek-web/static");
        fs::create_dir_all(&static_dir)?;
        fs::write(
            static_dir.join("hanzi.manifest.json"),
            r#"{"files":[{"path":"../hanzi-test.duckdb.gz","size_bytes":4}]}"#,
        )?;
        assert!(
            dictionary_asset(&root)
                .unwrap_err()
                .to_string()
                .contains("invalid dictionary asset name")
        );
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn missing_web_layout_fails_before_launching_trunk() {
        let root = temp_dir().join("zipeek-e2e-nonexistent-web-layout");
        assert!(
            verify_web_prerequisites(&root)
                .unwrap_err()
                .to_string()
                .contains("Trunk.toml")
        );
    }

    #[test]
    fn listening_http_server_is_not_ready_until_it_serves_the_app() -> HarnessResult<()> {
        let output = run_directory("http-readiness")?;
        let port = available_port()?;
        let mut command = Command::new("node");
        command
            .arg(Harness::workspace().join("zipeek-e2e/fixtures/lifecycle.cjs"))
            .args(["http", &port.to_string()]);
        let mut process = OwnedProcess::spawn(&mut command, &output.join("http.log"))?;
        process.http_ready(port, Duration::from_secs(3))?;
        process.stop()?;
        let log = fs::read_to_string(output.join("http.log"))?;
        assert!(log.contains("HTTP readiness 404"), "{log}");
        assert!(log.contains("HTTP readiness 200"), "{log}");
        Ok(())
    }

    fn sleeper(output: &Path, mode: &str) -> HarnessResult<OwnedProcess> {
        let mut command = Command::new("node");
        command
            .arg(Harness::workspace().join("zipeek-e2e/fixtures/lifecycle.cjs"))
            .arg(mode);
        OwnedProcess::spawn(&mut command, &output.join(format!("{mode}.log")))
    }

    #[test]
    fn readiness_failure_reaps_owned_process_and_preserves_unrelated_listener() -> HarnessResult<()>
    {
        let output = run_directory("startup-failure")?;
        let unrelated = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let unused = available_port()?;
        let mut process = sleeper(&output, "hang")?;
        let start = Instant::now();
        assert!(process.ready(unused, Duration::from_millis(180)).is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
        process.stop()?;
        assert!(process.child.try_wait()?.is_some());
        assert!(TcpStream::connect(unrelated.local_addr()?).is_ok());
        Ok(())
    }

    #[test]
    fn early_server_exit_reports_original_status_and_output() -> HarnessResult<()> {
        let output = run_directory("early-exit")?;
        let mut process = sleeper(&output, "exit")?;
        let error = process
            .ready(available_port()?, Duration::from_secs(3))
            .expect_err("fixture must fail")
            .to_string();
        assert!(error.contains("intentional startup failure"), "{error}");
        assert!(error.contains("17"), "{error}");
        process.stop()?;
        Ok(())
    }

    #[test]
    fn dropping_guard_reaps_process_even_during_unwind() -> HarnessResult<()> {
        let output = run_directory("unwind")?;
        let process = sleeper(&output, "hang")?;
        let pid = process.child.id();
        let result = catch_unwind(AssertUnwindSafe(move || {
            let _guard = process;
            panic!("intentional unwind");
        }));
        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(output.join("hang.reaped"))?,
            pid.to_string()
        );
        Ok(())
    }

    #[test]
    fn dropping_server_guard_stops_descendant_listener() -> HarnessResult<()> {
        let output = run_directory("descendant")?;
        let port = available_port()?;
        let mut command = Command::new("node");
        command
            .arg(Harness::workspace().join("zipeek-e2e/fixtures/lifecycle.cjs"))
            .args(["tree", &port.to_string()]);
        let mut process = OwnedProcess::spawn(&mut command, &output.join("tree.log"))?;
        process.ready(port, Duration::from_secs(3))?;
        drop(process);
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
        assert!(output.join("tree.reaped").is_file());
        Ok(())
    }
}
