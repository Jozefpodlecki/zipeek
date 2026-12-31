# Android E2E automation

The Rust `zipeek-e2e` Android harness uses Appium and UiAutomator2 against the existing `com.jozef.zipeek` development installation. It attaches to the actual Tauri WebView, IPC and native DuckDB. Build the existing development APK with `cargo make android-dev`; do not regenerate the Android project or create a test flavour. Release WebViews must retain their existing disabled debugging policy.

## Prerequisites

Use an authorised API 28 or newer Android device or emulator with the existing app installed. The currently built APK requires ARM64. Select a serial explicitly with `ZIPEEK_ANDROID_SERIAL`; selection fails when multiple devices are attached, including unauthorised devices. Every device command carries `adb -s` and destructive actions target only the fixed Zipeek package. `ZIPEEK_ADB` overrides SDK discovery; otherwise `ANDROID_HOME`, `ANDROID_SDK_ROOT`, Windows LocalAppData and the Unix PATH are used.

Keep the selected device manually unlocked. The harness rejects observed keyguard lock states and disables Appium's automatic unlock attempts. It stores no unlock credentials. Launch waits for the selected app to become the resumed activity instead of relying on `am start -W`, which can wait indefinitely behind a keyguard on older devices.

Appium is an external development tool. Install once and retain it between runs. The repository-local default locations are under `target/android-tools`, excluded from source archives:

```powershell
npm install --prefix target/android-tools appium --cache target/npm-cache
$env:APPIUM_HOME = "$PWD\target\android-tools\appium-home"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:JAVA_HOME = 'C:\path\to\jdk-21'
node target/android-tools/node_modules/appium/build/lib/main.js driver install uiautomator2
node target/android-tools/node_modules/appium/build/lib/main.js driver doctor uiautomator2
```

Keep environment changes inside the invoking process. Appium's package engine requirements and the driver's Appium peer requirement determine compatibility; installation checks these contracts. The inspected installation uses Node 24.17.0, npm 12.0.2, Appium 4.1.0 and UiAutomator2 10.8.5. JDK 21 is suitable for the repository's Gradle wrapper. The doctor distinguishes required fixes from optional streaming tools. Appium may need access to its cache lock directory in the user's home even with a custom `APPIUM_HOME`.

## Configuration and execution

| Variable | Meaning |
| --- | --- |
| `ZIPEEK_ANDROID_SERIAL` | Selected phone or emulator serial |
| `ZIPEEK_APPIUM_ADDRESS` | Socket address, default `127.0.0.1:4723`; only IPv4 loopback and nonzero ports accepted |
| `ZIPEEK_APPIUM_EXTERNAL=1` | Explicitly reuse an already running server; never terminate it |
| `ZIPEEK_APPIUM_SCRIPT` | Absolute path to Appium's `build/lib/main.js` for another installation |
| `APPIUM_HOME` | Driver installation directory, default `target/android-tools/appium-home` |
| `ZIPEEK_NODE` | Node executable, default `node` on PATH |
| `ZIPEEK_ANDROID_JAVA_HOME` | JDK home passed only to the owned Appium subprocess |
| `ZIPEEK_ANDROID_CHROMEDRIVER` | Reusable ChromeDriver executable compatible with the device's current WebView |

```powershell
$env:ZIPEEK_ANDROID_SERIAL = 'selected-device-serial'
$env:ZIPEEK_ANDROID_JAVA_HOME = 'C:\path\to\jdk-21'
$env:ZIPEEK_ANDROID_CHROMEDRIVER = 'C:\tools\matching-chromedriver.exe'
cargo make e2e-android
cargo make e2e-android-studio
cargo make e2e-android-reset
```

The reset task clears all Zipeek learning data, preferences and extracted dictionary files on the selected device. It requires the user's destructive-test authorisation. All Android integration tests are ignored during ordinary Cargo test runs. The normal task covers native/WebView attachment, real IPC availability and dictionary readiness, exact dictionary search, background/foreground and process restart with persistent WebView storage. The reset task verifies startup after clearing application data. Successful readiness is required; a missing DuckDB JSON extension is an application failure, never a skipped or passing scenario.

