use std::{cell::RefCell, rc::Rc};

use crate::{
    node::{Leaf, Node, NodeData, NodeID},
    page::{Page, PageID},
};

#[derive(Clone, Copy)]
pub(crate) enum PageNodeID {
    Page(PageID),
    Node(NodeID),
}

pub(crate) enum PageNode<'a> {
    Page(&'a Page),
    Node(Rc<RefCell<Node<'a>>>),
}

impl<'a> PageNode<'a> {
    pub fn id(&self) -> PageNodeID { panic!("STUB: not implemented") }
    pub fn leaf(&self) -> bool { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn index_page(&self, index: usize) -> PageID { panic!("STUB: not implemented") }

    pub fn index(&self, key: &[u8]) -> (usize, bool) { panic!("STUB: not implemented") }

    pub fn val<'b>(&'b self, index: usize) -> Option<Leaf<'a>> { panic!("STUB: not implemented") }
}
