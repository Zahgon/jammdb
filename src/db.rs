#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    fs::{File, OpenOptions as FileOpenOptions},
    io::Write,
    path::Path,
    sync::{Arc, Mutex, RwLock},
};

use fs4::FileExt;
use memmap2::Mmap;
use page_size::get as get_page_size;

use crate::{
    bucket::BucketMeta, errors::Result, freelist::Freelist, meta::Meta, page::Page, tx::Tx,
};

const MAGIC_VALUE: u32 = 0x00AB_CDEF;
const VERSION: u32 = 1;

pub(crate) const MIN_ALLOC_SIZE: u64 = 8 * 1024 * 1024;

const DEFAULT_NUM_PAGES: usize = 32;

pub struct OpenOptions {
    pagesize: u64,
    num_pages: usize,
    flags: DBFlags,
}

impl OpenOptions {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn pagesize(mut self, pagesize: u64) -> Self { panic!("STUB: not implemented") }

    pub fn num_pages(mut self, num_pages: usize) -> Self { panic!("STUB: not implemented") }

    pub fn strict_mode(mut self, strict_mode: bool) -> Self { panic!("STUB: not implemented") }

    pub fn mmap_populate(mut self, mmap_populate: bool) -> Self { panic!("STUB: not implemented") }

    pub fn direct_writes(mut self, direct_writes: bool) -> Self { panic!("STUB: not implemented") }

    pub fn open<P: AsRef<Path>>(self, path: P) -> Result<DB> { panic!("STUB: not implemented") }
}

impl Default for OpenOptions {
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub(crate) struct DBFlags {
    pub(crate) strict_mode: bool,
    pub(crate) mmap_populate: bool,
    pub(crate) direct_writes: bool,
}

#[derive(Clone)]
pub struct DB {
    pub(crate) inner: Arc<DBInner>,
}

impl DB {
    
    pub fn open<P: AsRef<Path>>(path: P) -> Result<DB> { panic!("STUB: not implemented") }

    pub fn tx(&self, writable: bool) -> Result<Tx> { panic!("STUB: not implemented") }

    pub fn pagesize(&self) -> u64 { panic!("STUB: not implemented") }

    pub fn check(&self) -> Result<()> { panic!("STUB: not implemented") }
}
pub(crate) struct DBInner {
    pub(crate) data: Mutex<Arc<Mmap>>,
    pub(crate) mmap_lock: RwLock<()>,
    pub(crate) freelist: Mutex<Freelist>,
    pub(crate) file: Mutex<File>,
    pub(crate) open_ro_txs: Mutex<Vec<u64>>,
    pub(crate) flags: DBFlags,

    pub(crate) pagesize: u64,
}

impl DBInner {
    pub(crate) fn open(file: File, pagesize: u64, flags: DBFlags) -> Result<DBInner> { panic!("STUB: not implemented") }

    pub(crate) fn resize(&self, file: &File, new_size: u64) -> Result<Arc<Mmap>> { panic!("STUB: not implemented") }

    pub(crate) fn meta(&self) -> Result<Meta> { panic!("STUB: not implemented") }
}

fn init_file(path: &Path, pagesize: u64, num_pages: usize, direct_write: bool) -> Result<File> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::RandomFile;

    #[test]
    fn test_open_options() {
        assert_ne!(get_page_size(), 5000);
        let random_file = RandomFile::new();
        {
            let db = OpenOptions::new()
                .pagesize(5000)
                .num_pages(100)
                .open(&random_file)
                .unwrap();
            assert_eq!(db.pagesize(), 5000);
        }
        {
            let metadata = random_file.path.metadata().unwrap();
            assert!(metadata.is_file());
            assert_eq!(metadata.len(), 500_000);
        }
        {
            let db = OpenOptions::new()
                .pagesize(5000)
                .num_pages(100)
                .open(&random_file)
                .unwrap();
            assert_eq!(db.pagesize(), 5000);
        }
    }

    #[test]
    #[should_panic]
    fn test_open_options_min_pages() {
        OpenOptions::new().num_pages(3);
    }

    #[test]
    #[should_panic]
    fn test_open_options_min_pagesize() {
        OpenOptions::new().pagesize(1000);
    }

    #[test]
    #[should_panic]
    fn test_different_pagesizes() {
        assert_ne!(get_page_size(), 5000);
        let random_file = RandomFile::new();
        {
            let db = OpenOptions::new()
                .pagesize(5000)
                .num_pages(100)
                .open(&random_file)
                .unwrap();
            assert_eq!(db.pagesize(), 5000);
        }
        DB::open(&random_file).unwrap();
    }
}

#[cfg(unix)]
fn mmap(file: &File, populate: bool) -> Result<Mmap> { panic!("STUB: not implemented") }

#[cfg(windows)]
fn mmap(file: &File, populate: bool) -> Result<Mmap> { panic!("STUB: not implemented") }

#[cfg(any(target_os = "linux", target_os = "android"))]
const O_DIRECT: libc::c_int = libc::O_DIRECT;

#[cfg(not(any(target_os = "linux", target_os = "android")))]
const O_DIRECT: libc::c_int = 0;

#[cfg(unix)]
fn open_file<P: AsRef<Path>>(path: P, create: bool, direct_write: bool) -> Result<File> { panic!("STUB: not implemented") }

#[cfg(windows)]
fn open_file<P: AsRef<Path>>(path: P, create: bool, direct_write: bool) -> Result<File> { panic!("STUB: not implemented") }
