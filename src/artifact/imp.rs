use std::{borrow::Cow, iter, sync::Arc};

use serde::Deserialize;

use crate::util;

use super::{
    Artifact, Decode, DecodeError, DecodeResult, FileSpec, Integrity, JvmArtifactSpec, Location,
    PlainFile, Source, VersionInfoFileSpec,
    config::{AssetIndexConfig, JvmInfoConfig, VersionInfoConfig},
    data::{
        AssetIndex, AssetMetadata, JustFile, JvmContent, JvmInfo, JvmManifest, JvmPath,
        JvmPlatform, JvmResource, LibraryResource, NativesLibrary, OsSelector, Resource,
        VersionInfo, VersionManifest,
    },
    kind::{
        AssetIndexKind, AssetKind, ClientJarKind, JarLibraryKind, JvmFileKind, JvmInfoKind,
        JvmManifestKind, LoggingConfigKind, NativeFileKind, NativesLibraryKind, ServerJarKind,
        VersionInfoKind, VersionManifestKind,
    },
    params::{
        AssetIndexParams, AssetLayout, AssetParams, ClientJarParams, Compression, JarLibraryParams,
        JvmFileParams, JvmInfoParams, JvmManifestParams, LoggingConfigParams, NativeFileParams,
        NativesLibraryParams, ServerJarParams, VersionInfoParams, VersionManifestParams,
    },
};

impl Decode<'_> for JustFile {
    fn decode(_: &[u8]) -> DecodeResult<Self> {
        Ok(JustFile)
    }
}

impl<'b, S> Decode<'b> for S
where
    S: Deserialize<'b>,
{
    fn decode(bytes: &'b [u8]) -> DecodeResult<Self> {
        serde_json::from_slice(bytes).map_err(DecodeError::Json)
    }
}

impl<'b> Decode<'b> for NativesLibrary<'b> {
    fn decode(bytes: &'b [u8]) -> DecodeResult<Self> {
        Self::new(bytes).map_err(DecodeError::Zip)
    }
}

impl PlainFile for AssetKind {
    type Params<'p> = AssetParams<'p>;
}

impl PlainFile for ClientJarKind {
    type Params<'p> = ClientJarParams<'p>;
}

impl PlainFile for ServerJarKind {
    type Params<'p> = ServerJarParams<'p>;
}

impl PlainFile for LoggingConfigKind {
    type Params<'p> = LoggingConfigParams<'p>;
}

impl PlainFile for JarLibraryKind {
    type Params<'p> = JarLibraryParams<'p>;
}

impl PlainFile for NativeFileKind {
    type Params<'p> = NativeFileParams<'p>;
}

impl PlainFile for JvmFileKind {
    type Params<'p> = JvmFileParams<'p>;
}

impl<K: PlainFile> Artifact for K {
    type Params<'p> = K::Params<'p>;
    type Output<'b> = JustFile;
    type Config<'a> = ();
    type Dependency<'a> = !;

    fn provides<'a>(
        _: &'a Self::Output<'_>,
        _: &'a Self::Params<'_>,
        _: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        iter::empty()
    }
}

impl Artifact for NativesLibraryKind {
    type Params<'p> = NativesLibraryParams<'p>;
    type Output<'b> = NativesLibrary<'b>;
    type Config<'a> = ();
    type Dependency<'a> = FileSpec<'a, NativeFileKind>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        params: &'a Self::Params<'_>,
        _: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        body.entries().filter_map(move |entry| {
            let name = entry.name();

            if name.ends_with(['/', '\\'])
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

impl Artifact for VersionManifestKind {
    type Params<'p> = VersionManifestParams;
    type Output<'b> = VersionManifest<'b>;
    type Config<'a> = ();
    type Dependency<'a> = FileSpec<'a, VersionInfoKind>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        _: &'a Self::Params<'_>,
        _: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        body.versions.iter().map(|version| FileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&version.url)),
                integrity: Integrity::default(),
            },
            params: VersionInfoParams { id: version.id },
        })
    }
}

impl Artifact for AssetIndexKind {
    type Params<'p> = AssetIndexParams<'p>;
    type Output<'b> = AssetIndex<'b>;
    type Config<'a> = AssetIndexConfig<'a>;
    type Dependency<'a> = FileSpec<'a, AssetKind>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        params: &'a Self::Params<'_>,
        config: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        body.objects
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
                            virtual_tree: body.virtual_tree,
                            map_to_resources: body.map_to_resources,
                        },
                    },
                }
            })
    }
}

impl Artifact for VersionInfoKind {
    type Params<'p> = VersionInfoParams<'p>;
    type Output<'b> = VersionInfo<'b>;
    type Config<'a> = VersionInfoConfig<'a>;
    type Dependency<'a> = VersionInfoFileSpec<'a>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        params: &'a Self::Params<'_>,
        config: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        debug_assert_eq!(params.id, body.id);

        let asset_index = iter::once(VersionInfoFileSpec::AssetIndex(FileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&body.asset_index.resource.url)),
                integrity: Integrity {
                    hash: Some(body.asset_index.resource.hash),
                    size: Some(body.asset_index.resource.size),
                },
            },
            params: AssetIndexParams {
                id: body.asset_index.id,
            },
        }));

        let client_jar = iter::once(VersionInfoFileSpec::ClientJar(FileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&body.downloads.client.url)),
                integrity: Integrity {
                    hash: Some(body.downloads.client.hash),
                    size: Some(body.downloads.client.size),
                },
            },
            params: ClientJarParams { version: body.id },
        }));

        let server_jar = body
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
                    params: ServerJarParams { version: body.id },
                })
            });

        let os_selector = config.os_selector;
        let features = config.params;

        let libraries = body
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
                                    version: body.id,
                                    platform,
                                },
                            }))
                        });

                natives.chain(library)
            });

        client_jar
            .chain(server_jar)
            .chain(asset_index)
            .chain(libraries)
    }
}

impl Artifact for JvmManifestKind {
    type Params<'p> = JvmManifestParams;
    type Output<'b> = JvmManifest<'b>;
    type Config<'a> = ();
    type Dependency<'a> = FileSpec<'a, JvmInfoKind>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        _: &'a Self::Params<'_>,
        _: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        body.platforms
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

impl Artifact for JvmInfoKind {
    type Params<'p> = JvmInfoParams<'p>;
    type Output<'b> = JvmInfo<'b>;
    type Config<'a> = JvmInfoConfig;
    type Dependency<'a> = JvmArtifactSpec<'a>;

    fn provides<'a>(
        body: &'a Self::Output<'_>,
        params: &'a Self::Params<'_>,
        config: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        body.content.iter().map(move |(&path, content)| {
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
