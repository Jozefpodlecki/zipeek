use std::{path::{Path, PathBuf}, process::Command};

use crate::error::Result;
use super::toolchain::{API, execute, output, require_file, sdk_directory};

pub struct Adb {
    executable: PathBuf,
}

impl Adb {
    pub fn discover() -> Result<Self> {
        let executable = sdk_directory()?.join("platform-tools/adb.exe");
        require_file(&executable)?;
        Ok(Self { executable })
    }

    pub fn check(&self) -> Result<()> {
        execute(Command::new(&self.executable).arg("--version"))
    }

    pub fn list(&self) -> Result<()> {
        execute(Command::new(&self.executable).args(["devices", "-l"]))
    }

    pub fn select(self, serial: Option<&str>) -> Result<Device> {
        let listing = output(Command::new(&self.executable).arg("devices"))?;
        let serial = select_serial(&listing, serial)?;
        let device = Device { adb: self, serial };
        let abi = output(device.command().args(["shell", "getprop", "ro.product.cpu.abilist"]))?;
        let api = output(device.command().args(["shell", "getprop", "ro.build.version.sdk"]))?;
        validate_platform(&abi, &api)?;
        Ok(device)
    }
}

fn select_serial(listing: &str, requested: Option<&str>) -> Result<String> {
    let devices: Vec<_> = listing.lines().filter_map(|line| {
        let mut fields = line.split_whitespace();
        let serial = fields.next()?;
        let state = fields.next()?;
        (state == "device").then_some(serial)
    }).collect();
    match requested {
        Some(serial) if devices.contains(&serial) => Ok(serial.to_owned()),
        Some(serial) => Err(format!("ADB device {serial} is not authorized and online").into()),
        None => match devices.as_slice() {
            [serial] => Ok((*serial).to_owned()),
            [] => Err("No authorized online Android device; run android devices".into()),
            _ => Err("Multiple online Android devices; specify --serial".into()),
        },
    }
}

fn validate_platform(abi: &str, api: &str) -> Result<()> {
    if !abi.trim().split(',').any(|value| value.trim() == "arm64-v8a") {
        return Err(format!("Android device does not support arm64-v8a: {}", abi.trim()).into());
    }
    let api: u32 = api.trim().parse()?;
    if api < API {
        return Err(format!("Android API {api} is below required API {API}").into());
    }
    Ok(())
}

pub struct Device {
    adb: Adb,
    serial: String,
}

impl Device {
    fn command(&self) -> Command {
        let mut command = Command::new(&self.adb.executable);
        command.args(["-s", &self.serial]);
        command
    }

    pub fn install(&self, apk: &Path) -> Result<()> {
        require_file(apk)?;
        execute(self.command().args(["install", "-r"]).arg(apk))
    }

    pub fn launch(&self) -> Result<()> {
        execute(self.command().args(["shell", "am", "start", "-n", "com.jozef.zipeek/.MainActivity"]))
    }

    pub fn logs(&self) -> Result<()> {
        let pids = output(self.command().args(["shell", "pidof", super::application::APP_ID]))?;
        let pid = pids.trim().parse::<u32>().map_err(|_| "No single running Zipeek process; inspect adb logcat -b crash for startup failures")?;
        execute(self.command().args(["logcat", "-d"]).arg(format!("--pid={pid}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_only_authorized_devices() {
        let listing = "List of devices attached\na\tdevice\nb\tunauthorized\n";
        assert_eq!(select_serial(listing, None).unwrap(), "a");
        assert!(select_serial(listing, Some("b")).is_err());
        assert!(select_serial("a device\nb device", None).is_err());
        assert!(select_serial("a offline", None).is_err());
    }

    #[test]
    fn rejects_incompatible_device_platform() {
        assert!(validate_platform("arm64-v8a,armeabi-v7a\r\n", "34\r\n").is_ok());
        assert!(validate_platform("armeabi-v7a", "34").is_err());
        assert!(validate_platform("arm64-v8a", "27").is_err());
        assert!(validate_platform("arm64-v8a", "unknown").is_err());
    }
}
