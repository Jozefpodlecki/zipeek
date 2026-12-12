use super::super::{WorldSetLink, artwork::FeatureIdentities};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use zipeek_core::material::{WorldFeature, WorldFeatureId, WorldRegion};
use zipeek_services::dictionary::DbError;

#[derive(Clone, PartialEq)]
pub struct WorldInventory {
    pub regions: Vec<WorldRegion>,
    pub features: Rc<[WorldFeature]>,
    pub feature_identities: FeatureIdentities,
    pub links: Vec<WorldSetLink>,
}

impl WorldInventory {
    pub fn new(
        regions: Vec<WorldRegion>,
        features: Vec<WorldFeature>,
        links: Vec<WorldSetLink>,
    ) -> Result<Self, DbError> {
        let identities = features
            .iter()
            .map(|feature| feature.id.clone())
            .collect::<BTreeSet<_>>();
        if identities.len() != features.len() {
            return Err(DbError::Decode(
                "Duplicate geographical feature identity".into(),
            ));
        }
        let mut counts = BTreeMap::new();
        let mut associations = BTreeSet::new();
        for link in &links {
            if !identities.contains(&link.feature_id)
                || !associations.insert((&link.feature_id, &link.set_id))
            {
                return Err(DbError::Decode(
                    "Invalid geographical material association".into(),
                ));
            }
            *counts.entry(&link.feature_id).or_insert(0_u32) += 1;
        }
        if features.iter().any(|feature| {
            counts.get(&feature.id).copied().unwrap_or_default() != feature.set_count
        }) {
            return Err(DbError::Decode(
                "Geographical material counts differ from inventory".into(),
            ));
        }
        let region_ids = regions
            .iter()
            .map(|region| &region.id)
            .collect::<BTreeSet<_>>();
        if region_ids.len() != regions.len()
            || features
                .iter()
                .any(|feature| !region_ids.contains(&feature.region_id))
        {
            return Err(DbError::Decode(
                "Invalid geographical region inventory".into(),
            ));
        }
        Ok(Self {
            regions,
            features: features.into(),
            feature_identities: Rc::new(identities),
            links,
        })
    }

    pub fn feature(&self, identity: &WorldFeatureId) -> Option<&WorldFeature> {
        self.features.iter().find(|feature| &feature.id == identity)
    }
}
