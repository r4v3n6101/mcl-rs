use std::error::Error;

use super::FileSpec;

pub trait Resolver {
    type Storage: AsRef<[u8]> + Send + Sync;
    type Error: Error;

    #[allow(async_fn_in_trait)]
    async fn resolve<P>(&self, file: &FileSpec<'_, P>) -> Result<Self::Storage, Self::Error>;
}
