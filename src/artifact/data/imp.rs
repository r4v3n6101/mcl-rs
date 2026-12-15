use std::{borrow::Cow, iter, sync::Arc};

use serde::Deserialize;
use typewit::TypeEq;

use crate::util;

use super::{
    super::{
        Artifact, Decode, DecodeError, FileParams, FileParamsWitness, FileSpec, Integrity,
        JvmArtifactSpec, Location, Source, VersionInfoFileSpec,
        config::{AssetIndexConfig, JvmInfoConfig, VersionInfoConfig},
        params::{
            AssetIndexParams, AssetLayout, AssetParams, ClientJarParams, Compression,
            JarLibraryParams, JvmFileParams, JvmInfoParams, JvmManifestParams, LoggingConfigParams,
            NativeFileParams, NativesLibraryParams, ServerJarParams, VersionInfoParams,
            VersionManifestParams,
        },
    },
    AssetIndex, AssetMetadata, JustFile, JvmContent, JvmInfo, JvmManifest, JvmPath, JvmPlatform,
    JvmResource, LibraryResource, NativesLibrary, OsSelector, Resource, VersionInfo,
    VersionManifest,
};

impl<'a> Decode<'a> for JustFile {
    fn decode(_: &'a [u8]) -> Result<Self, DecodeError> {
        Ok(JustFile)
    }
}

impl<'a, S> Decode<'a> for S
where
    S: Deserialize<'a>,
{
    fn decode(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        serde_json::from_slice(bytes).map_err(DecodeError::Json)
    }
}

impl<'a> Decode<'a> for NativesLibrary<'a> {
    fn decode(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        Self::new(bytes).map_err(DecodeError::Zip)
    }
}

impl<'a, P> Artifact<'a, P> for JustFile {
    type Config = ();
    type Dependency = !;

    fn provides(
        &'a self,
        _: &'a P,
        _: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        iter::empty()
    }
}

impl<'a> Artifact<'a, NativesLibraryParams<'_>> for NativesLibrary<'_> {
    type Config = ();
    type Dependency = FileSpec<'a, NativeFileParams<'a>>;

    fn provides(
        &'a self,
        params: &'a NativesLibraryParams<'_>,
        _: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        self.entries().filter_map(move |entry| {
            let name = entry.name();

            if name.ends_with('/')
                || name.ends_with('\\')
                || params
                    .lib
                    .extract
                    .exclude
                    .iter()
                    .any(|exclude| name.starts_with(*exclude))
            {
                return None;
            }

            Some(FileSpec {
                source: Source {
                    location: Location::Archive(entry),
                    integrity: Integrity::default(),
                },
                params: NativeFileParams {
                    version: params.version,
                    platform: params.platform,
                    path: name,
                },
            })
        })
    }
}

impl<'a> Artifact<'a, VersionManifestParams> for VersionManifest<'_> {
    type Config = ();
    type Dependency = FileSpec<'a, VersionInfoParams<'a>>;

    fn provides(
        &'a self,
        _: &'a VersionManifestParams,
        _: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        self.versions.iter().map(|version| FileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&version.url)),
                integrity: Integrity::default(),
            },
            params: VersionInfoParams { id: version.id },
        })
    }
}

impl<'a> Artifact<'a, AssetIndexParams<'_>> for AssetIndex<'_> {
    type Config = AssetIndexConfig<'a>;
    type Dependency = FileSpec<'a, AssetParams<'a>>;

    fn provides(
        &'a self,
        params: &'a AssetIndexParams<'_>,
        config: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        self.objects
            .iter()
            .map(move |(path, AssetMetadata { hash, size })| {
                let hash_path = {
                    let hash = hash.to_string();
                    format!("{}/{}", &hash[..2], hash)
                };

                FileSpec {
                    source: Source {
                        location: Location::Remote(Arc::new(
                            config
                                .origin
                                .join(&hash_path)
                                .expect("couldn't create an url with hash"),
                        )),
                        integrity: Integrity {
                            hash: Some(*hash),
                            size: Some(*size),
                        },
                    },
                    params: AssetParams {
                        index: params.id,
                        name: path,
                        hash: *hash,
                        layout: AssetLayout {
                            virtual_tree: self.virtual_tree,
                            map_to_resources: self.map_to_resources,
                        },
                    },
                }
            })
    }
}

