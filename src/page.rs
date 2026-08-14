use std::{
    io::Write,
    mem::size_of,
    slice::{from_raw_parts, from_raw_parts_mut},
    sync::Arc,
};

use memmap2::Mmap;

use crate::{
    errors::Result,
    meta::{Meta, OldMeta},
    node::{Node, NodeData, NodeType},
};

pub(crate) type PageID = u64;

pub(crate) type PageType = u8;

#[derive(Clone)]
pub(crate) struct Pages {
    pub(crate) data: Arc<Mmap>,
    pub(crate) pagesize: u64,
}

impl Pages {
    pub fn new(data: Arc<Mmap>, pagesize: u64) -> Pages { panic!("STUB: not implemented") }

    #[inline]
    pub fn page<'a>(&self, id: PageID) -> &'a Page { panic!("STUB: not implemented") }
}

#[repr(C)]
#[derive(Debug)]
pub(crate) struct Page {
    
    pub(crate) id: PageID,
    pub(crate) page_type: PageType,
    
    pub(crate) count: u64,
    
    pub(crate) overflow: u64,
    
    pub(crate) ptr: u64,
}

impl Page {
    pub(crate) const TYPE_BRANCH: PageType = 0x01;
    pub(crate) const TYPE_LEAF: PageType = 0x02;
    pub(crate) const TYPE_META: PageType = 0x03;
    pub(crate) const TYPE_FREELIST: PageType = 0x04;

    #[inline]
    pub(crate) fn from_buf(buf: &[u8], id: PageID, pagesize: u64) -> &Page { panic!("STUB: not implemented") }

    pub(crate) fn meta(&self) -> &Meta { panic!("STUB: not implemented") }

    pub(crate) fn old_meta(&self) -> &OldMeta { panic!("STUB: not implemented") }

    pub(crate) fn meta_mut(&mut self) -> &mut Meta { panic!("STUB: not implemented") }

    pub(crate) fn freelist(&self) -> &[PageID] { panic!("STUB: not implemented") }

    pub(crate) fn freelist_mut(&mut self) -> &mut [PageID] { panic!("STUB: not implemented") }

    pub(crate) fn leaf_elements(&self) -> &[LeafElement] { panic!("STUB: not implemented") }

    pub(crate) fn branch_elements(&self) -> &[BranchElement] { panic!("STUB: not implemented") }

    pub(crate) fn leaf_elements_mut(&mut self) -> &mut [LeafElement] { panic!("STUB: not implemented") }

    pub(crate) fn branch_elements_mut(&mut self) -> &mut [BranchElement] { panic!("STUB: not implemented") }

    fn slice(&mut self, size: u64) -> &mut [u8] { panic!("STUB: not implemented") }

    pub(crate) fn write_node(&mut self, n: &Node, num_pages: u64) -> Result<()> { panic!("STUB: not implemented") }
}

#[repr(C)]
pub(crate) struct BranchElement {
    pub(crate) page: PageID,
    key_size: u64,
    pos: u64,
}

impl BranchElement {
    pub(crate) fn key<'a>(&self) -> &'a [u8] { panic!("STUB: not implemented") }
}

#[repr(C)]
pub(crate) struct LeafElement {
    pub(crate) node_type: NodeType,
    pos: u64,
    key_size: u64,
    value_size: u64,
}

impl LeafElement {
    pub(crate) fn key<'a>(&self) -> &'a [u8] { panic!("STUB: not implemented") }
    pub(crate) fn value<'a>(&self) -> &'a [u8] { panic!("STUB: not implemented") }
}
