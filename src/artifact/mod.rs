use std::sync::Arc;

use serde_json::Error as JsonError;
use thiserror::Error;
use typewit::TypeEq;
use url::Url;
use zip::result::ZipError;

use crate::Sha1Hash;

pub mod config;
pub mod data;
pub mod kind;
pub mod params;
pub mod resolver;
pub mod walk;

mod imp;

pub type DecodeResult<T> = Result<T, DecodeError>;

#[derive(Error, Debug)]
pub enum DecodeError {
    #[error("decoding error")]
    Json(#[from] JsonError),

    #[error("zip error")]
    Zip(#[from] ZipError),
}

pub trait Decode<'b>: Sized {
    fn decode(bytes: &'b [u8]) -> DecodeResult<Self>;
}

pub trait Artifact: 'static {
    type Output<'b>: Decode<'b>;
    type Params<'p>;
    type Config<'a>;
    type Dependency<'a>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        params: &'a Self::Params<'_>,
        config: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a;
}

pub trait PlainFile: 'static {
    type Params<'p>;
}

pub struct FileSpec<'a, K: Artifact> {
    pub source: Source<'a>,
    pub params: K::Params<'a>,
}

impl<'a, K: Artifact> FileSpec<'a, K> {
    #[inline]
    pub fn try_as<Q: Artifact>(&self) -> Option<&FileSpec<'a, Q>> {
        typewit::type_fn! {
            struct AsSpec<'a>;
            impl<T: Artifact> T => FileSpec<'a, T>
        }

        TypeEq::<K, Q>::with_any().map(|kwit| kwit.project::<AsSpec<'a>>().in_ref().to_right(self))
    }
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
    AssetIndex(FileSpec<'a, kind::AssetIndexKind>),
    ClientJar(FileSpec<'a, kind::ClientJarKind>),
    ServerJar(FileSpec<'a, kind::ServerJarKind>),
    LoggingConfig(FileSpec<'a, kind::LoggingConfigKind>),
    JarLibrary(FileSpec<'a, kind::JarLibraryKind>),
    NativeLibrary(FileSpec<'a, kind::NativesLibraryKind>),
}

pub enum JvmArtifactSpec<'a> {
    File(FileSpec<'a, kind::JvmFileKind>),
    Directory {
        path: data::JvmPath<'a>,
    },
    Symlink {
        path: data::JvmPath<'a>,
        target: &'a str,
    },
}
