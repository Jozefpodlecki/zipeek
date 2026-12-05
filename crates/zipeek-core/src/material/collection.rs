use std::collections::BTreeSet;

use super::Revision;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionError {
    InvalidName,
    TooManyMembers,
    DuplicateMember,
    RevisionExhausted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection<I, M> {
    id: I,
    name: String,
    revision: Revision,
    members: Vec<M>,
}

impl<I, M: Ord> Collection<I, M> {
    pub const MAX_MEMBERS: usize = 1000;

    pub fn new(
        id: I,
        name: &str,
        revision: Revision,
        members: Vec<M>,
    ) -> Result<Self, CollectionError> {
        let name = Self::validated_name(name)?;
        if members.len() > Self::MAX_MEMBERS {
            return Err(CollectionError::TooManyMembers);
        }
        if members.iter().collect::<BTreeSet<_>>().len() != members.len() {
            return Err(CollectionError::DuplicateMember);
        }
        Ok(Self {
            id,
            name,
            revision,
            members,
        })
    }

    fn validated_name(name: &str) -> Result<String, CollectionError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err(CollectionError::InvalidName);
        }
        Ok(name.to_owned())
    }

    pub fn id(&self) -> &I {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn members(&self) -> &[M] {
        &self.members
    }

    pub fn rename(&mut self, name: &str) -> Result<bool, CollectionError> {
        let name = Self::validated_name(name)?;
        if name == self.name {
            return Ok(false);
        }
        self.revision = self
            .revision
            .next()
            .ok_or(CollectionError::RevisionExhausted)?;
        self.name = name;
        Ok(true)
    }

    pub fn add(&mut self, member: M) -> Result<bool, CollectionError> {
        if self.members.contains(&member) {
            return Ok(false);
        }
        if self.members.len() >= Self::MAX_MEMBERS {
            return Err(CollectionError::TooManyMembers);
        }
        self.revision = self
            .revision
            .next()
            .ok_or(CollectionError::RevisionExhausted)?;
        self.members.push(member);
        Ok(true)
    }

    pub fn remove(&mut self, member: &M) -> Result<bool, CollectionError> {
        let Some(index) = self.members.iter().position(|item| item == member) else {
            return Ok(false);
        };
        self.revision = self
            .revision
            .next()
            .ok_or(CollectionError::RevisionExhausted)?;
        self.members.remove(index);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_membership_is_idempotent_and_revisioned() {
        let mut collection = Collection::new(1, " Travel ", Revision::INITIAL, vec![2, 1]).unwrap();
        assert_eq!(collection.name(), "Travel");
        assert_eq!(collection.add(2), Ok(false));
        assert_eq!(collection.revision(), Revision::INITIAL);
        assert_eq!(collection.add(3), Ok(true));
        assert_eq!(collection.members(), &[2, 1, 3]);
        assert_eq!(collection.remove(&1), Ok(true));
        assert_eq!(collection.revision().get(), 3);
        assert_eq!(collection.members(), &[2, 3]);
    }

    #[test]
    fn invalid_changes_do_not_mutate_collection() {
        let mut collection =
            Collection::new(1, "Travel", Revision::new(u64::MAX).unwrap(), vec![2]).unwrap();
        let before = collection.clone();
        assert_eq!(collection.add(3), Err(CollectionError::RevisionExhausted));
        assert_eq!(collection.rename(""), Err(CollectionError::InvalidName));
        assert_eq!(collection, before);
        assert_eq!(
            Collection::new(1, "Travel", Revision::INITIAL, vec![1, 1]),
            Err(CollectionError::DuplicateMember)
        );
    }
}
