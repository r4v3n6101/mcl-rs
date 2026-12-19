use std::io::Cursor;

use zip::{ZipArchive, read::ZipFile, result::ZipResult};

#[derive(Debug, Clone, Copy)]
pub struct JustFile;

/// A resolved archive containing native libraries.
#[derive(Debug)]
pub struct NativesLibrary<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
}

impl<'a> NativesLibrary<'a> {
    pub fn new(data: &'a [u8]) -> ZipResult<Self> {
        Ok(Self {
            archive: ZipArchive::new(Cursor::new(data))?,
        })
    }

    /// # Panics
    /// The iterator panics when it reaches a non-UTF-8 entry name.
    pub fn entries(&self) -> impl Iterator<Item = ZipEntry<'_>> {
        self.archive.file_names_raw().map(|raw| ZipEntry {
            archive: self.archive.clone(),
            name: str::from_utf8(raw).unwrap(),
        })
    }
}

/// A reference to an entry within a ZIP archive.
#[derive(Debug, Clone)]
pub struct ZipEntry<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    name: &'a str,
}

impl<'a> ZipEntry<'a> {
    pub fn name(&self) -> &'a str {
        self.name
    }

    /// Opens this file with its own cursor, sharing the archive bytes and metadata.
    pub fn reader(&mut self) -> ZipResult<ZipFile<'_, Cursor<&'a [u8]>>> {
        self.archive.by_name(self.name)
    }
}
