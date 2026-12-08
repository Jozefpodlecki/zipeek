use std::{env, fs::{self, File, OpenOptions}, path::{Path, PathBuf}};
use zipeek_db::native::Connection;
use super::{execute_json, open_dictionary_connection};

pub struct OperationalDictionary {
    pub connection: Connection,
    pub lock: Option<File>,
    pub writable: bool,
    pub notice: Option<String>,
}

fn base(connection: Connection, notice: Option<String>) -> OperationalDictionary {
    OperationalDictionary {connection,lock:None,writable:false,notice}
}

fn fingerprint(connection: &Connection) -> Result<String, String> {
    let rows = execute_json(connection,"SELECT sha256(concat_ws('|', (SELECT string_agg(sha256, '|' ORDER BY id) FROM lexical_source_snapshots), (SELECT string_agg(concat_ws('|', dictionary_sha256,category_sha256,grammar_sha256), '|' ORDER BY dictionary_sha256) FROM lexical_metadata), (SELECT max(version)::VARCHAR FROM dictionary_schema), (SELECT count(*)::VARCHAR FROM lexical_entries), (SELECT count(*)::VARCHAR FROM lexical_senses))) AS fingerprint",&[])?;
    rows.first().and_then(|row| row["fingerprint"].as_str()).map(str::to_owned).ok_or_else(|| "Dictionary baseline fingerprint is missing".into())
}

pub fn open(source: &Path) -> Result<OperationalDictionary, String> {
    let baseline = open_dictionary_connection(source,false)?;
    if !cfg!(debug_assertions) { return Ok(base(baseline,None)); }
    let destination = env::var_os("ZIPEEK_OPERATIONAL_DICTIONARY").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/lexical-refinement/operational.duckdb"));
    if matches!(env::var("ZIPEEK_REFINEMENT_ENABLED").as_deref(), Ok("0" | "false")) {
        return Ok(base(baseline, Some("Development refinement is disabled".into())));
    }
    if !contract_valid(&baseline) { return Ok(base(baseline, Some("Dictionary schema is incompatible; install a current baseline".into()))); }
    let parent = destination.parent().ok_or("Operational dictionary has no parent directory")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(destination.with_extension("lock")).map_err(|error| error.to_string())?;
    if lock.try_lock().is_err() { return Ok(base(baseline,Some("Another process owns the operational dictionary; background refinement is unavailable".into()))); }
    let expected = fingerprint(&baseline)?;
    let marker = destination.with_extension("base-sha256");
    if destination.exists() {
        let previous = fs::read_to_string(&marker).map_err(|error| error.to_string());
        if previous.as_deref() != Ok(expected.as_str()) {
            return Ok(base(baseline,Some(format!("The operational dictionary at {} belongs to a different baseline. It has been retained with all refinement history. Export or review that database before explicitly replacing it",destination.display()))));
        }
    } else {
        if marker.exists() { return Ok(base(baseline,Some("An incomplete operational dictionary publication needs explicit recovery; the original dictionary remains usable".into()))); }
        let temporary = destination.with_extension(format!("{}.building",std::process::id()));
        if temporary.exists() { return Ok(base(baseline,Some("A previous operational dictionary staging file needs review".into()))); }
        fs::copy(source,&temporary).map_err(|error| error.to_string())?;
        File::open(&temporary).and_then(|file| file.sync_all()).map_err(|error| error.to_string())?;
        use std::io::Write;
        let mut marker_file = OpenOptions::new().write(true).create_new(true).open(&marker).map_err(|error| error.to_string())?;
        marker_file.write_all(expected.as_bytes()).and_then(|()| marker_file.sync_all()).map_err(|error| error.to_string())?;
        fs::rename(&temporary,&destination).map_err(|error| error.to_string())?;
    }
    drop(baseline);
    Ok(OperationalDictionary {connection:open_dictionary_connection(&destination,true)?,lock:Some(lock),writable:true,notice:None})
}

pub fn contract_valid(connection: &Connection) -> bool {
    use zipeek_db::dictionary::DictionarySchema;
    [DictionarySchema::structure_query(), DictionarySchema::version_query()].into_iter().all(|sql| {
        execute_json(connection, &sql, &[]).ok().and_then(|rows| rows.first().and_then(|row| row["mismatches"].as_u64())) == Some(0)
    })
}
