use std::error::Error;

use crate::data::ArtifactFileSpec;

pub trait Resolver {
    type Storage: AsRef<[u8]> + Send + Sync;
    type Error: Error;

    #[allow(async_fn_in_trait)]
    async fn resolve(&self, file: &ArtifactFileSpec<'_>) -> Result<Self::Storage, Self::Error>;
}
