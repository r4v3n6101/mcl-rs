use std::cell::OnceCell;

use serde::Deserialize;
use serde_json::Error as JsonError;
use thiserror::Error;
use typewit::MakeTypeWitness;
use zip::result::ZipError;

use crate::{
    data::{
        Artifact, ArtifactFileSpec, ArtifactKind, ArtifactSpec, AssetIndexParams, AssetParams,
        ClientJarParams, JarLibraryParams, JvmFileParams, JvmInfoParams, JvmManifestParams,
        LoggingConfigParams, NativeFileParams, NativesArchiveParams, ServerJarParams,
        VersionInfoParams, VersionManifestParams,
        config::GlobalConfig,
        mojang::{AssetIndex, JvmInfo, JvmManifest, VersionInfo, VersionManifest},
        other::{JustFile, ZippedNatives},
    },
    resolver::Resolver,
};

type TraverseResult<A> = Result<A, TraverseError>;

typewit::simple_type_witness! {
    pub enum ViewWitness<'a> {
        VersionManifest = ArtifactView<'a, VersionManifest<'a>, VersionManifestParams>,
        VersionInfo = ArtifactView<'a, VersionInfo<'a>, VersionInfoParams<'a>>,

        AssetIndex = ArtifactView<'a, AssetIndex<'a>, AssetIndexParams<'a>>,
        Asset = ArtifactView<'a, JustFile, AssetParams<'a>>,

        ClientJar = ArtifactView<'a, JustFile, ClientJarParams<'a>>,
        ServerJar = ArtifactView<'a, JustFile, ServerJarParams<'a>>,
        LoggingConfig = ArtifactView<'a, JustFile, LoggingConfigParams<'a>>,

        JarLibrary = ArtifactView<'a, JustFile, JarLibraryParams<'a>>,
        NativesArchive = ArtifactView<'a, ZippedNatives<'a>, NativesArchiveParams<'a>>,
        NativeFile = ArtifactView<'a, JustFile, NativeFileParams<'a>>,

        JvmManifest = ArtifactView<'a, JvmManifest<'a>, JvmManifestParams>,
        JvmInfo = ArtifactView<'a, JvmInfo<'a>, JvmInfoParams<'a>>,
        JvmFile = ArtifactView<'a, JustFile, JvmFileParams<'a>>,
    }
}

pub struct ArtifactView<'a, A, P> {
    pub bytes: &'a [u8],
    pub params: &'a P,

    init: fn(&'a [u8]) -> TraverseResult<A>,
    artifact: OnceCell<TraverseResult<A>>,
}

impl<'a, A, P> ArtifactView<'a, A, P> {
    fn new(bytes: &'a [u8], params: &'a P, init: fn(&'a [u8]) -> TraverseResult<A>) -> Self {
        Self {
            bytes,
            params,
            init,
            artifact: OnceCell::new(),
        }
    }

    pub fn artifact(&self) -> &TraverseResult<A> {
        self.artifact.get_or_init(|| (self.init)(self.bytes))
    }

    pub fn into_artifact(self) -> TraverseResult<A> {
        self.artifact
            .into_inner()
            .unwrap_or_else(|| (self.init)(self.bytes))
    }
}

impl<'a, A, P> ArtifactView<'a, A, P>
where
    A: Deserialize<'a>,
{
    pub fn from_json(bytes: &'a [u8], params: &'a P) -> Self {
        Self::new(bytes, params, |bytes| {
            serde_json::from_slice::<A>(bytes).map_err(TraverseError::Json)
        })
    }
}

impl<'a, P> ArtifactView<'a, JustFile, P> {
    pub fn from_file(bytes: &'a [u8], params: &'a P) -> Self {
        Self::new(bytes, params, |_| Ok(JustFile))
    }
}

impl<'a, P> ArtifactView<'a, ZippedNatives<'a>, P> {
    pub fn from_archive(bytes: &'a [u8], params: &'a P) -> Self {
        Self::new(bytes, params, |bytes| {
            ZippedNatives::new(bytes).map_err(TraverseError::Zip)
        })
    }
}

