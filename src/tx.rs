use std::{
    cell::RefCell,
    collections::HashSet,
    fs::File,
    io::{Seek, SeekFrom, Write},
    marker::PhantomData,
    rc::Rc,
    sync::{MutexGuard, RwLockReadGuard},
};

use crate::{
    bucket::{Bucket, BucketMeta, InnerBucket},
    bytes::ToBytes,
    cursor::ToBuckets,
    db::{DB, MIN_ALLOC_SIZE},
    errors::{Error, Result},
    freelist::TxFreelist,
    meta::Meta,
    node::Node,
    page::{Page, PageID, Pages},
    BucketName,
};

pub(crate) enum TxLock<'tx> {
    Rw(MutexGuard<'tx, File>),
    Ro(RwLockReadGuard<'tx, ()>),
}

impl<'tx> TxLock<'tx> {
    fn writable(&self) -> bool { panic!("STUB: not implemented") }
}

pub struct Tx<'tx> {
    pub(crate) inner: RefCell<TxInner<'tx>>,
}

pub(crate) struct TxInner<'tx> {
    pub(crate) db: &'tx DB,
    pub(crate) lock: TxLock<'tx>,
    pub(crate) root: Rc<RefCell<InnerBucket<'tx>>>,
    pub(crate) meta: Meta,
    pub(crate) freelist: Rc<RefCell<TxFreelist>>,
    pages: Pages,
    num_freelist_pages: u64,
}

impl<'tx> Tx<'tx> {
    pub(crate) fn new(db: &'tx DB, writable: bool) -> Result<Tx<'tx>> { panic!("STUB: not implemented") }

    pub(crate) fn writable(&self) -> bool { panic!("STUB: not implemented") }

    pub fn get_bucket<'b, T: ToBytes<'tx>>(&'b self, name: T) -> Result<Bucket<'b, 'tx>> { panic!("STUB: not implemented") }

    pub fn create_bucket<'b, T: ToBytes<'tx>>(&'b self, name: T) -> Result<Bucket<'b, 'tx>> { panic!("STUB: not implemented") }

    pub fn get_or_create_bucket<'b, T: ToBytes<'tx>>(&'b self, name: T) -> Result<Bucket<'b, 'tx>> { panic!("STUB: not implemented") }

    pub fn delete_bucket<T: ToBytes<'tx>>(&self, key: T) -> Result<()> { panic!("STUB: not implemented") }

    pub fn buckets<'b>(&'b self) -> impl Iterator<Item = (BucketName<'b, 'tx>, Bucket<'b, 'tx>)> {
        let tx = self.inner.borrow();
        let bucket = Bucket {
            inner: tx.root.clone(),
            freelist: tx.freelist.clone(),
            writable: tx.lock.writable(),
            _phantom: PhantomData,
        };
        bucket.cursor().to_buckets()
    }

    pub fn commit(self) -> Result<()> { panic!("STUB: not implemented") }

    pub(crate) fn check(&self) -> Result<()> { panic!("STUB: not implemented") }
}

impl<'tx> TxInner<'tx> {
    fn write_data(&mut self, freelist: &mut TxFreelist) -> Result<()> { panic!("STUB: not implemented") }

    fn check(&self) -> Result<()> { panic!("STUB: not implemented") }
}

impl<'tx> Drop for TxInner<'tx> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use std::mem::size_of;

    use super::*;
    use crate::{
        db::{OpenOptions, DB},
        testutil::RandomFile,
    };

    #[test]
    fn test_ro_txs() -> Result<()> {
        let random_file = RandomFile::new();
        let db = DB::open(&random_file)?;

        {
            let tx = db.tx(true)?;
            assert!(tx.create_bucket("abc").is_ok());
            tx.commit()?;
        }

        let tx = db.tx(false)?;
        assert!(tx.create_bucket("def").is_err());
        let b = tx.get_bucket("abc")?;
        assert_eq!(b.put("key", "value"), Err(Error::ReadOnlyTx));
        assert_eq!(b.delete("key"), Err(Error::ReadOnlyTx));
        assert_eq!(b.create_bucket("dev").err(), Some(Error::ReadOnlyTx));
        assert_eq!(tx.commit(), Err(Error::ReadOnlyTx));

        Ok(())
    }

    #[test]
    fn test_concurrent_txs() -> Result<()> {
        let random_file = RandomFile::new();
        let db = OpenOptions::new()
            .pagesize(1024)
            
            .num_pages(10)
            .open(&random_file)?;
        {
            
            let tx = db.tx(false)?;
            assert!(!tx.writable());
            let tx = tx.inner.borrow_mut();
            assert_eq!(tx.pages.data.len(), 1024 * 10);
            assert!(!tx.lock.writable());
            {
                let open_ro_txs = tx.db.inner.open_ro_txs.lock().unwrap();
                assert_eq!(open_ro_txs.len(), 1);
                assert_eq!(open_ro_txs[0], tx.meta.tx_id);
            }
            {
                
                let tx = db.tx(true)?;
                assert!(tx.writable());
                {
                    {
                        let inner = tx.inner.borrow_mut();
                        assert_eq!(inner.meta.tx_id, 1);
                        let freelist = inner.freelist.borrow();
                        assert_eq!(freelist.inner.pages(), vec![]);
                    }
                    let b = tx.create_bucket("abc")?;
                    b.put("123", "456")?;
                }
                tx.commit()?;
            }
            {
                
                let tx = db.tx(true)?;
                assert!(tx.writable());
                {
                    {
                        let inner = tx.inner.borrow_mut();
                        let freelist = inner.freelist.borrow();
                        assert_eq!(inner.meta.tx_id, 2);
                        assert_eq!(freelist.inner.pages(), vec![2, 3]);
                    }
                    let b = tx.get_bucket("abc")?;
                    b.put("123", "456")?;
                }
                tx.commit()?;
            }
            
        }
        {
            
            let tx = db.tx(true)?;
            assert!(tx.writable());
            let inner = tx.inner.borrow_mut();
            let mut freelist = inner.freelist.borrow_mut();
            assert_eq!(freelist.inner.pages(), vec![2, 3, 4, 5, 6]);
            
            assert_eq!(freelist.meta.num_pages, 10);
            let page = freelist.allocate(size_of::<Page>() as u64)?;
            assert!(page.id == 2);
            assert!(page.overflow == 0);

            let page = freelist.allocate(size_of::<Page>() as u64)?;
            assert!(page.id == 3);
            assert!(page.overflow == 0);

            let page = freelist.allocate(size_of::<Page>() as u64)?;
            assert!(page.id == 4);
            assert!(page.overflow == 0);

            let page = freelist.allocate(size_of::<Page>() as u64)?;
            assert!(page.id == 5);
            assert!(page.overflow == 0);

            let page = freelist.allocate(size_of::<Page>() as u64)?;
            assert!(page.id == 6);
            assert!(page.overflow == 0);

            assert_eq!(freelist.meta.num_pages, 10);
            let page = freelist.allocate(size_of::<Page>() as u64)?;
            assert!(page.id == 10);
            assert!(page.overflow == 0);
            assert_eq!(freelist.meta.num_pages, 11);
            assert_eq!(freelist.inner.pages(), vec![]);
        }
        Ok(())
    }
}
