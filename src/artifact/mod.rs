use std::sync::Arc;

use serde_json::Error as JsonError;
use thiserror::Error;
use typewit::TypeEq;
use url::Url;
use zip::result::ZipError;

use crate::Sha1Hash;

pub mod config;
pub mod data;
pub mod params;
pub mod resolver;
pub mod walk;

pub type DecodeResult<T> = Result<T, DecodeError>;

#[derive(Error, Debug)]
pub enum DecodeError {
    #[error("decoding error")]
    Json(#[from] JsonError),

    #[error("zip error")]
    Zip(#[from] ZipError),
}

pub trait Decode<'a>: Sized {
    fn decode(bytes: &'a [u8]) -> Result<Self, DecodeError>;
}

pub trait Artifact<'a, P> {
    type Config;
    type Dependency;

    fn provides(
        &'a self,
        params: &'a P,
        config: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a;
}

pub trait FileParams<'p>: Sized + 'p {
    type Body<'b>: for<'a> Artifact<'a, Self> + Decode<'b>;
    const WITNESS: FileParamsWitness<'p, Self>;
}

pub struct FileSpec<'a, P> {
    pub source: Source<'a>,
    pub params: P,
}

pub struct Source<'a> {
    pub location: Location<'a>,
    pub integrity: Integrity,
}

pub enum Location<'a> {
    Remote(Arc<Url>),
    Archive(data::ZipEntry<'a>),
}

/// NB: may be changed to enum just in case of zip entries validity
#[derive(Debug, Default, Clone, Copy)]
pub struct Integrity {
    pub hash: Option<Sha1Hash>,
    pub size: Option<u64>,
}

pub enum VersionInfoFileSpec<'a> {
    AssetIndex(FileSpec<'a, params::AssetIndexParams<'a>>),
    ClientJar(FileSpec<'a, params::ClientJarParams<'a>>),
    ServerJar(FileSpec<'a, params::ServerJarParams<'a>>),
    LoggingConfig(FileSpec<'a, params::LoggingConfigParams<'a>>),
    JarLibrary(FileSpec<'a, params::JarLibraryParams<'a>>),
    NativeLibrary(FileSpec<'a, params::NativesLibraryParams<'a>>),
}

pub enum JvmArtifactSpec<'a> {
    File(FileSpec<'a, params::JvmFileParams<'a>>),
    Directory {
        path: data::JvmPath<'a>,
    },
    Symlink {
        path: data::JvmPath<'a>,
        target: &'a str,
    },
}

pub enum FileParamsWitness<'a, P> {
    VersionManifest(TypeEq<P, params::VersionManifestParams>),
    VersionInfo(TypeEq<P, params::VersionInfoParams<'a>>),

    AssetIndex(TypeEq<P, params::AssetIndexParams<'a>>),
    Asset(TypeEq<P, params::AssetParams<'a>>),

    ClientJar(TypeEq<P, params::ClientJarParams<'a>>),
    ServerJar(TypeEq<P, params::ServerJarParams<'a>>),
    LoggingConfig(TypeEq<P, params::LoggingConfigParams<'a>>),

    JarLibrary(TypeEq<P, params::JarLibraryParams<'a>>),
    NativesArchive(TypeEq<P, params::NativesLibraryParams<'a>>),
    NativeFile(TypeEq<P, params::NativeFileParams<'a>>),

    JvmManifest(TypeEq<P, params::JvmManifestParams>),
    JvmInfo(TypeEq<P, params::JvmInfoParams<'a>>),
    JvmFile(TypeEq<P, params::JvmFileParams<'a>>),
}
