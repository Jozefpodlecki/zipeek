use fs::File;
use io::Error as IoError;
use io::ErrorKind;
use io::Result as IoResult;
use std::error::Error as ErrorError;
use std::result::Result as StdResult;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

use crate::git_objects::{GitObjectCache, GitObjectError, GitObjectId};
use serde::{Deserialize, Serialize};

const REPOSITORY: &str = "https://github.com/loqu8/audio-cmn.git";
const PATHS: &[&str] = &["24k-abr/hsk", "24k-abr/syllabs", "README.md"];
const MAX_ARCHIVE_BYTES: usize = 256 * 1024 * 1024;

type Result<T> = StdResult<T, Box<dyn ErrorError + Send + Sync>>;

#[derive(Debug, Serialize, Deserialize)]
struct Lookup {
    format: u32,
    mime: String,
    revision: String,
    byte_length: usize,
    words: BTreeMap<String, [usize; 2]>,
    syllables: BTreeMap<String, [usize; 2]>,
    word_readings: BTreeMap<String, BTreeSet<String>>,
}

fn invalid(message: impl Into<String>) -> IoError {
    IoError::new(ErrorKind::InvalidData, message.into())
}

fn cache_dir(root: &Path) -> PathBuf {
    root.join("target/audio-cmn")
}