impl<'a> Artifact<'a, VersionInfoParams<'_>> for VersionInfo<'_> {
    type Config = VersionInfoConfig<'a>;
    type Dependency = VersionInfoFileSpec<'a>;

    fn provides(
        &'a self,
        params: &'a VersionInfoParams<'_>,
        config: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        debug_assert_eq!(params.id, self.id);

        let asset_index = iter::once(VersionInfoFileSpec::AssetIndex(FileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&self.asset_index.resource.url)),
                integrity: Integrity {
                    hash: Some(self.asset_index.resource.hash),
                    size: Some(self.asset_index.resource.size),
                },
            },
            params: AssetIndexParams {
                id: self.asset_index.id,
            },
        }));

        let client_jar = iter::once(VersionInfoFileSpec::ClientJar(FileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&self.downloads.client.url)),
                integrity: Integrity {
                    hash: Some(self.downloads.client.hash),
                    size: Some(self.downloads.client.size),
                },
            },
            params: ClientJarParams { version: self.id },
        }));

        let server_jar = self
            .downloads
            .server
            .as_ref()
            .map(|Resource { hash, size, url }| {
                VersionInfoFileSpec::ServerJar(FileSpec {
                    source: Source {
                        location: Location::Remote(Arc::clone(url)),
                        integrity: Integrity {
                            hash: Some(*hash),
                            size: Some(*size),
                        },
                    },
                    params: ServerJarParams { version: self.id },
                })
            });

        let os_selector = config.os_selector;
        let features = config.params;

        let libraries = self
            .libraries
            .iter()
            .filter(move |lib| lib.rules.is_allowed(features, os_selector))
            .flat_map(move |lib| {
                let library = lib.resources.artifact.as_ref().map(
                    |LibraryResource {
                         resource: Resource { hash, size, url },
                         ..
                     }| {
                        VersionInfoFileSpec::JarLibrary(FileSpec {
                            source: Source {
                                location: Location::Remote(Arc::clone(url)),
                                integrity: Integrity {
                                    hash: Some(*hash),
                                    size: Some(*size),
                                },
                            },
                            params: JarLibraryParams { lib },
                        })
                    },
                );

                let variants = [
                    (OsSelector::Linux64, "linux", "64", "linux-64"),
                    (OsSelector::Linux32, "linux", "32", "linux-32"),
                    (
                        OsSelector::OSX64 | OsSelector::MacOS64,
                        "osx",
                        "64",
                        "osx-64",
                    ),
                    (
                        OsSelector::OSX32 | OsSelector::MacOS32,
                        "osx",
                        "32",
                        "osx-32",
                    ),
                    (
                        OsSelector::Windows64 | OsSelector::Windows10_64,
                        "windows",
                        "64",
                        "windows-64",
                    ),
                    (
                        OsSelector::Windows32 | OsSelector::Windows10_32,
                        "windows",
                        "32",
                        "windows-32",
                    ),
                ];

                let natives =
                    variants
                        .into_iter()
                        .filter_map(move |(flag, os_name, arch, platform)| {
                            if !os_selector.intersects(flag) {
                                return None;
                            }

                            let classifier = lib.natives.get(os_name)?;
                            let substitutions = iter::once(("arch", arch)).collect();
                            let full_classifier =
                                util::substitute_params(classifier, &substitutions);
                            let (&classifier, resource) =
                                lib.resources.extra.get_key_value(&*full_classifier)?;

                            let Resource { hash, size, url } = &resource.resource;

                            Some(VersionInfoFileSpec::NativeLibrary(FileSpec {
                                source: Source {
                                    location: Location::Remote(Arc::clone(url)),
                                    integrity: Integrity {
                                        hash: Some(*hash),
                                        size: Some(*size),
                                    },
                                },
                                params: NativesLibraryParams {
                                    lib,
                                    classifier,
                                    version: self.id,
                                    platform,
                                },
                            }))
                        });

                natives.chain(library)
            });

        Box::new(
            client_jar
                .chain(server_jar)
                .chain(asset_index)
                .chain(libraries),
        )
    }
}

