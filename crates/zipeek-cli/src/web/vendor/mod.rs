const DUCKDB_FILES: &[&str] = &[
    "duckdb-browser.mjs",
    "duckdb-base.wasm",
    "duckdb-browser-base.worker.js",
    "bundle-meta.json",
    "DEPENDENCY-NOTICES.txt",
    "DUCKDB-LICENSE.txt",
    "ARROW-LICENSE.txt",
    "ARROW-NOTICE.txt",
];
const SUMMARY_FILES: &[&str] = &[
    "summary.mjs",
    "DEPENDENCY-NOTICES.txt",
    "bundle-meta.json",
    "CHARTJS-LICENSE.txt",
    "COLOR-LICENSE.txt",
    "ESBUILD-LICENSE.txt",
];
const DUCKDB_VERSION: &str = "1.33.1-dev114.0";
const CHART_VERSION: &str = "4.6.1";
const ESBUILD_VERSION: &str = "0.28.2";
const PREPARE_VERSION: &str = "2";

#[derive(Clone, Copy, Debug)]
pub enum Asset {
    Duckdb,
    Summary,
}

impl Asset {
    fn name(self) -> &'static str {
        match self {
            Self::Duckdb => "duckdb",
            Self::Summary => "summary",
        }
    }

    fn files(self) -> &'static [&'static str] {
        match self {
            Self::Duckdb => DUCKDB_FILES,
            Self::Summary => SUMMARY_FILES,
        }
    }
}

mod fingerprint;
mod fonts;
mod inputs;
mod install;
mod prepare;

pub use fingerprint::{verify, verify_all};
pub use fonts::{prepare as prepare_fonts, verify as verify_fonts};
pub use install::install;
pub use prepare::{prepare, prepare_all};

#[cfg(test)]
mod tests;