pub trait Visitor: Sized {
    #[allow(async_fn_in_trait)]
    async fn traverse<G>(
        &mut self,
        resolver: &impl Resolver,
        config: &G,
        start: ArtifactSpec<'_>,
    ) -> TraverseResult<()>
    where
        for<'g> &'g G: GlobalConfig<'g>,
    {
        match start {
            ArtifactSpec::File(ref spec @ ArtifactFileSpec { ref kind, .. }) => {
                let bytes = resolver.resolve(spec).await.unwrap();
                let bytes = bytes.as_ref();
                match kind {
                    ArtifactKind::VersionManifest(params) => {
                        traverse_json::<VersionManifest, _>(self, resolver, config, bytes, params)
                            .await
                    }
                    ArtifactKind::VersionInfo(params) => {
                        traverse_json::<VersionInfo, _>(self, resolver, config, bytes, params).await
                    }
                    ArtifactKind::AssetIndex(params) => {
                        traverse_json::<AssetIndex, _>(self, resolver, config, bytes, params).await
                    }
                    ArtifactKind::Asset(params) => traverse_file(self, bytes, params),
                    ArtifactKind::ClientJar(params) => traverse_file(self, bytes, params),
                    ArtifactKind::ServerJar(params) => traverse_file(self, bytes, params),
                    ArtifactKind::LoggingConfig(params) => traverse_file(self, bytes, params),
                    ArtifactKind::JarLibrary(params) => traverse_file(self, bytes, params),
                    ArtifactKind::NativesArchive(params) => {
                        traverse_natives(self, resolver, bytes, params).await
                    }
                    ArtifactKind::NativeFile(params) => traverse_file(self, bytes, params),
                    ArtifactKind::JvmManifest(params) => {
                        traverse_json::<JvmManifest, _>(self, resolver, config, bytes, params).await
                    }
                    ArtifactKind::JvmInfo(params) => {
                        traverse_json::<JvmInfo, _>(self, resolver, config, bytes, params).await
                    }
                    ArtifactKind::JvmFile(params) => traverse_file(self, bytes, params),
                }
            }
            ArtifactSpec::Directory { .. } => todo!(),
            ArtifactSpec::Symlink { .. } => todo!(),
        }
    }

    fn visit<'a, A, P>(
        &mut self,
        view: ArtifactView<'a, A, P>,
    ) -> VisitDecision<ArtifactView<'a, A, P>>
    where
        ViewWitness<'a, ArtifactView<'a, A, P>>: MakeTypeWitness;
}

pub enum VisitDecision<A> {
    Continue(A),
    Stop,
}

#[derive(Error, Debug)]
pub enum TraverseError {
    #[error("decoding error")]
    Json(#[from] JsonError),
    #[error("zip error")]
    Zip(#[from] ZipError),
}

fn traverse_file<'a, P>(
    visitor: &mut impl Visitor,
    bytes: &'a [u8],
    params: &'a P,
) -> TraverseResult<()>
where
    ViewWitness<'a, ArtifactView<'a, JustFile, P>>: MakeTypeWitness,
{
    visitor.visit(ArtifactView::from_file(bytes, params));
    Ok(())
}

async fn traverse_json<'a, A, G>(
    visitor: &mut impl Visitor,
    resolver: &impl Resolver,
    config: &G,
    bytes: &'a [u8],
    params: &'a A::Params<'a>,
) -> TraverseResult<()>
where
    for<'g> &'g G: GlobalConfig<'g> + Into<A::Config<'g>>,
    A: Artifact + Deserialize<'a> + 'a,
    ViewWitness<'a, ArtifactView<'a, A, A::Params<'a>>>: MakeTypeWitness,
{
    let artifact = match visitor.visit(ArtifactView::from_json(bytes, params)) {
        VisitDecision::Continue(view) => view.into_artifact()?,
        VisitDecision::Stop => return Ok(()),
    };

    Box::pin(async {
        for dep in artifact.provides(params, config.into()) {
            visitor.traverse(resolver, config, dep).await?;
        }

        Ok(())
    })
    .await
}

async fn traverse_natives<'a>(
    visitor: &mut impl Visitor,
    resolver: &impl Resolver,
    bytes: &'a [u8],
    params: &'a NativesArchiveParams<'a>,
) -> TraverseResult<()> {
    let artifact = match visitor.visit(ArtifactView::from_archive(bytes, params)) {
        VisitDecision::Continue(view) => view.into_artifact()?,
        VisitDecision::Stop => return Ok(()),
    };

    for dep in artifact.provides(params, ()) {
        let ArtifactSpec::File(
            ref file @ ArtifactFileSpec {
                kind: ArtifactKind::NativeFile(ref params),
                ..
            },
        ) = dep
        else {
            unreachable!()
        };

        let bytes = resolver.resolve(file).await.unwrap();
        traverse_file(visitor, bytes.as_ref(), params)?;
    }

    Ok(())
}
