use std::{borrow::Cow, io::Cursor};

use zip::{ZipArchive, result::ZipResult};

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

    pub fn entries(&'a self) -> impl Iterator<Item = ZipEntry<'a>> + 'a {
        (0..self.archive.len()).map(|index| ZipEntry {
            archive: &self.archive,
            index,
        })
    }
}

/// A reference to an entry within a ZIP archive.
#[derive(Debug, Clone)]
pub struct ZipEntry<'a> {
    archive: &'a ZipArchive<Cursor<&'a [u8]>>,
    index: usize,
}

impl<'a> ZipEntry<'a> {
    pub fn name(&self) -> &'a str {
        self.archive
            .name_for_index(self.index)
            .expect("validated ZIP entry")
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn reader(&self) -> ZipArchive<Cursor<&'a [u8]>> {
        ZipArchive::clone(self.archive)
    }
}

#[derive(Debug, Clone)]
pub struct JvmPath<'a> {
    pub platform: &'a str,
    pub component: &'a str,
    pub path: Cow<'a, str>,
}
