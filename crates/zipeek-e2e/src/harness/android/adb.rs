use super::*;
use crate::harness::HarnessResult;
use std::{
    env,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::{
    process::Command,
    time::{Instant, sleep, timeout},
};

#[derive(Clone, Debug)]
pub struct Adb {
    executable: PathBuf,
}

impl Adb {
    pub fn discover() -> HarnessResult<Self> {
        let executable = if let Some(path) = env::var_os("ZIPEEK_ADB") {
            PathBuf::from(path)
        } else if let Some(root) =
            env::var_os("ANDROID_HOME").or_else(|| env::var_os("ANDROID_SDK_ROOT"))
        {
            PathBuf::from(root)
                .join("platform-tools")
                .join(if cfg!(windows) { "adb.exe" } else { "adb" })
        } else if cfg!(windows) {
            PathBuf::from(
                env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is missing; set ZIPEEK_ADB")?,
            )
            .join("Android/Sdk/platform-tools/adb.exe")
        } else {
            PathBuf::from("adb")
        };
        Ok(Self { executable })
    }

    async fn output(&self, args: &[&str]) -> HarnessResult<Vec<u8>> {
        let mut command = Command::new(&self.executable);
        command.args(args).stdin(Stdio::null()).kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x08000000);
        let output = timeout(Duration::from_secs(45), command.output())
            .await
            .map_err(|_| format!("ADB timed out: {args:?}"))??;
        if !output.status.success() {
            return Err(format!(
                "ADB {args:?} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        Ok(output.stdout)
    }

    pub async fn select(&self, requested: Option<&str>) -> HarnessResult<AndroidDevice> {
        let listing = self.devices().await?;
        let serial = select_serial(&listing, requested)?;
        let mut device = AndroidDevice {
            adb: self.clone(),
            serial,
            user: 0,
        };
        device.user = device
            .text(&["shell", "am", "get-current-user"])
            .await?
            .trim()
            .parse()
            .map_err(|error| format!("Invalid foreground Android user: {error}"))?;
        let api = device
            .text(&["shell", "getprop", "ro.build.version.sdk"])
            .await?;
        if api
            .trim()
            .parse::<u32>()
            .map_err(|error| error.to_string())?
            < 28
        {
            return Err(format!("Android API {api} is below 28").into());
        }
        Ok(device)
    }

    pub async fn devices(&self) -> HarnessResult<String> {
        String::from_utf8(self.output(&["devices", "-l"]).await?)
            .map_err(|error| error.to_string().into())
    }
}

fn select_serial(listing: &str, requested: Option<&str>) -> HarnessResult<String> {
    let devices: Vec<_> = listing
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let serial = fields.next()?;
            let state = fields.next()?;
            (!matches!(serial, "List" | "*")).then_some((serial, state))
        })
        .collect();
    if let Some(serial) = requested {
        return match devices.iter().find(|(candidate, _)| *candidate == serial) {
            Some((_, "device")) => Ok(serial.to_owned()),
            Some((_, state)) => Err(format!(
                "Android {serial} is {state}; authorise/unlock the selected device"
            )
            .into()),
            None => Err(format!("Android {serial} is not attached").into()),
        };
    }
    match devices.as_slice() {
        [(serial, "device")] => Ok((*serial).to_owned()),
        [] => Err("No Android devices attached".into()),
        [_] => Err("Android device is offline or unauthorised".into()),
        _ => Err("Multiple Android devices attached; set ZIPEEK_ANDROID_SERIAL".into()),
    }
}

#[derive(Clone, Debug)]
pub struct AndroidDevice {
    adb: Adb,
    serial: String,
    user: u32,
}

impl AndroidDevice {
    pub fn serial(&self) -> &str {
        &self.serial
    }
    async fn text(&self, args: &[&str]) -> HarnessResult<String> {
        String::from_utf8(self.bytes(args).await?).map_err(|error| error.to_string().into())
    }
    async fn bytes(&self, args: &[&str]) -> HarnessResult<Vec<u8>> {
        let mut selected = vec!["-s", &self.serial];
        selected.extend_from_slice(args);
        self.adb.output(&selected).await
    }
    pub async fn installed(&self) -> HarnessResult<bool> {
        let packages = self
            .text(&[
                "shell",
                "pm",
                "list",
                "packages",
                "--user",
                &self.user.to_string(),
                APP_ID,
            ])
            .await?;
        Ok(packages
            .lines()
            .any(|line| line.trim() == format!("package:{APP_ID}")))
    }
    pub async fn launch(&self) -> HarnessResult<()> {
        self.ensure_unlocked().await?;
        let output = self
            .text(&[
                "shell",
                "am",
                "start",
                "--user",
                &self.user.to_string(),
                "-n",
                ACTIVITY,
            ])
            .await?;
        if output.contains("Error:") || output.contains("Exception") {
            return Err(format!("Android launch failed: {output}").into());
        }
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let activities = self
                .text(&["shell", "dumpsys", "activity", "activities"])
                .await?;
            if activities.lines().any(|line| {
                (line.contains("mResumedActivity") || line.contains("topResumedActivity"))
                    && line.contains(APP_ID)
            }) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(
                    "Zipeek did not become the resumed Android activity within 15 seconds".into(),
                );
            }
            sleep(Duration::from_millis(250)).await;
        }
    }
    pub async fn ensure_unlocked(&self) -> HarnessResult<()> {
        let windows = self.text(&["shell", "dumpsys", "window"]).await?;
        if windows.contains("mDreamingLockscreen=true")
            || windows.contains("isStatusBarKeyguard=true")
            || windows.contains("isKeyguardShowing=true")
        {
            return Err(format!(
                "Android {} is locked; unlock it manually before running Zipeek E2E",
                self.serial
            )
            .into());
        }
        Ok(())
    }
    pub async fn force_stop(&self) -> HarnessResult<()> {
        self.text(&[
            "shell",
            "am",
            "force-stop",
            "--user",
            &self.user.to_string(),
            APP_ID,
        ])
        .await
        .map(|_| ())
    }
    pub async fn restart(&self) -> HarnessResult<()> {
        self.force_stop().await?;
        self.launch().await
    }
    pub async fn background(&self) -> HarnessResult<()> {
        self.text(&["shell", "input", "keyevent", "KEYCODE_HOME"])
            .await
            .map(|_| ())
    }
    pub async fn clear_data(&self) -> HarnessResult<()> {
        self.force_stop().await?;
        let result = self
            .text(&[
                "shell",
                "pm",
                "clear",
                "--user",
                &self.user.to_string(),
                APP_ID,
            ])
            .await?;
        if result.trim() != "Success" {
            return Err(format!("Zipeek data reset failed: {result}").into());
        }
        Ok(())
    }
    pub async fn pid(&self) -> HarnessResult<u32> {
        let value = self.text(&["shell", "pidof", APP_ID]).await?;
        value
            .trim()
            .parse()
            .map_err(|error| format!("Expected one Zipeek PID, got {value:?}: {error}").into())
    }
    pub async fn screenshot(&self, destination: &Path) -> HarnessResult<()> {
        tokio::fs::write(
            destination,
            self.bytes(&["exec-out", "screencap", "-p"]).await?,
        )
        .await?;
        Ok(())
    }
    pub async fn logs(&self) -> HarnessResult<String> {
        let filter = format!("--pid={}", self.pid().await?);
        self.text(&["logcat", "-d", "-v", "threadtime", &filter])
            .await
    }
    pub async fn debug_webview(&self) -> HarnessResult<()> {
        let deadline = Instant::now() + Duration::from_secs(45);
        loop {
            let pid = self.pid().await?;
            let sockets = self.text(&["shell", "cat", "/proc/net/unix"]).await?;
            if sockets.contains(&format!("@webview_devtools_remote_{pid}")) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err("Zipeek has no debug WebView socket after 45 seconds; install the existing development APK".into());
            }
            sleep(Duration::from_millis(300)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_requires_authorisation_and_explicit_multiple_device_choice() {
        let listing =
            "List of devices attached\nphone device model:phone\nemulator-5554 unauthorized\n";
        assert!(select_serial(listing, None).is_err());
        assert_eq!(select_serial(listing, Some("phone")).unwrap(), "phone");
        assert!(select_serial(listing, Some("emulator-5554")).is_err());
        assert!(select_serial(listing, Some("missing")).is_err());
        assert_eq!(
            select_serial("emulator-5554 device\n", None).unwrap(),
            "emulator-5554"
        );
    }
}
