use crate::jsonl;
use std::{fs, path::Path};

use serde_json::{Value, json};

use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error, publish_new},
};

use super::{
    CorpusError,
    corpus::workspace::Workspace,
    proposal::{Batch, invalid},
};

pub fn upgrade(root: &Path, output: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::open(root, data, sources)?;
    let _lock = workspace.lock()?;
    let output = workspace.candidate_output(output, data, sources)?;
    if output.starts_with(&workspace.root) {
        return Err(invalid(
            "upgrade output must be outside the original workspace",
        ));
    }
    fs::create_dir(&output).map_err(|source| io_error(&output, source))?;
    copy_tree(&workspace.baseline(), &output.join("baseline"))?;
    fs::copy(
        workspace.root.join("reconciliation.json"),
        output.join("reconciliation.json"),
    )
    .map_err(|source| io_error(&output, source))?;
    let windows = output.join("windows");
    fs::create_dir(&windows).map_err(|source| io_error(&windows, source))?;
    let mut upgraded = 0usize;
    for range in workspace.ranges() {
        let original = range.path(&workspace);
        if !original
            .try_exists()
            .map_err(|source| io_error(&original, source))?
        {
            break;
        }
        check_original_completion(&original)?;
        let name = original
            .file_name()
            .ok_or_else(|| invalid("window path lacks a name"))?;
        let destination = windows.join(name);
        copy_tree(&original, &destination)?;
        for item in fs::read_dir(&original).map_err(|source| io_error(&original, source))? {
            let item = item.map_err(|source| io_error(&original, source))?;
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                return Err(invalid("workspace filename is not UTF-8"));
            };
            if name == "batch.json"
                || (name.starts_with("record-")
                    && name.ends_with(".json")
                    && name.trim_end_matches(".json").split('-').count() == 2)
            {
                let path = item.path();
                let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
                let mut value: Value =
                    serde_json::from_slice(&bytes).map_err(|source| json_error(&path, source))?;
                if name == "batch.json" {
                    upgrade_batch(&mut value)?;
                } else if value["status"] == "proposed" {
                    upgrade_proposal(&mut value["proposal"])?;
                } else if value["status"] == "deferred" {
                    upgrade_reason(&mut value["reason"])?;
                }
                let bytes =
                    serde_json::to_vec_pretty(&value).map_err(CompilerError::Serialization)?;
                fs::write(destination.join(name), &bytes)
                    .map_err(|source| io_error(&destination, source))?;
                upgraded += 1;
            }
        }
        let complete_path = destination.join("complete.json");
        if complete_path
            .try_exists()
            .map_err(|source| io_error(&complete_path, source))?
        {
            let mut completion: Value = jsonl::read_json(&complete_path)?;
            if let Some(deferred) = completion["deferred"].as_array_mut() {
                for record in deferred {
                    upgrade_reason(&mut record["reason"])?;
                }
            }
            let batch_path = destination.join("batch.json");
            if batch_path
                .try_exists()
                .map_err(|source| io_error(&batch_path, source))?
            {
                completion["batch_sha256"] = json!(sha256_hex(
                    &fs::read(&batch_path).map_err(|source| io_error(&batch_path, source))?
                ));
            }
            fs::write(
                &complete_path,
                serde_json::to_vec_pretty(&completion).map_err(CompilerError::Serialization)?,
            )
            .map_err(|source| io_error(&complete_path, source))?;
        }
    }
    workspace.ensure_active(data)?;
    let manifest = fs::read(workspace.root.join("corpus.json"))
        .map_err(|source| io_error(&workspace.root, source))?;
    publish_new(&output.join("corpus.json"), &manifest)?;
    Ok(
        json!({"status":"workspace_upgraded_pending_review", "original":workspace.root,"output":output,
        "rewritten_proposal_files":upgraded,"original_workspace_modified":false,
        "review_digest_changed":true,"stage_fingerprints_preserved":true,"candidate_journal_rebuilt_on_resume":true}),
    )
}

fn check_original_completion(directory: &Path) -> Result<()> {
    let path = directory.join("complete.json");
    if !path
        .try_exists()
        .map_err(|source| io_error(&path, source))?
    {
        return Ok(());
    }
    let completion: Value = jsonl::read_json(&path)?;
    if completion["version"].as_u64() != Some(2) {
        return Err(CorpusError::ChangedBatch { path }.into());
    }
    for (name, field) in [("run.json", "run_sha256"), ("batch.json", "batch_sha256")] {
        let path = directory.join(name);
        let expected = &completion[field];
        if expected.is_null()
            && !path
                .try_exists()
                .map_err(|source| io_error(&path, source))?
        {
            continue;
        }
        let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
        if expected.as_str() != Some(sha256_hex(&bytes).as_str()) {
            return Err(CorpusError::ChangedBatch { path }.into());
        }
    }
    Ok(())
}

