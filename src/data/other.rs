use std::io::Cursor;

use bytes::Bytes;
use yoke::Yokeable;
use zip::{ZipArchive, result::ZipResult};

#[derive(Yokeable, Debug, Clone, Copy)]
pub struct JustFile;

/// A resolved archive containing native libraries.
#[derive(Yokeable, Debug)]
pub struct ZippedNatives {
    archive: ZipArchive<Cursor<Bytes>>,
}

impl ZippedNatives {
    pub fn new(data: Bytes) -> ZipResult<Self> {
        Ok(Self {
            archive: ZipArchive::new(Cursor::new(data))?,
        })
    }

    pub fn entries(&self) -> impl Iterator<Item = ZipEntry<'_>> + '_ {
        (0..self.archive.len()).map(|index| ZipEntry {
            archive: &self.archive,
            index,
        })
    }
}

/// A reference to an entry within a ZIP archive.
#[derive(Debug, Clone, Copy)]
pub struct ZipEntry<'a> {
    archive: &'a ZipArchive<Cursor<Bytes>>,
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

    pub fn reader(&self) -> ZipArchive<Cursor<Bytes>> {
        ZipArchive::clone(self.archive)
    }
}
