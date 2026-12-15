use crate::Sha1Hash;

use super::data::{JvmPath, Library};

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
    pub lib: &'a Library<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct NativesLibraryParams<'a> {
    pub lib: &'a Library<'a>,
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