impl<'a> Artifact<'a, JvmManifestParams> for JvmManifest<'_> {
    type Config = ();
    type Dependency = FileSpec<'a, JvmInfoParams<'a>>;

    fn provides(
        &'a self,
        _: &'a JvmManifestParams,
        _: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        self.platforms
            .iter()
            .flat_map(|(&platform, JvmPlatform { resources })| {
                resources.iter().flat_map(move |(&component, releases)| {
                    releases.iter().map(
                        move |JvmResource {
                                  resource: Resource { hash, size, url },
                                  version,
                                  ..
                              }| {
                            FileSpec {
                                source: Source {
                                    location: Location::Remote(Arc::clone(url)),
                                    integrity: Integrity {
                                        hash: Some(*hash),
                                        size: Some(*size),
                                    },
                                },
                                params: JvmInfoParams {
                                    platform,
                                    component,
                                    release: version.name,
                                },
                            }
                        },
                    )
                })
            })
    }
}

impl<'a> Artifact<'a, JvmInfoParams<'_>> for JvmInfo<'_> {
    type Config = JvmInfoConfig;
    type Dependency = JvmArtifactSpec<'a>;

    fn provides(
        &'a self,
        params: &'a JvmInfoParams<'_>,
        config: Self::Config,
    ) -> impl Iterator<Item = Self::Dependency> + 'a {
        self.content.iter().map(move |(&path, content)| {
            let path = JvmPath {
                platform: params.platform,
                component: params.component,
                path: Cow::Borrowed(path),
            };

            match content {
                JvmContent::Directory => JvmArtifactSpec::Directory { path },
                JvmContent::Link { target } => JvmArtifactSpec::Symlink { path, target },
                JvmContent::File(file) => {
                    let (resource, encoding) = match file
                        .downloads
                        .lzma
                        .as_ref()
                        .filter(|_| config.prefer_compressed)
                    {
                        Some(resource) => (resource, Compression::Lzma),
                        None => (&file.downloads.raw, Compression::Raw),
                    };

                    JvmArtifactSpec::File(FileSpec {
                        source: Source {
                            location: Location::Remote(Arc::clone(&resource.url)),
                            integrity: Integrity {
                                hash: Some(resource.hash),
                                size: Some(resource.size),
                            },
                        },
                        params: JvmFileParams {
                            path,
                            executable: file.executable,
                            comression: encoding,
                        },
                    })
                }
            }
        })
    }
}

impl<'s> FileParams<'s> for VersionManifestParams {
    type Body<'b> = VersionManifest<'b>;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::VersionManifest(TypeEq::NEW);
}

impl<'s> FileParams<'s> for VersionInfoParams<'s> {
    type Body<'b> = VersionInfo<'b>;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::VersionInfo(TypeEq::NEW);
}

impl<'s> FileParams<'s> for AssetIndexParams<'s> {
    type Body<'b> = AssetIndex<'b>;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::AssetIndex(TypeEq::NEW);
}

impl<'s> FileParams<'s> for AssetParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::Asset(TypeEq::NEW);
}

impl<'s> FileParams<'s> for ClientJarParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::ClientJar(TypeEq::NEW);
}

impl<'s> FileParams<'s> for ServerJarParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::ServerJar(TypeEq::NEW);
}

impl<'s> FileParams<'s> for LoggingConfigParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::LoggingConfig(TypeEq::NEW);
}

impl<'s> FileParams<'s> for JarLibraryParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::JarLibrary(TypeEq::NEW);
}

impl<'s> FileParams<'s> for NativesLibraryParams<'s> {
    type Body<'b> = NativesLibrary<'b>;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::NativesArchive(TypeEq::NEW);
}

impl<'s> FileParams<'s> for NativeFileParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::NativeFile(TypeEq::NEW);
}

impl<'s> FileParams<'s> for JvmManifestParams {
    type Body<'b> = JvmManifest<'b>;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::JvmManifest(TypeEq::NEW);
}

impl<'s> FileParams<'s> for JvmInfoParams<'s> {
    type Body<'b> = JvmInfo<'b>;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::JvmInfo(TypeEq::NEW);
}

impl<'s> FileParams<'s> for JvmFileParams<'s> {
    type Body<'b> = JustFile;
    const WITNESS: FileParamsWitness<'s, Self> = FileParamsWitness::JvmFile(TypeEq::NEW);
}