Inspect `adb -s <serial> shell dumpsys webviewupdate` to find the active WebView version. Select a compatible cached ChromeDriver explicitly. There is no automatic ChromeDriver download or unrestricted insecure Appium feature. The harness chooses only a Zipeek WebView and verifies its Tauri origin. See [ChromeDriver Android requirements](https://developer.chrome.com/docs/chromedriver/get-started/android), [Appium documentation](https://appium.io/docs/en/latest/) and [UiAutomator2 documentation](https://github.com/appium/appium-uiautomator2-driver).

Android 9 with WebView 138 can hit a ChromeDriver 137/138 regression: the driver runs `pm path --user cur`, receives no package path and incorrectly reports an installed app as absent. Confirm installation independently with `adb -s <serial> shell pm path com.jozef.zipeek` and inspect the scenario's `chromedriver.log`. Chromium [fixed package detection for Android versions before 11](https://chromium.googlesource.com/chromium/src/+/dbff11bac60bf86fed215d2cb60f3a0306eedf4b%5E%21/). Use a supported device/WebView/driver combination; the harness does not downgrade system applications or disable driver version checks automatically.

## Studio and Matching touch journeys

Each scenario launches a fresh application process with `noReset` enabled. Preferences, personal storage and extracted dictionary files remain intact, while a renderer failure in one journey cannot poison later journeys. The harness also recognises Samsung's `isKeyguardShowing` lock signal and never unlocks the device automatically.

`e2e-android-studio` runs the three independently selectable ignored tests in the `android_studio_matching` integration target in `zipeek-e2e`. Use the `android_hanzi_studio`, `android_matching_with_pinyin` or `android_matching_without_pinyin` Cargo filter for a focused rerun, and retain `--test-threads=1` when running the whole target. Studio searches real dictionary entries, navigates between characters, checks the compact layout, draws the canonical single-stroke reference through W3C touch actions, resets and replays without awarding learner credit. Matching runs with and without pinyin, checks measured irregular polygon containment, deliberately selects an incorrect pair, completes the correct pairs and advances to the next round. Touch targets are measured after scrolling settles and rejected if obscured.

The suite uses the installed development APK and real native IPC. It refuses to discard an existing Practice session. Test-owned fixed sessions use completion-only evidence and are discarded before completion; temporary automatic-continuation and evidence preferences are restored through guarded authoritative preference mutations. Journey deadlines reserve time for cleanup and restoration. Inspect failures and the saved preferences if the process or device connection is interrupted; the suite never clears app data. Device package and activity commands target the foreground Android user, including phones with protected secondary profiles.

## Client boundary and ownership

The supplied manifest ranges `appium-client = "0.2.2"` and Thirtyfour `0.38.1` resolve in the current lockfile to Appium client 0.2.3, Fantoccini 0.22.2 and Thirtyfour 0.38.3. The dependency declarations and resolutions are preserved. The [Appium client API](https://docs.rs/appium-client/0.2.2/appium_client/) wraps Fantoccini; its client and elements cannot be passed as Thirtyfour objects. Its public Android client dereferences to Fantoccini and its Drop schedules asynchronous session deletion.

`harness::dom::DomSession` shares only script execution, CSS clicks and text entry. Existing route navigation and Browse search page objects use this boundary; element-returning helpers, browser CDP and the desktop harness retain their existing types. Further journeys should adopt the boundary only for operations they actually require. Android never starts a second Thirtyfour session around an Appium session. Explicit shutdown waits for Fantoccini close before stopping the owned server; upstream Appium Drop may additionally attempt cleanup of the closed client.

The Android DOM adapter reads the standard W3C WebView element key and issues bounded element click and text commands through the existing Appium client. Text replacement uses select-all, backspace and typing, then verifies the field value; a DOM-only clear can be reverted by controlled inputs. The pinned client's native locator helper expects the older `ELEMENT` response and rejects ChromeDriver's WebView response. This adapter keeps the resolved dependencies unchanged and requires the current W3C representation; it does not start another transport session or synthesize DOM clicks.

## Evidence and limits

Runs live under `target/e2e/android-*`. The owned server writes `appium.log`; each scenario records capabilities, discovered contexts, ChromeDriver diagnostics, device PNG checkpoints, PID-filtered application logcat, page source, Appium screen recording and `scenario.json`. `evidence.json` and `recording.json` expose capture failures. `suite.json` and `summary.txt` aggregate failures. Subsequent scenarios continue after an application assertion or session-creation failure. The primary scenario error survives secondary evidence and cleanup errors. Session creation, scenario execution, evidence and shutdown have separate deadlines. The existing owned-process utility starts a hidden process and reaps only its process tree; external servers are never stopped.

ADB screenshots capture the selected device screen, so keep Zipeek foreground during evidence capture. PID-filtered logs require a running app; a crash can prevent collection and is recorded as an evidence failure. Android recordings are Appium MP4 output, separate from the browser CDP recorder; they do not yet have the browser evidence audit's FFprobe validation or timeline schema. Startup before session creation cannot produce an Appium recording. A session-creation timeout against an external server may require inspection of that server for an incomplete session.

Controlled file corruption, extraction fault injection, learning-record persistence, comprehensive exercise journeys, mobile keyboard/accessibility and release APK acceptance remain separate coverage. This initial suite does not establish those behaviours. The [E2E architecture](e2e-architecture.md) owns browser evidence, and [Android native DuckDB](../../build-deployment/android-native-duckdb.md) owns native library preparation.

## Responsive Settings and remote provider preferences

The Android suite includes `mobile-settings-provider`: enter the actual application, navigate to Services, check desktop-only controls are absent, reject public IPv4 and zero port without changing saved preferences, save a private IPv4/port, edit the port without saving, verify the feedback clears and the persisted value is unchanged, then reopen the section and verify the saved values remain. The previous provider preference is restored through guarded native preference IPC; a concurrent change to that field is preserved and reported instead of overwritten. The fixture does not write a separate WebView preference store. Transport remains pending; no LAN traffic or credentials are tested. The browser Settings suite also covers compact category navigation, section back/history, theme card containment and resize transitions. These new scenarios are authored, not executed in the limited-toolchain checkpoint.
