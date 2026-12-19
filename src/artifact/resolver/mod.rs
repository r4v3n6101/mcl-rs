use std::error::Error;

use super::{Artifact, FileSpec};

pub trait Resolver {
    type Storage: AsRef<[u8]> + Send + Sync;
    type Error: Error;

    #[allow(async_fn_in_trait)]
    async fn resolve<K: Artifact>(
        &self,
        file: &FileSpec<'_, K>,
    ) -> Result<Self::Storage, Self::Error>;
}
