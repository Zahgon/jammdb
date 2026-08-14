use std::{
    alloc::Layout,
    collections::{BTreeMap, BTreeSet},
    mem::size_of,
    ptr::NonNull,
};

use bumpalo::Bump;

use crate::{
    meta::Meta,
    page::{Page, PageID},
    Result,
};

pub(crate) struct TxFreelist {
    pub(crate) meta: Meta,
    pub(crate) inner: Freelist,
    pub(crate) pages: BTreeMap<u64, (NonNull<u8>, usize)>,
    pub(crate) arena: Bump,
}

impl<'a> TxFreelist {
    pub(crate) fn new(meta: Meta, inner: Freelist) -> TxFreelist { panic!("STUB: not implemented") }

    pub(crate) fn free(&mut self, page_id: PageID, num_pages: u64) { panic!("STUB: not implemented") }

    pub(crate) fn allocate<'b>(&'b mut self, bytes: u64) -> Result<&'a mut Page> { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub(crate) struct Freelist {
    free_pages: BTreeSet<PageID>,
    pending_pages: BTreeMap<u64, Vec<PageID>>,
}

const HEADER_SIZE: u64 = size_of::<Page>() as u64;
const PAGE_ID_SIZE: u64 = size_of::<PageID>() as u64;

impl Freelist {
    pub(crate) fn new() -> Freelist { panic!("STUB: not implemented") }

    pub(crate) fn init(&mut self, free_pages: &[PageID]) { panic!("STUB: not implemented") }

    pub(crate) fn free(&mut self, tx_id: u64, page_id: PageID) { panic!("STUB: not implemented") }

    pub(crate) fn release(&mut self, tx_id: u64) { panic!("STUB: not implemented") }

    pub(crate) fn allocate(&mut self, num_pages: usize) -> Option<PageID> { panic!("STUB: not implemented") }

    pub(crate) fn pages(&self) -> Vec<PageID> { panic!("STUB: not implemented") }

