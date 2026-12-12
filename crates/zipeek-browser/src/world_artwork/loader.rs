use super::{ArtworkError, WorldArtwork, validation::parse};
use crate::document::AssetPath;
use crate::http::{CachePolicy, RequestCancellation, ResponseLimit};
use crate::static_assets::{AssetError, StaticAssetClient};
use std::{collections::BTreeSet, str::FromStr};

const WORLD_ASSET: &str = "courses/world.svg";
const WORLD_LIMIT: ResponseLimit = ResponseLimit::bytes(16 * 1024 * 1024);

#[derive(Clone, Debug, PartialEq)]
pub struct WorldArtworkLoader(StaticAssetClient);

impl WorldArtworkLoader {
    pub fn new(assets: StaticAssetClient) -> Self {
        Self(assets)
    }

    pub async fn load<I: FromStr + Ord>(
        &self,
        identities: &BTreeSet<I>,
        cache: CachePolicy,
        cancellation: &RequestCancellation,
    ) -> Result<WorldArtwork, ArtworkError> {
        let path: AssetPath = WORLD_ASSET.parse().map_err(AssetError::Path)?;
        let text = self.0.text(&path, cache, WORLD_LIMIT, cancellation).await?;
        cancellation
            .require_active()
            .map_err(ArtworkError::Transport)?;
        parse(&text, identities)
    }
}
