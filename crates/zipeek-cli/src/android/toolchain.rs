use std::{env, ffi::OsString, io, path::{Path, PathBuf}, process::Command};

use crate::error::Result;

pub const TARGET: &str = "aarch64-linux-android";
pub const NDK: &str = "30.0.16248370";
pub const CMAKE: &str = "4.1.2";
pub const API: u32 = 28;

pub fn sdk_directory() -> Result<PathBuf> {
    if !cfg!(windows) {
        return Err("Experimental Android automation currently supports Windows hosts only".into());
    }
    env::var_os("ANDROID_HOME")
        .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("LOCALAPPDATA").map(|path| PathBuf::from(path).join("Android/Sdk"))
        })
        .ok_or_else(|| "Set ANDROID_HOME to your Android SDK directory".into())
}

pub fn require_file(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Err(format!("Missing Android prerequisite: {}", path.display()).into());
    }
    Ok(())
}

pub struct Toolchain {
    pub sdk: PathBuf,
    pub ndk: PathBuf,
    pub bin: PathBuf,
    pub cmake: PathBuf,
    pub ninja: PathBuf,
    path: OsString,
}

impl Toolchain {
    pub fn discover() -> Result<Self> {
        let sdk = sdk_directory()?;
        let ndk = sdk.join("ndk").join(NDK);
        let bin = ndk.join("toolchains/llvm/prebuilt/windows-x86_64/bin");
        let cmake_bin = sdk.join("cmake").join(CMAKE).join("bin");
        let cmake = cmake_bin.join("cmake.exe");
        let ninja = cmake_bin.join("ninja.exe");
        let original = env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![cmake_bin];
        paths.extend(env::split_paths(&original));
        if let Some(program_files) = env::var_os("ProgramFiles") {
            paths.push(PathBuf::from(program_files).join("Git/usr/bin"));
        }
        let path = env::join_paths(paths)?;
        Ok(Self { sdk, ndk, bin, cmake, ninja, path })
    }

    pub fn command(&self, program: impl AsRef<Path>) -> Command {
        let mut command = Command::new(program.as_ref());
        command.env("PATH", &self.path);
        command
    }

    pub fn check(&self, root: &Path) -> Result<()> {
        self.check_native_build()?;
        self.check_application(root)
    }

    pub fn check_native_build(&self) -> Result<()> {
        for file in [
            &self.cmake,
            &self.ninja,
            &self.bin.join("clang.exe"),
            &self.bin.join("llvm-strip.exe"),
            &self.bin.join("llvm-readelf.exe"),
            &self.ndk.join("build/cmake/android.toolchain.cmake"),
        ] {
            require_file(file)?;
        }
        for program in [&self.cmake, &self.ninja, &self.bin.join("clang.exe")] {
            execute(self.command(program).arg("--version"))?;
        }
        for program in ["git", "python"] {
            execute(self.command(program).arg("--version"))?;
        }
        execute(self.command("python").args([
            "-c",
            "import subprocess; subprocess.run(['patch', '--version'], check=True)",
        ]))
    }

    pub fn check_rust(&self, root: &Path) -> Result<()> {
        for file in [
            self.bin.join("clang.exe"),
            self.bin.join(format!("{TARGET}{API}-clang.cmd")),
            self.bin.join(format!("{TARGET}{API}-clang++.cmd")),
            self.bin.join("llvm-ar.exe"),
            self.bin.join("llvm-readelf.exe"),
        ] {
            require_file(&file)?;
        }
        let targets = output(self.command("rustup").current_dir(root).args([
            "target", "list", "--installed",
        ]))?;
        if !targets.lines().any(|line| line.trim() == TARGET) {
            return Err(format!("Install Rust target: rustup target add {TARGET}").into());
        }
        Ok(())
    }

    pub fn check_application(&self, root: &Path) -> Result<()> {
        self.check_rust(root)?;
        require_file(&self.sdk.join("platforms/android-36/android.jar"))?;
        let java = self.java_home()?;
        execute(self.command(java.join("bin/java.exe")).arg("-version"))?;
        execute(self.command("cargo").current_dir(root).args(["tauri", "--version"]))?;
        execute(self.command("trunk").arg("--version"))?;
        Ok(())
    }

    fn java_home(&self) -> Result<PathBuf> {
        let path = env::var_os("JAVA_HOME").map(PathBuf::from)
            .or_else(|| env::var_os("ProgramFiles").map(|base| PathBuf::from(base).join("Android/Android Studio/jbr")))
            .ok_or("Set JAVA_HOME to a compatible Android Studio JDK")?;
        require_file(&path.join("bin/java.exe"))?;
        require_file(&path.join("bin/javac.exe"))?;
        Ok(path)
    }

    pub fn application_cargo(&self, root: &Path, stage: &Path) -> Result<Command> {
        let mut command = self.cargo(root, stage);
        command.env("ANDROID_HOME", &self.sdk)
            .env("ANDROID_SDK_ROOT", &self.sdk)
            .env("NDK_HOME", &self.ndk)
            .env("ANDROID_NDK_HOME", &self.ndk)
            .env("JAVA_HOME", self.java_home()?);
        Ok(command)
    }

    fn cargo(&self, root: &Path, stage: &Path) -> Command {
        let mut command = self.command("cargo");
        command.current_dir(root)
            .env("DUCKDB_LIB_DIR", stage)
            .env("DUCKDB_INCLUDE_DIR", stage)
            .env("DUCKDB_DOWNLOAD_LIB", "0")
            .env("DUCKDB_STATIC", "0")
            .env("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", self.bin.join("clang.exe"))
            .env("CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS", format!("-C link-arg=--target={TARGET}{API}"))
            .env("CC_aarch64_linux_android", self.bin.join(format!("{TARGET}{API}-clang.cmd")))
            .env("CXX_aarch64_linux_android", self.bin.join(format!("{TARGET}{API}-clang++.cmd")))
            .env("AR_aarch64_linux_android", self.bin.join("llvm-ar.exe"))
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS");
        command
    }
}

pub fn execute(command: &mut Command) -> Result<()> {
    println!("Running {command:?}");
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!("Command failed ({status}): {command:?}")).into());
    }
    Ok(())
}

pub fn output(command: &mut Command) -> Result<String> {
    let result = command.output()?;
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "Command failed ({}): {command:?}: {}",
            result.status, String::from_utf8_lossy(&result.stderr)
        )).into());
    }
    Ok(String::from_utf8(result.stdout)?)
}