    pub(crate) fn size(&self) -> u64 { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{errors::Result, testutil::RandomFile, OpenOptions};

    fn freelist_from_vec(v: Vec<PageID>) -> Freelist {
        let mut freelist = Freelist {
            free_pages: v.iter().cloned().collect(),
            pending_pages: BTreeMap::new(),
        };
        freelist.init(v.as_slice());
        freelist
    }

    #[test]
    fn test_allocate() {
        let mut freelist = freelist_from_vec(vec![2, 4, 6, 8, 9, 10]);
        assert_eq!(freelist.allocate(4), None);
        assert_eq!(freelist.allocate(1), Some(2));
        assert_eq!(
            freelist.free_pages.iter().cloned().collect::<Vec<u64>>(),
            vec![4, 6, 8, 9, 10]
        );
        assert_eq!(freelist.allocate(1), Some(4));
        assert_eq!(
            freelist.free_pages.iter().cloned().collect::<Vec<u64>>(),
            vec![6, 8, 9, 10]
        );
        assert_eq!(freelist.allocate(3), Some(8));
        assert_eq!(
            freelist.free_pages.iter().cloned().collect::<Vec<u64>>(),
            vec![6]
        );
        assert_eq!(freelist.allocate(1), Some(6));
        assert_eq!(
            freelist.free_pages.iter().cloned().collect::<Vec<u64>>(),
            vec![]
        );
        assert_eq!(freelist.allocate(1), None);
    }

    #[test]
    fn test_free() {
        let mut freelist = Freelist::new();

        freelist.free(1, 5);
        assert_eq!(freelist.pending_pages.len(), 1);
        assert_eq!(freelist.pending_pages.get(&1), Some(&vec![5]));
        freelist.free(1, 4);
        assert_eq!(freelist.pending_pages.len(), 1);
        assert_eq!(freelist.pending_pages.get(&1), Some(&vec![5, 4]));
        freelist.free(1, 3);
        assert_eq!(freelist.pending_pages.len(), 1);
        assert_eq!(freelist.pending_pages.get(&1), Some(&vec![5, 4, 3]));
        freelist.free(2, 7);
        assert_eq!(freelist.pending_pages.len(), 2);
        assert_eq!(freelist.pending_pages.get(&1), Some(&vec![5, 4, 3]));
        assert_eq!(freelist.pending_pages.get(&2), Some(&vec![7]));
        assert_eq!(freelist.free_pages, BTreeSet::new());
    }

    #[test]
    fn test_pages() {
        let mut freelist = freelist_from_vec(vec![1, 2, 3, 4, 5]);

        assert_eq!(freelist.pages(), vec![1, 2, 3, 4, 5]);
        freelist.free(2, 9);
        freelist.free(2, 10);
        freelist.free(2, 11);
        assert_eq!(freelist.pages(), vec![1, 2, 3, 4, 5, 9, 10, 11]);

        freelist.free(1, 6);
        freelist.free(1, 7);
        freelist.free(1, 8);
        assert_eq!(freelist.pages(), vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    }

    #[test]
    fn test_release() {
        let mut freelist = Freelist::new();

        freelist.free(1, 5);
        freelist.free(1, 10);
        freelist.free(1, 7);

        assert_eq!(freelist.free_pages.len(), 0);
        assert_eq!(freelist.pending_pages.len(), 1);
        freelist.release(1);
        assert_eq!(freelist.free_pages.len(), 0);
        assert_eq!(freelist.pending_pages.len(), 1);

        freelist.release(2);
        assert_eq!(freelist.free_pages.len(), 3);
        assert_eq!(freelist.pending_pages.len(), 0);
        assert_eq!(freelist.pages(), vec![5, 7, 10]);
    }

    #[test]
    fn test_size() {
        let freelist = freelist_from_vec(vec![1, 2, 3]);
        assert_eq!(freelist.size(), HEADER_SIZE + (PAGE_ID_SIZE * 3));
    }

    #[test]
    fn test_allocate_no_freelist() -> Result<()> {
        let random_file = RandomFile::new();
        let db = OpenOptions::new()
            .pagesize(1024)
            .num_pages(4)
            .open(&random_file)?;
        let tx = db.tx(false)?;
        let tx = tx.inner.borrow_mut();
        let mut freelist = tx.freelist.borrow_mut();
        
        assert_eq!(freelist.inner.pages().len(), 0);
        assert_eq!(tx.meta.num_pages, 4);
        
        let page = freelist.allocate(1024)?;
        assert!(page.id == 4);
        assert!(page.overflow == 0);
        
        let page = freelist.allocate(512)?;
        assert!(page.id == 5);
        assert!(page.overflow == 0);

        let page = freelist.allocate(10240)?;
        assert!(page.id == 6);
        assert!(page.overflow == 9);

        let page = freelist.allocate(1234)?;
        assert!(page.id == 16);
        assert!(page.overflow == 1);

        Ok(())
    }

    #[test]
    fn test_allocate_freelist() -> Result<()> {
        let random_file = RandomFile::new();
        let db = OpenOptions::new()
            .pagesize(1024)
            .num_pages(100)
            .open(&random_file)?;
        let tx = db.tx(false)?;
        let tx = tx.inner.borrow_mut();
        let mut freelist = tx.freelist.borrow_mut();

        for page in [10_u64, 11, 13, 14, 15].iter() {
            freelist.free(*page, 1);
        }
        freelist.inner.release(1);
        freelist.meta.num_pages = 99;

        let page = freelist.allocate(1024)?;
        assert!(page.id == 10);
        assert!(page.overflow == 0);
        
        let page = freelist.allocate(512)?;
        assert!(page.id == 11);
        assert!(page.overflow == 0);

        let page = freelist.allocate(3000)?;
        assert!(page.id == 13);
        assert!(page.overflow == 2);

        let page = freelist.allocate(100)?;
        assert!(page.id == 99);
        assert!(page.overflow == 0);
        Ok(())
    }

    #[test]
    fn test_tx_free() -> Result<()> {
        let random_file = RandomFile::new();
        let db = OpenOptions::new()
            .pagesize(1024)
            .num_pages(100)
            .open(&random_file)?;
        let tx = db.tx(false)?;
        let tx = tx.inner.borrow_mut();
        let mut freelist = tx.freelist.borrow_mut();

        assert_eq!(tx.meta.tx_id, 0);
        assert_eq!(freelist.inner.pages().len(), 0);
        freelist.free(80, 1);
        assert_eq!(freelist.inner.pages(), vec![80]);
        freelist.free(100, 6);
        assert_eq!(
            freelist.inner.pages(),
            vec![80, 100, 101, 102, 103, 104, 105]
        );

        Ok(())
    }
}
