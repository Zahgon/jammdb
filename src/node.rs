use std::{cell::RefCell, mem::size_of, rc::Rc};

use crate::{
    bucket::{BucketMeta, InnerBucket, META_SIZE},
    bytes::Bytes,
    errors::Result,
    freelist::TxFreelist,
    page::{BranchElement, LeafElement, Page, PageID, PageType},
};

pub(crate) type NodeID = u64;

const HEADER_SIZE: u64 = size_of::<Page>() as u64;
const LEAF_SIZE: u64 = size_of::<LeafElement>() as u64;
const BRANCH_SIZE: u64 = size_of::<BranchElement>() as u64;
const MIN_KEYS_PER_NODE: usize = 2;
const FILL_PERCENT: f32 = 0.5;

pub(crate) struct Node<'n> {
    pub(crate) id: NodeID,
    pub(crate) page_id: PageID,
    pub(crate) num_pages: u64,
    pub(crate) children: Vec<NodeID>,
    pub(crate) data: NodeData<'n>,
    pub(crate) deleted: bool,
    pub(crate) original_key: Option<Bytes<'n>>,
    pub(crate) parent: Option<u64>,
    pagesize: u64,
    spilled: bool,
}

impl<'n> Node<'n> {
    
    pub(crate) fn new(id: NodeID, t: PageType, pagesize: u64) -> Node<'n> { panic!("STUB: not implemented") }

    pub(crate) fn from_page(id: NodeID, p: &Page, pagesize: u64) -> Node<'n> { panic!("STUB: not implemented") }

    pub(crate) fn with_data(id: NodeID, data: NodeData<'n>, pagesize: u64) -> Node<'n> { panic!("STUB: not implemented") }

    pub(crate) fn insert_child(&mut self, id: NodeID, key: Bytes) { panic!("STUB: not implemented") }

    pub(crate) fn insert_data<'a>(&'a mut self, leaf: Leaf<'n>) { panic!("STUB: not implemented") }

    pub(crate) fn insert_branch<'a>(
        &'a mut self,
        original_key: &Option<Bytes<'n>>,
        branch: Branch<'n>,
    ) { panic!("STUB: not implemented") }

    pub(crate) fn delete<'a>(&'a mut self, index: usize) -> Leaf<'n> { panic!("STUB: not implemented") }

    pub(crate) fn leaf(&self) -> bool { panic!("STUB: not implemented") }

    fn size(&self) -> u64 { panic!("STUB: not implemented") }

    pub(crate) fn needs_merging(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn spill<'a>(
        &'a mut self,
        bucket: &'a mut InnerBucket<'n>,
        tx_freelist: &'a mut TxFreelist,
        parent: Option<&'a mut Self>,
    ) -> Result<Option<PageID>> { panic!("STUB: not implemented") }

    pub(crate) fn split<'a>(
        &'a mut self,
        bucket: &'a mut InnerBucket<'n>,
    ) -> Option<Vec<Rc<RefCell<Node<'n>>>>> { panic!("STUB: not implemented") }

    pub(crate) fn write(&mut self, tx_freelist: &mut TxFreelist) -> Result<()> { panic!("STUB: not implemented") }

    fn allocate<'a>(&'a mut self, tx_freelist: &'a mut TxFreelist) -> Result<&'n mut Page> { panic!("STUB: not implemented") }

    pub(crate) fn free_page(&mut self, tx_freelist: &mut TxFreelist) { panic!("STUB: not implemented") }
}

pub(crate) enum NodeData<'a> {
    Branches(Vec<Branch<'a>>),
    Leaves(Vec<Leaf<'a>>),
}

impl<'a> NodeData<'a> {
    pub(crate) fn len(&self) -> usize { panic!("STUB: not implemented") }

    fn size(&self) -> u64 { panic!("STUB: not implemented") }

    pub(crate) fn first_key<'b>(&'b self) -> Bytes<'a> { panic!("STUB: not implemented") }

    pub(crate) fn merge(&mut self, other_data: &mut Self) { panic!("STUB: not implemented") }

    fn split_at<'b>(&'b mut self, index: usize) -> NodeData<'a> { panic!("STUB: not implemented") }
}

pub(crate) struct Branch<'a> {
    key: Bytes<'a>,
    pub(crate) page: PageID,
}

impl<'a> Branch<'a> {
    pub(crate) fn from_node<'b>(node: &'b Node<'a>) -> Branch<'a> { panic!("STUB: not implemented") }

    pub(crate) fn key(&self) -> &[u8] { panic!("STUB: not implemented") }

    pub(crate) fn key_size(&self) -> usize { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub(crate) enum Leaf<'a> {
    Bucket(Bytes<'a>, BucketMeta),
    Kv(Bytes<'a>, Bytes<'a>),
}

impl<'a> Leaf<'a> {
    pub(crate) fn from_leaf<'b>(l: &'b LeafElement) -> Leaf<'a> { panic!("STUB: not implemented") }

    pub(crate) fn node_type(&self) -> NodeType { panic!("STUB: not implemented") }

    pub(crate) fn key_bytes<'b>(&'b self) -> Bytes<'a> { panic!("STUB: not implemented") }

    pub(crate) fn key(&self) -> &[u8] { panic!("STUB: not implemented") }

    pub(crate) fn value(&self) -> &[u8] { panic!("STUB: not implemented") }

    pub(crate) fn size(&self) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn is_kv(&self) -> bool { panic!("STUB: not implemented") }
}

pub(crate) type NodeType = u8;

impl<'n> Node<'n> {
    pub(crate) const TYPE_DATA: NodeType = 0x00;
    pub(crate) const TYPE_BUCKET: NodeType = 0x01;
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        testutil::{rand_bytes, RandomFile},
        OpenOptions,
    };

    #[test]
    fn test_split() -> Result<()> {
        let random_file = RandomFile::new();
        let db = OpenOptions::new().pagesize(1024).open(&random_file)?;
        
        {
            let tx = db.tx(true)?;
            let b = tx.create_bucket("a")?;
            let mut data = HashMap::new();
            
            for key in ["a", "b", "c", "d", "e", "f"] {
                let value = rand_bytes(512);
                b.put(key, value.clone())?;
                data.insert(key, value);
            }
            {
                
                let mut b = b.inner.borrow_mut();
                assert!(b.nodes.len() == 1);

                let tx_freelist = tx.inner.borrow().freelist.clone();
                let mut tx_freelist = tx_freelist.borrow_mut();
                b.spill(&mut tx_freelist)?;
                
                assert!(b.nodes.len() == 4);
                
                let branch_node = &b.nodes[3];
                let branch_node = branch_node.borrow();
                if let NodeData::Branches(branches) = &branch_node.data {
                    assert!(branches.len() == 3);

                    assert!(branches[0].key() == b"a");
                    assert!(branches[0].page == 7);

                    assert!(branches[1].key() == b"c");
                    assert!(branches[1].page == 10);

                    assert!(branches[2].key() == b"e");
                    assert!(branches[2].page == 13);
                } else {
                    panic!("Node 3 should have been a branch node")
                }
                
                for (n, keys) in b.nodes[0..=2]
                    .iter()
                    .zip([["a", "b"], ["c", "d"], ["e", "f"]])
                {
                    let n = n.borrow();
                    assert!(n.data.len() == 2);
                    match &n.data {
                        NodeData::Leaves(leaves) => {
                            for (kv, key) in leaves.iter().zip(keys) {
                                assert!(kv.key() == key.as_bytes());
                                assert!(kv.value() == data[key]);
                            }
                        }
                        _ => panic!("Must be a leaf node"),
                    }
                }
            }
        }
        Ok(())
    }
}
