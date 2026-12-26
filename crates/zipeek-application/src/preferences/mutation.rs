use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Preferences;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreferenceChange {
    pub path: Vec<String>,
    pub expected: Value,
    pub value: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreferenceSnapshot {
    pub revision: u64,
    pub preferences: Preferences,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreferenceCommit {
    pub snapshot: PreferenceSnapshot,
    pub error: Option<String>,
    pub changed: bool,
}

pub fn preference_changes(
    before: &Preferences,
    after: &Preferences,
) -> Result<Vec<PreferenceChange>, serde_json::Error> {
    let mut changes = Vec::new();
    collect_changes(
        &serde_json::to_value(before)?,
        &serde_json::to_value(after)?,
        &mut Vec::new(),
        &mut changes,
    );
    Ok(changes)
}

fn collect_changes(
    before: &Value,
    after: &Value,
    path: &mut Vec<String>,
    changes: &mut Vec<PreferenceChange>,
) {
    if before == after {
        return;
    }
    if !atomic_preference(path)
        && let (Some(before), Some(after)) = (before.as_object(), after.as_object())
    {
        for key in before.keys().chain(after.keys()).collect::<std::collections::BTreeSet<_>>() {
            let value = after.get(key).unwrap_or(&Value::Null);
            path.push(key.clone());
            collect_changes(
                before.get(key).unwrap_or(&Value::Null),
                value,
                path,
                changes,
            );
            path.pop();
        }
    } else {
        changes.push(PreferenceChange {
            path: path.clone(),
            expected: before.clone(),
            value: after.clone(),
        });
    }
}

fn atomic_preference(path: &[String]) -> bool {
    path.len() == 1 && matches!(path[0].as_str(), "ai_provider_preference" | "primary_geometry")
}

pub fn apply_preference_changes(
    preferences: &Preferences,
    changes: &[PreferenceChange],
) -> Result<Preferences, String> {
    if changes.len() > 256 {
        return Err("Too many preference changes".into());
    }
    let mut value = serde_json::to_value(preferences).map_err(|error| error.to_string())?;
    for change in changes {
        if change.path.is_empty() || change.path.len() > 8 {
            return Err("Invalid preference path".into());
        }
        if matches!(change.path[0].as_str(), "ai_provider_preference" | "primary_geometry") && !atomic_preference(&change.path) {
            return Err("AI provider changes must identify the complete provider value".into());
        }
        if change.path.len() == 2 && change.path[0] == "practice_profiles" {
            let profiles = value.get_mut("practice_profiles").and_then(Value::as_object_mut).ok_or("Invalid profile preferences")?;
            let key = &change.path[1];
            if profiles.get(key).unwrap_or(&Value::Null) != &change.expected { return Err("Practice profile changed in another operation; refresh and retry".into()); }
            if change.value.is_null() { profiles.remove(key); } else if change.value.is_string() { profiles.insert(key.clone(), change.value.clone()); } else { return Err("Invalid stored practice profile".into()); }
            continue;
        }
        let mut target = &mut value;
        for key in &change.path {
            target = target
                .as_object_mut()
                .and_then(|object| object.get_mut(key))
                .ok_or("Unknown preference field")?;
        }
        if target.is_object() && !atomic_preference(&change.path) {
            return Err("Preference mutations must identify individual fields".into());
        }
        if *target != change.expected {
            return Err("Preference changed in another operation; refresh and retry".into());
        }
        *target = change.value.clone();
    }
    let preferences: Preferences = serde_json::from_value(value)
        .map_err(|error| format!("Invalid preference mutation: {error}"))?;
    preferences.validate()?;
    Ok(preferences)
}
