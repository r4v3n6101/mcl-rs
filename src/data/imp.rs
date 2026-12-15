use std::{borrow::Cow, iter, sync::Arc};

use crate::util;

use super::{
    Artifact, ArtifactFileSpec, ArtifactKind, ArtifactSpec, AssetIndexParams, AssetLayout,
    AssetParams, ClientJarParams, Compression, Integrity, JarLibraryParams, JvmFileParams,
    JvmInfoParams, JvmManifestParams, JvmPath, Location, NativeFileParams, NativesArchiveParams,
    ServerJarParams, Source, VersionInfoParams, VersionManifestParams,
    config::{AssetIndexConfig, JvmInfoConfig, VersionInfoConfig},
    mojang::{
        AssetIndex, AssetMetadata, JvmContent, JvmInfo, JvmManifest, JvmPlatform, JvmResource,
        LibraryResource, OsSelector, Resource, VersionInfo, VersionManifest,
    },
    other::{JustFile, ZippedNatives},
};

impl Artifact for JustFile {
    type Params<'a> = ();
    type Config<'a> = ();

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        _: &'p Self::Params<'p>,
        _: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
        iter::empty()
    }
}

impl Artifact for ZippedNatives<'_> {
    type Params<'a> = NativesArchiveParams<'a>;
    type Config<'a> = ();

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        params: &'p Self::Params<'p>,
        _: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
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

            Some(ArtifactSpec::File(ArtifactFileSpec {
                source: Source {
                    location: Location::Archive(entry),
                    integrity: Integrity::default(),
                },
                kind: ArtifactKind::NativeFile(NativeFileParams {
                    version: params.version,
                    platform: params.platform,
                    path: todo!(),
                }),
            }))
        })
    }
}

impl Artifact for VersionManifest<'_> {
    type Params<'a> = VersionManifestParams;
    type Config<'a> = ();

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        _: &'p Self::Params<'p>,
        _: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
        self.versions.iter().map(|version| {
            ArtifactSpec::File(ArtifactFileSpec {
                source: Source {
                    location: Location::Remote(Arc::clone(&version.url)),
                    integrity: Integrity::default(),
                },
                kind: ArtifactKind::VersionInfo(VersionInfoParams { id: version.id }),
            })
        })
    }
}

impl Artifact for AssetIndex<'_> {
    type Params<'a> = AssetIndexParams<'a>;
    type Config<'a> = AssetIndexConfig<'a>;

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        params: &'p Self::Params<'p>,
        config: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
        self.objects
            .iter()
            .map(move |(path, AssetMetadata { hash, size })| {
                let hash_path = {
                    let hash = hash.to_string();
                    format!("{}/{}", &hash[..2], hash)
                };

                ArtifactSpec::File(ArtifactFileSpec {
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
                    kind: ArtifactKind::Asset(AssetParams {
                        index: params.id,
                        name: path,
                        hash: *hash,
                        layout: AssetLayout {
                            virtual_tree: self.virtual_tree,
                            map_to_resources: self.map_to_resources,
                        },
                    }),
                })
            })
    }
}

impl Artifact for VersionInfo<'_> {
    type Params<'a> = VersionInfoParams<'a>;
    type Config<'a> = VersionInfoConfig<'a>;

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        params: &'p Self::Params<'p>,
        config: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
        debug_assert_eq!(params.id, self.id);

        let asset_index = iter::once(ArtifactSpec::File(ArtifactFileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&self.asset_index.resource.url)),
                integrity: Integrity {
                    hash: Some(self.asset_index.resource.hash),
                    size: Some(self.asset_index.resource.size),
                },
            },
            kind: ArtifactKind::AssetIndex(AssetIndexParams {
                id: self.asset_index.id,
            }),
        }));

        let client_jar = iter::once(ArtifactSpec::File(ArtifactFileSpec {
            source: Source {
                location: Location::Remote(Arc::clone(&self.downloads.client.url)),
                integrity: Integrity {
                    hash: Some(self.downloads.client.hash),
                    size: Some(self.downloads.client.size),
                },
            },
            kind: ArtifactKind::ClientJar(ClientJarParams { version: self.id }),
        }));

        let server_jar = self
            .downloads
            .server
            .as_ref()
            .map(|Resource { hash, size, url }| {
                ArtifactSpec::File(ArtifactFileSpec {
                    source: Source {
                        location: Location::Remote(Arc::clone(url)),
                        integrity: Integrity {
                            hash: Some(*hash),
                            size: Some(*size),
                        },
                    },
                    kind: ArtifactKind::ServerJar(ServerJarParams { version: self.id }),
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
                        ArtifactSpec::File(ArtifactFileSpec {
                            source: Source {
                                location: Location::Remote(Arc::clone(url)),
                                integrity: Integrity {
                                    hash: Some(*hash),
                                    size: Some(*size),
                                },
                            },
                            kind: ArtifactKind::JarLibrary(JarLibraryParams { lib }),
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

                            Some(ArtifactSpec::File(ArtifactFileSpec {
                                source: Source {
                                    location: Location::Remote(Arc::clone(url)),
                                    integrity: Integrity {
                                        hash: Some(*hash),
                                        size: Some(*size),
                                    },
                                },
                                kind: ArtifactKind::NativesArchive(NativesArchiveParams {
                                    lib,
                                    classifier,
                                    version: self.id,
                                    platform,
                                }),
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

impl Artifact for JvmManifest<'_> {
    type Params<'a> = JvmManifestParams;
    type Config<'a> = ();

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        _: &'p Self::Params<'p>,
        _: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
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
                            ArtifactSpec::File(ArtifactFileSpec {
                                source: Source {
                                    location: Location::Remote(Arc::clone(url)),
                                    integrity: Integrity {
                                        hash: Some(*hash),
                                        size: Some(*size),
                                    },
                                },
                                kind: ArtifactKind::JvmInfo(JvmInfoParams {
                                    platform,
                                    component,
                                    release: version.name,
                                }),
                            })
                        },
                    )
                })
            })
    }
}

impl Artifact for JvmInfo<'_> {
    type Params<'a> = JvmInfoParams<'a>;
    type Config<'a> = JvmInfoConfig;

    fn provides<'a, 'p: 'a, 'c: 'a>(
        &'a self,
        params: &'p Self::Params<'p>,
        config: Self::Config<'c>,
    ) -> impl Iterator<Item = ArtifactSpec<'a>> + 'a {
        self.content.iter().map(move |(&path, content)| {
            let path = JvmPath {
                platform: params.platform,
                component: params.component,
                path: Cow::Borrowed(path),
            };

            match content {
                JvmContent::Directory => ArtifactSpec::Directory { path },
                JvmContent::Link { target } => ArtifactSpec::Symlink { path, target },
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

                    ArtifactSpec::File(ArtifactFileSpec {
                        source: Source {
                            location: Location::Remote(Arc::clone(&resource.url)),
                            integrity: Integrity {
                                hash: Some(resource.hash),
                                size: Some(resource.size),
                            },
                        },
                        kind: ArtifactKind::JvmFile(JvmFileParams {
                            path,
                            executable: file.executable,
                            comression: encoding,
                        }),
                    })
                }
            }
        })
    }
}
