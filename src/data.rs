use std::marker::PhantomData;

use crate::{bytes::Bytes, node::Leaf, ToBytes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Data<'b, 'tx> {
    
    Bucket(BucketName<'b, 'tx>),
    
    KeyValue(KVPair<'b, 'tx>),
}

impl<'b, 'tx> Data<'b, 'tx> {
    
    pub fn is_kv(&self) -> bool { panic!("STUB: not implemented") }

    pub fn kv(&self) -> &KVPair { panic!("STUB: not implemented") }

    pub fn key(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl<'b, 'tx> From<Leaf<'tx>> for Data<'b, 'tx> {
    fn from(val: Leaf<'tx>) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BucketName<'b, 'tx> {
    name: Bytes<'tx>,
    _phantom: PhantomData<&'b ()>,
}

impl<'b, 'tx> BucketName<'b, 'tx> {
    pub(crate) fn new(name: Bytes<'tx>) -> Self { panic!("STUB: not implemented") }

    pub fn name(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl<'b, 'tx> ToBytes<'tx> for BucketName<'b, 'tx> {
    fn to_bytes(self) -> Bytes<'tx> { panic!("STUB: not implemented") }
}

impl<'b, 'tx> ToBytes<'tx> for &BucketName<'b, 'tx> {
    fn to_bytes(self) -> Bytes<'tx> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KVPair<'b, 'tx> {
    key: Bytes<'tx>,
    value: Bytes<'tx>,
    _phantom: PhantomData<&'b ()>,
}

impl<'b, 'tx> KVPair<'b, 'tx> {
    pub(crate) fn new(key: Bytes<'tx>, value: Bytes<'tx>) -> Self { panic!("STUB: not implemented") }

    pub fn key(&self) -> &[u8] { panic!("STUB: not implemented") }

    pub fn value(&self) -> &[u8] { panic!("STUB: not implemented") }

    pub fn kv(&self) -> (&[u8], &[u8]) { panic!("STUB: not implemented") }
}

impl<'b, 'tx> From<(Bytes<'tx>, Bytes<'tx>)> for KVPair<'b, 'tx> {
    fn from(val: (Bytes<'tx>, Bytes<'tx>)) -> Self { panic!("STUB: not implemented") }
}

impl<'b, 'tx> From<Leaf<'tx>> for Option<KVPair<'b, 'tx>> {
    fn from(val: Leaf<'tx>) -> Self { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kv_pair() {
        let k = vec![1, 2, 3, 4];
        let v = vec![5, 6, 7, 8, 9, 0];

        let kv = KVPair::new(Bytes::Slice(&k), Bytes::Slice(&v));
        assert_eq!(kv.key(), &k[..]);
        assert_eq!(kv.value(), &v[..]);

        let kv = KVPair::new(Bytes::Slice(&k), Bytes::Slice(&v));
        assert_eq!(kv.key(), &k[..]);
        assert_eq!(kv.value(), &v[..]);
    }

}
