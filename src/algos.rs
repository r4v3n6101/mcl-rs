use std::cell::OnceCell;

use serde::Deserialize;
use serde_json::Error as JsonError;
use thiserror::Error;
use typewit::MakeTypeWitness;

use crate::{
    data::{
        Artifact, ArtifactFileSpec, ArtifactKind, ArtifactSpec,
        config::{AssetIndexConfig, GlobalConfig, JvmInfoConfig, VersionInfoConfig},
        mojang::{AssetIndex, JvmInfo, JvmManifest, VersionInfo, VersionManifest},
        other::{JustFile, ZippedNatives},
    },
    resolver::Resolver,
};

type TraverseResult<A> = Result<A, TraverseError>;

typewit::simple_type_witness! {
    pub enum ViewWitness<'a> {
        VersionManifest = ArtifactView<'a, VersionManifest<'a>>,
        VersionInfo = ArtifactView<'a, VersionInfo<'a>>,
        AssetIndex = ArtifactView<'a, AssetIndex<'a>>,

        JvmManifest = ArtifactView<'a, JvmManifest<'a>>,
        JvmInfo = ArtifactView<'a, JvmInfo<'a>>,

        NativesArchive = ArtifactView<'a, ZippedNatives>,
        JustFile = ArtifactView<'a, JustFile>,
    }
}

pub struct ArtifactView<'a, A> {
    pub bytes: &'a [u8],

    init: fn(&'a [u8]) -> TraverseResult<A>,
    artifact: OnceCell<TraverseResult<A>>,
}

impl<'a, A> ArtifactView<'a, A> {
    pub fn artifact(&self) -> &TraverseResult<A> {
        self.artifact.get_or_init(|| (self.init)(self.bytes))
    }
}

impl<'a> ArtifactView<'a, JustFile> {
    pub fn from_file(bytes: &'a [u8]) -> Self {
        let nothing = OnceCell::new();
        let _ = nothing.set(Ok(JustFile));
        ArtifactView {
            bytes,
            init: |_| Ok(JustFile),
            artifact: nothing,
        }
    }
}

impl<'a, A> ArtifactView<'a, A>
where
    A: Deserialize<'a>,
{
    pub fn from_json(bytes: &'a [u8]) -> Self {
        ArtifactView {
            bytes,
            init: |bytes| serde_json::from_slice::<A>(bytes).map_err(TraverseError::Json),
            artifact: OnceCell::new(),
        }
    }
}

pub trait Visitor: Sized {
    async fn traverse<G>(&mut self, resolver: &impl Resolver, config: G, start: ArtifactSpec<'_>)
    where
        for<'g> G: GlobalConfig<'g>,
    {
        match start {
            ArtifactSpec::File(ref spec @ ArtifactFileSpec { ref kind, .. }) => {
                let bytes = resolver.resolve(spec).await.unwrap();
                match kind {
                    ArtifactKind::VersionManifest => {
                        traverse_json::<VersionManifest, _>(
                            self,
                            resolver,
                            config,
                            bytes.as_ref(),
                            (),
                        )
                        .await;
                    }
                    ArtifactKind::VersionInfo(params) => {
                        traverse_json::<VersionInfo, _>(
                            self,
                            resolver,
                            config,
                            bytes.as_ref(),
                            *params,
                        )
                        .await;
                    }
                    ArtifactKind::AssetIndex(params) => {
                        traverse_json::<AssetIndex, _>(
                            self,
                            resolver,
                            config,
                            bytes.as_ref(),
                            *params,
                        )
                        .await;
                    }
                    ArtifactKind::Asset(asset_params) => traverse_file(self, bytes.as_ref()),
                    ArtifactKind::ClientJar(client_jar_params) => {
                        traverse_file(self, bytes.as_ref())
                    }
                    ArtifactKind::ServerJar(server_jar_params) => {
                        traverse_file(self, bytes.as_ref())
                    }
                    ArtifactKind::LoggingConfig(logging_config_params) => {
                        traverse_file(self, bytes.as_ref())
                    }
                    ArtifactKind::JarLibrary(jar_library_params) => {
                        traverse_file(self, bytes.as_ref())
                    }
                    ArtifactKind::NativesArchive(natives_archive_params) => {
                        // TODO : ZippedNatives
                    }
                    ArtifactKind::NativeFile(native_file_params) => todo!(),
                    ArtifactKind::JvmManifest => {
                        traverse_json::<JvmManifest, _>(self, resolver, config, bytes.as_ref(), ())
                            .await;
                    }
                    ArtifactKind::JvmInfo(params) => {
                        traverse_json::<JvmInfo, _>(
                            self,
                            resolver,
                            config,
                            bytes.as_ref(),
                            *params,
                        )
                        .await;
                    }
                    ArtifactKind::JvmFile(params) => traverse_file(self, bytes.as_ref()),
                }
            }
            ArtifactSpec::Directory { path } => todo!(),
            ArtifactSpec::Symlink { path, target } => todo!(),
        }
    }

    fn visit<'a, A>(&mut self, view: ArtifactView<'a, A>) -> VisitDecision<ArtifactView<'a, A>>
    where
        ViewWitness<'a, ArtifactView<'a, A>>: MakeTypeWitness;
}

pub enum VisitDecision<A> {
    Continue(A),
    Stop,
}

#[derive(Error, Debug)]
pub enum TraverseError {
    #[error("decoding error")]
    Json(#[from] JsonError),
}

fn traverse_file(visitor: &mut impl Visitor, bytes: &[u8]) {
    visitor.visit(ArtifactView::from_file(bytes));
}

async fn traverse_json<'a, A, G>(
    visitor: &mut impl Visitor,
    resolver: &impl Resolver,
    config: G,
    bytes: &'a [u8],
    params: A::Params<'a>,
) where
    for<'g> G: GlobalConfig<'g> + Into<A::Config<'g>>,
    A: Artifact + Deserialize<'a> + 'a,
    ViewWitness<'a, ArtifactView<'a, A>>: MakeTypeWitness,
{
    if let VisitDecision::Continue(view) = visitor.visit(ArtifactView::from_json(bytes)) {
        let Ok(artifact) = view.artifact() else {
            todo!()
        };

        for dep in artifact.provides(params, config.into()) {
            visitor.traverse(resolver, config, dep).await;
        }
    }
}
