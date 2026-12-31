mod adb;
mod appium;
mod config;
mod evidence;
mod recording;
mod report;
mod session;
mod suite;
mod touch;

pub use adb::{Adb, AndroidDevice};
pub use config::AndroidConfig;
pub use session::AndroidSession;
pub use suite::AndroidHarness;

pub const APP_ID: &str = "com.jozef.zipeek";
pub const ACTIVITY: &str = "com.jozef.zipeek/.MainActivity";