pub(super) fn upgrade_batch(value: &mut Value) -> Result<()> {
    let entries = value["entries"]
        .as_array_mut()
        .ok_or_else(|| invalid("upgrade requires a proposal batch"))?;
    for proposal in entries {
        upgrade_proposal(proposal)?;
    }
    serde_json::from_value::<Batch>(value.clone()).map_err(CompilerError::ProposalDecode)?;
    Ok(())
}

fn upgrade_proposal(value: &mut Value) -> Result<()> {
    let fields = value
        .as_object_mut()
        .ok_or_else(|| invalid("upgrade requires a proposal object"))?;
    for field in ["difficulty", "examples"] {
        let original = fields
            .get(field)
            .ok_or_else(|| invalid(format!("upgrade proposal lacks {field}")))?;
        if original.get("status").is_none() {
            if (field == "difficulty" && !original.is_object())
                || (field == "examples" && !original.is_array())
            {
                return Err(invalid(
                    "unsupported proposal format; original workspace retained",
                ));
            }
            let complete = json!({"status":"complete","value":original});
            fields.insert(field.into(), complete);
        }
    }
    Ok(())
}

fn upgrade_reason(reason: &mut Value) -> Result<()> {
    if reason["kind"] == "model_repair_exhausted" && reason.get("detail").is_some() {
        *reason = json!({"kind":"unclassified_model_rejection"});
    }
    if reason["kind"] == "hsk_evidence" && reason.get("detail").is_some() {
        return Err(invalid(
            "HSK deferral has no stable source identities; review it before workspace upgrade",
        ));
    }
    Ok(())
}

fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir(destination).map_err(|error| io_error(destination, error))?;
    for item in fs::read_dir(source).map_err(|error| io_error(source, error))? {
        let item = item.map_err(|error| io_error(source, error))?;
        let path = item.path();
        let metadata = fs::symlink_metadata(&path).map_err(|error| io_error(&path, error))?;
        if metadata.file_type().is_symlink() {
            return Err(invalid("workspace upgrade refuses symlinks"));
        }
        if item
            .file_name()
            .to_str()
            .is_some_and(|name| name.ends_with(".lock") || name.starts_with(".zipeek-refine-"))
        {
            continue;
        }
        let target = destination.join(item.file_name());
        if metadata.is_dir() {
            copy_tree(&path, &target)?;
        } else if metadata.is_file() {
            fs::copy(&path, &target).map_err(|error| io_error(&path, error))?;
        } else {
            return Err(invalid(
                "workspace upgrade requires ordinary files and directories",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{upgrade_batch, upgrade_reason};
    use serde_json::json;

    #[test]
    fn explicit_proposal_upgrade_preserves_complete_values_and_lexical_payload() {
        let original = json!({"baseline":{"canonical_sha256":"fixture","source_sha256":{}},"entries":[{
            "entry":{"simplified":"犯怵","traditional":"犯怵","pinyin":"fan4 chu4"},"editorial_note":"fixture",
            "difficulty":{"framework_id":"fixture","version":1,"scores":{},"rationale":{}},"examples":[]}]});
        let mut upgraded = original.clone();
        upgrade_batch(&mut upgraded).unwrap();
        assert_eq!(
            upgraded["entries"][0]["entry"],
            original["entries"][0]["entry"]
        );
        assert_eq!(
            upgraded["entries"][0]["difficulty"]["value"],
            original["entries"][0]["difficulty"]
        );
        assert_eq!(
            upgraded["entries"][0]["examples"],
            json!({"status":"complete","value":[]})
        );
        let once = upgraded.clone();
        upgrade_batch(&mut upgraded).unwrap();
        assert_eq!(upgraded, once);
        let mut unknown = original;
        unknown["entries"][0]["difficulty"] = json!(null);
        assert!(upgrade_batch(&mut unknown).is_err());
    }

    #[test]
    fn historical_rejection_is_not_guessed_to_be_a_lexical_failure() {
        let mut reason = json!({"kind":"model_repair_exhausted","detail":"arbitrary diagnostic"});
        upgrade_reason(&mut reason).unwrap();
        assert_eq!(reason, json!({"kind":"unclassified_model_rejection"}));
        assert!(
            upgrade_reason(
                &mut json!({"kind":"hsk_evidence","detail":"missing stable record identities"})
            )
            .is_err()
        );
    }
}
