use crate::Sha1Hash;

use super::data::{JvmPath, Library};

#[derive(Debug, Default, Clone, Copy)]
pub struct VersionManifestParams;

#[derive(Debug, Clone, Copy)]
pub struct VersionInfoParams<'p> {
    pub id: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct ClientJarParams<'p> {
    pub version: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct ServerJarParams<'p> {
    pub version: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct JarLibraryParams<'p> {
    pub lib: &'p Library<'p>,
}

#[derive(Debug, Clone, Copy)]
pub struct NativesLibraryParams<'p> {
    pub lib: &'p Library<'p>,
    pub classifier: &'p str,
    pub version: &'p str,
    pub platform: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct NativeFileParams<'p> {
    pub version: &'p str,
    pub platform: &'p str,
    pub path: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct LoggingConfigParams<'p> {
    pub id: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct AssetIndexParams<'p> {
    pub id: &'p str,
}

#[derive(Debug, Clone, Copy)]
pub struct AssetParams<'p> {
    pub index: &'p str,
    pub name: &'p str,
    pub hash: Sha1Hash,
    pub layout: AssetLayout,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AssetLayout {
    pub virtual_tree: bool,
    pub map_to_resources: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct JvmManifestParams;

#[derive(Debug, Clone, Copy)]
pub struct JvmInfoParams<'p> {
    pub platform: &'p str,
    pub component: &'p str,
    pub release: &'p str,
}

#[derive(Debug, Clone)]
pub struct JvmFileParams<'p> {
    pub path: JvmPath<'p>,
    pub executable: bool,
    pub comression: Compression,
}

#[derive(Debug, Default, Clone, Copy)]
pub enum Compression {
    #[default]
    Raw,
    Lzma,
}
