use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// An empty selection means all installed patterns. Explicit IDs are checked
/// against the installed dictionary when material is resolved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrammarSelection {
    ids: BTreeSet<u32>,
}

impl GrammarSelection {
    pub fn all(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn contains(&self, id: u32) -> bool {
        self.ids.contains(&id)
    }

    pub fn toggle(&self, id: u32) -> Self {
        let mut next = self.clone();
        if !next.ids.remove(&id) && id <= i32::MAX as u32 {
            next.ids.insert(id);
        }
        next
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn valid(&self) -> bool {
        self.ids.iter().all(|id| *id <= i32::MAX as u32)
    }

    pub fn resolve<'a, T>(
        &self,
        catalogue: &'a [T],
        identity: impl Fn(&T) -> u32,
    ) -> Result<Vec<&'a T>, String> {
        if !self.valid() {
            return Err("Invalid grammar selection".to_owned());
        }
        let mut eligible = catalogue.iter()
            .filter(|entry| self.all() || self.contains(identity(entry)))
            .collect::<Vec<_>>();
        eligible.sort_by_key(|entry| identity(entry));
        if eligible.windows(2).any(|pair| identity(pair[0]) == identity(pair[1])) {
            return Err("Duplicate grammar pattern identity".to_owned());
        }
        if !self.all() && eligible.len() != self.len() {
            return Err("Selected grammar patterns are missing from the installed dictionary".to_owned());
        }
        Ok(eligible)
    }

    pub fn pick<'a, T>(
        &self,
        catalogue: &'a [T],
        identity: impl Fn(&T) -> u32,
        seed: u64,
    ) -> Result<&'a T, String> {
        let eligible = self.resolve(catalogue, identity)?;
        if eligible.is_empty() {
            return Err("No eligible grammar patterns".to_owned());
        }
        Ok(eligible[(seed % eligible.len() as u64) as usize])
    }

    /// Replay validates a persisted target against explicit selection. The
    /// all-pattern pool is dictionary-backed and resolved at generation time.
    pub fn accepts_target(&self, id: u32, seed: u64) -> bool {
        self.valid() && id <= i32::MAX as u32 && (self.all()
            || self.ids.iter().nth((seed % self.ids.len() as u64) as usize) == Some(&id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_sparse_large_ids_and_rejects_missing_ids() {
        let selection = GrammarSelection::default().toggle(100_000).toggle(0);
        let catalogue = [100_000, 42, 0];
        assert_eq!(selection.resolve(&catalogue, |id| *id).unwrap(), vec![&0, &100_000]);
        assert_eq!(selection.pick(&catalogue, |id| *id, 1).unwrap(), &100_000);
        assert!(selection.resolve(&[0], |id| *id).is_err());
        assert!(selection.accepts_target(100_000, 1));
        assert!(!selection.accepts_target(0, 1));
    }
}
