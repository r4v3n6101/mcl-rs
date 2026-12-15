use std::cell::OnceCell;

use thiserror::Error;

use super::{
    Artifact, DecodeError, FileParams, FileSpec, JvmArtifactSpec, VersionInfoFileSpec,
    config::GlobalConfig, resolver::Resolver,
};

pub use view::View;
pub use visitor::{Decision, Visitor};

mod view;
mod visitor;

pub type WalkResult<R> = Result<(), WalkError<<R as Resolver>::Error>>;

#[derive(Error, Debug)]
pub enum WalkError<E> {
    #[error("failed to resolve file")]
    Resolve(E),
    #[error("failed to decode file")]
    Decode(DecodeError),
}

pub struct Walker<'a, R, G, V> {
    pub resolver: &'a R,
    pub config: &'a G,
    pub visitor: &'a mut V,
}

pub trait Walk<G> {
    #[allow(async_fn_in_trait)]
    async fn walk<R: Resolver, V: Visitor>(&self, w: &mut Walker<'_, R, G, V>) -> WalkResult<R>;
}

impl<G> Walk<G> for ! {
    async fn walk<R: Resolver, V: Visitor>(&self, _: &mut Walker<'_, R, G, V>) -> WalkResult<R> {
        match *self {}
    }
}

impl<'p, P: FileParams<'p>, G> Walk<G> for FileSpec<'p, P>
where
    for<'a, 'b> P::Body<'b>: Artifact<'a, P, Dependency: Walk<G>>,
    for<'a, 'b> &'a G: Into<<P::Body<'b> as Artifact<'a, P>>::Config>,
{
    async fn walk<R: Resolver, V: Visitor>(&self, w: &mut Walker<'_, R, G, V>) -> WalkResult<R> {
        if !w.visitor.knock(self) {
            return Ok(());
        }

        let bytes = w.resolver.resolve(self).await.map_err(WalkError::Resolve)?;

        let artifact = {
            let view = View {
                params: &self.params,
                source: &self.source,
                bytes: bytes.as_ref(),
                body: OnceCell::new(),
            };

            if let Decision::Stop = w.visitor.visit(&view) {
                return Ok(());
            }

            view.into_artifact().map_err(WalkError::Decode)?
        };

        for child in artifact.provides(&self.params, w.config.into()) {
            child.walk(w).await?;
        }

        Ok(())
    }
}

impl<G> Walk<G> for VersionInfoFileSpec<'_>
where
    for<'a> &'a G: GlobalConfig<'a>,
{
    async fn walk<R: Resolver, V: Visitor>(&self, w: &mut Walker<'_, R, G, V>) -> WalkResult<R> {
        match self {
            Self::AssetIndex(s) => s.walk(w).await,
            Self::ClientJar(s) => s.walk(w).await,
            Self::ServerJar(s) => s.walk(w).await,
            Self::LoggingConfig(s) => s.walk(w).await,
            Self::JarLibrary(s) => s.walk(w).await,
            Self::NativeLibrary(s) => s.walk(w).await,
        }
    }
}

impl<G> Walk<G> for JvmArtifactSpec<'_>
where
    for<'a> &'a G: GlobalConfig<'a>,
{
    async fn walk<R: Resolver, V: Visitor>(&self, w: &mut Walker<'_, R, G, V>) -> WalkResult<R> {
        match self {
            Self::File(s) => return s.walk(w).await,
            Self::Directory { path } => w.visitor.directory(path),
            Self::Symlink { path, target } => w.visitor.symlink(path, target),
        }

        Ok(())
    }
}
