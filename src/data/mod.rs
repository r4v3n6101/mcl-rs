use std::{borrow::Cow, sync::Arc};

use url::Url;
use yoke::Yokeable;

pub mod config;
pub mod mojang;
pub mod other;

mod imp;

pub trait Artifact {
    type Params<'a>;
    type Config<'a>;

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        params: &'p Self::Params<'p>,
        config: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a;
}

/// Description of artifact. Doesn't contain any data of it.
/// It is like a recipe that you could use to build non-abstract artifact.
///
/// For example, you could materialize a file downloading it, make a directory or create a symlink.
#[derive(Yokeable)]
pub enum ArtifactSpec<'a> {
    File(ArtifactFileSpec<'a>),
    Directory { path: JvmPath<'a> },
    Symlink { path: JvmPath<'a>, target: &'a str },
}

pub struct ArtifactFileSpec<'a> {
    pub source: Source<'a>,
    pub kind: ArtifactKind<'a>,
}

pub struct Source<'a> {
    pub location: Location<'a>,
    pub integrity: Integrity,
}

pub enum Location<'a> {
    Remote(Arc<Url>),
    Archive(other::ZipEntry<'a>),
}

/// NB: may be changed to enum just in case of zip entries validity
#[derive(Debug, Default, Clone, Copy)]
pub struct Integrity {
    pub hash: Option<mojang::Sha1Hash>,
    pub size: Option<u64>,
}

/// The semantic kind of a file artifact.
///
/// FIXME: enum variants will collapse code easily
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ArtifactKind<'a> {
    VersionManifest(VersionManifestParams),
    VersionInfo(VersionInfoParams<'a>),

    AssetIndex(AssetIndexParams<'a>),
    Asset(AssetParams<'a>),

    ClientJar(ClientJarParams<'a>),
    ServerJar(ServerJarParams<'a>),
    LoggingConfig(LoggingConfigParams<'a>),

    JarLibrary(JarLibraryParams<'a>),
    NativesArchive(NativesArchiveParams<'a>),
    NativeFile(NativeFileParams<'a>),

    JvmManifest(JvmManifestParams),
    JvmInfo(JvmInfoParams<'a>),
    JvmFile(JvmFileParams<'a>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct VersionManifestParams;

#[derive(Debug, Clone, Copy)]
pub struct VersionInfoParams<'a> {
    pub id: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct ClientJarParams<'a> {
    pub version: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct ServerJarParams<'a> {
    pub version: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct JarLibraryParams<'a> {
    pub lib: &'a mojang::Library<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct LoggingConfigParams<'a> {
    pub id: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct AssetIndexParams<'a> {
    pub id: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct AssetParams<'a> {
    pub index: &'a str,
    pub name: &'a str,
    pub hash: mojang::Sha1Hash,
    pub layout: AssetLayout,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AssetLayout {
    pub virtual_tree: bool,
    pub map_to_resources: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct NativesArchiveParams<'a> {
    pub lib: &'a mojang::Library<'a>,
    pub classifier: &'a str,
    pub version: &'a str,
    pub platform: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct NativeFileParams<'a> {
    pub version: &'a str,
    pub platform: &'a str,
    pub path: &'a str,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct JvmManifestParams;

#[derive(Debug, Clone, Copy)]
pub struct JvmInfoParams<'a> {
    pub platform: &'a str,
    pub component: &'a str,
    pub release: &'a str,
}

#[derive(Debug, Clone)]
pub struct JvmFileParams<'a> {
    pub path: JvmPath<'a>,
    pub executable: bool,
    pub comression: Compression,
}

#[derive(Debug, Default, Clone, Copy)]
pub enum Compression {
    #[default]
    Raw,
    Lzma,
}

#[derive(Debug, Clone)]
pub struct JvmPath<'a> {
    pub platform: &'a str,
    pub component: &'a str,
    pub path: Cow<'a, str>,
}