fn valid_revision(revision: &str) -> bool {
    revision.len() == 40 && revision.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn resolve_revision(dir: &Path, requested: Option<&str>) -> Result<String> {
    if let Some(revision) = requested {
        if !valid_revision(revision) {
            return Err(invalid("Expected a full Git commit ID").into());
        }
        return Ok(revision.to_ascii_lowercase());
    }
    let pin = dir.join("revision.txt");
    if pin.is_file() {
        let revision = fs::read_to_string(pin)?.trim().to_owned();
        if !valid_revision(&revision) {
            return Err(invalid("Invalid cached audio revision").into());
        }
        return Ok(revision);
    }
    let output = Command::new("git")
        .args(["ls-remote", REPOSITORY, "refs/heads/master"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()?;
    if !output.status.success() {
        return Err(invalid(format!(
            "Cannot resolve audio source: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
        .into());
    }
    let text = String::from_utf8(output.stdout)?;
    let revision = text
        .split_whitespace()
        .next()
        .filter(|revision| valid_revision(revision))
        .ok_or_else(|| invalid("Missing audio source commit"))?;
    Ok(revision.to_owned())
}

fn inventory(cache: &GitObjectCache, revision: &str) -> Result<BTreeMap<String, GitObjectId>> {
    let objects = cache.inventory(revision, PATHS)?;
    let objects: BTreeMap<_, _> = objects
        .into_iter()
        .filter(|(path, _)| path == "README.md" || path.ends_with(".mp3"))
        .collect();
    if !objects.contains_key("README.md")
        || !objects.keys().any(|path| path.starts_with("24k-abr/hsk/"))
        || !objects
            .keys()
            .any(|path| path.starts_with("24k-abr/syllabs/"))
    {
        return Err(invalid("Audio source inventory is incomplete").into());
    }
    Ok(objects)
}

fn acquire(
    root: &Path,
    requested: Option<&str>,
) -> Result<(GitObjectCache, String, BTreeMap<String, GitObjectId>)> {
    let dir = cache_dir(root);
    fs::create_dir_all(&dir)?;
    let revision = resolve_revision(&dir, requested)?;
    let cache = GitObjectCache::new(&dir.join("revision.txt"));
    cache.initialize(REPOSITORY, &revision)?;
    let objects = inventory(&cache, &revision)?;
    cache.acquire(&objects.values().cloned().collect::<Vec<_>>())?;
    fs::write(dir.join("revision.txt"), format!("{revision}\n"))?;
    println!("Audio source {revision}: {} MP3 paths", objects.len() - 1);
    Ok((cache, revision, objects))
}

pub fn fetch(root: &Path, requested: Option<&str>) -> Result<()> {
    acquire(root, requested)?;
    Ok(())
}

fn recording_key(path: &str) -> IoResult<(bool, String)> {
    let (syllable, name) = if let Some(name) = path.strip_prefix("24k-abr/syllabs/") {
        (true, name)
    } else if let Some(name) = path.strip_prefix("24k-abr/hsk/") {
        (false, name)
    } else {
        return Err(invalid(format!("Unexpected audio path {path}")));
    };
    let key = name
        .strip_prefix("cmn-")
        .and_then(|name| name.strip_suffix(".mp3"))
        .filter(|key| {
            !key.is_empty()
                && !key.contains('/')
                && !key.contains('\\')
                && !key.chars().any(char::is_control)
        })
        .ok_or_else(|| invalid(format!("Invalid recording path {path}")))?;
    let key = if syllable {
        let key = key
            .strip_prefix('_')
            .unwrap_or(key)
            .to_lowercase()
            .replace("u:", "v")
            .replace('ü', "v");
        if !key
            .as_bytes()
            .last()
            .is_some_and(|byte| matches!(*byte, b'1'..=b'5'))
            || !key[..key.len() - 1]
                .bytes()
                .all(|byte| byte.is_ascii_lowercase())
            || key.len() < 2
        {
            return Err(invalid(format!("Invalid syllable filename {path}")));
        }
        key
    } else {
        key.to_owned()
    };
    Ok((syllable, key))
}

fn looks_like_mp3(bytes: &[u8]) -> bool {
    let start = if bytes.starts_with(b"ID3") {
        if bytes.len() < 10 || bytes[6..10].iter().any(|b| b & 0x80 != 0) {
            return false;
        }
        let size = bytes[6..10]
            .iter()
            .fold(0usize, |size, b| (size << 7) | usize::from(*b));
        10 + size
            + if bytes[3] == 4 && bytes[5] & 0x10 != 0 {
                10
            } else {
                0
            }
    } else {
        0
    };
    bytes.get(start..).is_some_and(|body| {
        body.windows(4).take(4096).any(|header| {
            header[0] == 0xff
                && header[1] & 0xe0 == 0xe0
                && header[1] & 0x18 != 0x08
                && header[1] & 0x06 == 0x02
                && !matches!(header[2] >> 4, 0 | 15)
                && header[2] & 0x0c != 0x0c
        })
    })
}

fn validate(lookup: &Lookup, length: usize) -> IoResult<()> {
    if lookup.format != 1
        || lookup.mime != "audio/mpeg"
        || !valid_revision(&lookup.revision)
        || length != lookup.byte_length
        || length == 0
        || length > MAX_ARCHIVE_BYTES
        || lookup.words.is_empty()
        || lookup.syllables.is_empty()
    {
        return Err(invalid("Invalid audio archive manifest"));
    }
    if lookup
        .word_readings
        .keys()
        .any(|key| !lookup.words.contains_key(key))
    {
        return Err(invalid("Audio readings reference absent words"));
    }
    let mut ranges: Vec<_> = lookup
        .words
        .values()
        .chain(lookup.syllables.values())
        .copied()
        .collect();
    ranges.sort_unstable();
    ranges.dedup();
    let mut expected = 0;
    for [offset, size] in ranges {
        if offset != expected || size == 0 {
            return Err(invalid("Invalid audio archive ranges"));
        }
        expected = offset
            .checked_add(size)
            .ok_or_else(|| invalid("Audio range overflow"))?;
    }
    if expected != length {
        return Err(invalid("Audio ranges do not cover archive"));
    }
    Ok(())
}

fn pack<W: Write>(
    objects: BTreeMap<String, GitObjectId>,
    revision: String,
    mut read: impl FnMut(&GitObjectId) -> StdResult<Vec<u8>, GitObjectError>,
    mut output: W,
) -> Result<Lookup> {
    let mut lookup = Lookup {
        format: 1,
        mime: "audio/mpeg".into(),
        revision,
        byte_length: 0,
        words: BTreeMap::new(),
        syllables: BTreeMap::new(),
        word_readings: BTreeMap::new(),
    };
    let mut seen = BTreeMap::new();
    for (path, id) in objects {
        if path == "README.md" {
            continue;
        }
        let (syllable, key) = recording_key(&path)?;
        let range = if let Some(range) = seen.get(&id) {
            *range
        } else {
            let bytes = read(&id)?;
            if !looks_like_mp3(&bytes) {
                return Err(invalid(format!("Invalid MP3 signature: {path}")).into());
            }
            let range = [lookup.byte_length, bytes.len()];
            lookup.byte_length = lookup
                .byte_length
                .checked_add(bytes.len())
                .filter(|length| *length <= MAX_ARCHIVE_BYTES)
                .ok_or_else(|| invalid("Audio archive exceeds size limit"))?;
            output.write_all(&bytes)?;
            seen.insert(id, range);
            range
        };
        let index = if syllable {
            &mut lookup.syllables
        } else {
            &mut lookup.words
        };
        if let Some(previous) = index.insert(key.clone(), range) {
            if previous != range {
                return Err(invalid(format!("Conflicting audio key {key}")).into());
            }
        }
    }
    validate(&lookup, lookup.byte_length)?;
    output.flush()?;
    Ok(lookup)
}

fn word_readings(
    cedict: &str,
    words: &BTreeMap<String, [usize; 2]>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut readings = BTreeMap::<String, BTreeSet<String>>::new();
    for line in cedict.lines().filter(|line| !line.starts_with('#')) {
        let Some((forms, rest)) = line.split_once(" [") else {
            continue;
        };
        let Some((pinyin, _)) = rest.split_once(']') else {
            continue;
        };
        let reading = zipeek_core::normalize_for_comparison(pinyin);
        if reading.is_empty() {
            continue;
        }
        for form in forms
            .split_whitespace()
            .filter(|form| words.contains_key(*form))
        {
            readings
                .entry(form.to_owned())
                .or_default()
                .insert(reading.clone());
        }
    }
    readings
}

pub fn build(root: &Path) -> Result<()> {
    let dir = cache_dir(root);
    let (cache, revision, objects) = acquire(root, None)?;
    let mut reader = cache.reader()?;
    let notice = reader.read_blob(&objects["README.md"], None)?;
    let staging = dir.join("build-staging");
    fs::create_dir_all(&staging)?;
    let mut file = File::create(staging.join("audio.data"))?;
    let mut lookup = pack(
        objects,
        revision,
        |id| reader.read_blob(id, None),
        &mut file,
    )?;
    let cedict = fs::read_to_string(root.join("crates/zipeek-db-gen/data/cedict_ts.u8"))?;
    lookup.word_readings = word_readings(&cedict, &lookup.words);
    file.sync_all()?;
    drop(file);
    reader.finish()?;
    fs::write(
        staging.join("audio-lookup.json"),
        serde_json::to_vec(&lookup)?,
    )?;
    let mut attribution = format!("Source: {REPOSITORY}\nCommit: {}\nUnmodified MP3 clips, combined into an indexed archive.\nSyllable recordings: Chen Wang. HSK recordings: Yue Tan. Upstream project: Hugo Lopez, PLIDAM, INALCO. Upstream declares CC BY-SA; confirm the specific licence versions before redistribution.\nReading correspondence derived from CC-CEDICT (https://cc-cedict.org/), CC BY-SA 4.0.\n\n", lookup.revision).into_bytes();
    attribution.extend(notice);
    fs::write(staging.join("audio-cmn.txt"), attribution)?;
    println!(
        "Packed {} words and {} syllables into {} bytes",
        lookup.words.len(),
        lookup.syllables.len(),
        lookup.byte_length
    );
    let built = dir.join("built");
    if built.exists() {
        fs::remove_dir_all(&built)?;
    }
    fs::rename(staging, built)?;
    Ok(())
}

pub fn install(root: &Path) -> Result<()> {
    let built = cache_dir(root).join("built");
    let lookup: Lookup = serde_json::from_slice(&fs::read(built.join("audio-lookup.json"))?)?;
    validate(
        &lookup,
        usize::try_from(fs::metadata(built.join("audio.data"))?.len())?,
    )?;
    let output = root.join("crates/zipeek-web/static");
    fs::create_dir_all(output.join("notices"))?;
    for (source, destination) in [
        ("audio.data", "audio.data"),
        ("audio-cmn.txt", "notices/audio-cmn.txt"),
        ("audio-lookup.json", "audio-lookup.json"),
    ] {
        let destination = output.join(destination);
        let temporary = destination.with_extension("installing");
        fs::copy(built.join(source), &temporary)?;
        fs::rename(temporary, destination)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filename_namespaces_and_umlaut_are_preserved() {
        assert_eq!(
            recording_key("24k-abr/hsk/cmn-行.mp3").unwrap(),
            (false, "行".into())
        );
        assert_eq!(
            recording_key("24k-abr/syllabs/cmn-lü4.mp3").unwrap(),
            (true, "lv4".into())
        );
        assert!(recording_key("24k-abr/syllabs/cmn-../a.mp3").is_err());
    }
    #[test]
    fn prefixed_syllables_use_canonical_lookup_keys() {
        assert_eq!(
            recording_key("24k-abr/syllabs/cmn-_hm1.mp3").unwrap(),
            (true, "hm1".into())
        );
        assert_eq!(
            recording_key("24k-abr/syllabs/cmn-_hng5.mp3").unwrap(),
            (true, "hng5".into())
        );
        for name in ["__hm1", "h_m1", "_", "_1", "_hm0", "_hm6"] {
            assert!(recording_key(&format!("24k-abr/syllabs/cmn-{name}.mp3")).is_err());
        }
    }
    #[test]
    fn prefixed_syllable_collisions_are_rejected() {
        let a = GitObjectId::parse(&"a".repeat(40)).unwrap();
        let b = GitObjectId::parse(&"b".repeat(40)).unwrap();
        let objects = BTreeMap::from([
            (String::from("24k-abr/hsk/cmn-行.mp3"), a.clone()),
            (String::from("24k-abr/syllabs/cmn-_hm1.mp3"), a.clone()),
            (String::from("24k-abr/syllabs/cmn-hm1.mp3"), b.clone()),
        ]);
        let mut output = Vec::new();
        let error = pack(
            objects,
            "a".repeat(40),
            |_| Ok(vec![0xff, 0xf3, 0x40, 0, 1]),
            &mut output,
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "Conflicting audio key hm1");
    }
    #[test]
    fn word_recordings_do_not_assume_polyphonic_identity() {
        let words = BTreeMap::from([("行".into(), [0, 4]), ("你好".into(), [4, 4])]);
        let readings = word_readings(
            "行 行 [xing2] /go/\n行 行 [hang2] /row/\n你好 你好 [ni3 hao3] /hello/",
            &words,
        );
        assert_eq!(
            readings["行"],
            BTreeSet::from(["xing2".into(), "hang2".into()])
        );
        assert_eq!(readings["你好"], BTreeSet::from(["ni3hao3".into()]));
    }
    #[test]
    fn pack_deduplicates_and_reconstructs_clips() {
        let a = GitObjectId::parse(&"a".repeat(40)).unwrap();
        let b = GitObjectId::parse(&"b".repeat(40)).unwrap();
        let objects = BTreeMap::from([
            (String::from("24k-abr/hsk/cmn-行.mp3"), a.clone()),
            (String::from("24k-abr/hsk/cmn-走.mp3"), a.clone()),
            (String::from("24k-abr/syllabs/cmn-xing2.mp3"), b),
        ]);
        let mut output = Vec::new();
        let lookup = pack(
            objects,
            "a".repeat(40),
            |id| Ok(vec![0xff, 0xf3, 0x40, 0, if id == &a { 1 } else { 2 }]),
            &mut output,
        )
        .unwrap();
        assert_eq!(lookup.words["行"], lookup.words["走"]);
        assert_eq!(lookup.byte_length, 10);
        let [start, length] = lookup.syllables["xing2"];
        assert_eq!(&output[start..start + length], &[0xff, 0xf3, 0x40, 0, 2]);
        assert!(validate(&lookup, 9).is_err());
    }
}
