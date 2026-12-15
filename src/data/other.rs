use std::io::Cursor;

use yoke::Yokeable;
use zip::{ZipArchive, result::ZipResult};

#[derive(Yokeable, Debug, Clone, Copy)]
pub struct JustFile;

/// A resolved archive containing native libraries.
#[derive(Yokeable, Debug)]
pub struct ZippedNatives<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
}

impl<'a> ZippedNatives<'a> {
    pub fn new(data: &'a [u8]) -> ZipResult<Self> {
        Ok(Self {
            archive: ZipArchive::new(Cursor::new(data))?,
        })
    }

    pub fn entries(&'a self) -> impl Iterator<Item = ZipEntry<'a>> + 'a {
        (0..self.archive.len()).map(|index| ZipEntry {
            archive: self.archive.clone(),
            index,
        })
    }
}

/// A reference to an entry within a ZIP archive.
#[derive(Debug, Clone)]
pub struct ZipEntry<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    index: usize,
}

impl<'a> ZipEntry<'a> {
    pub fn name(&'a self) -> &'a str {
        self.archive
            .name_for_index(self.index)
            .expect("validated ZIP entry")
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn reader(&self) -> ZipArchive<Cursor<&'a [u8]>> {
        self.archive.clone()
    }
}
