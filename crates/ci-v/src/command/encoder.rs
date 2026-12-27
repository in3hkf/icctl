use std::marker::PhantomData;

use crate::Bytes;

pub struct Empty;
pub struct Cn;
pub struct Sc;
pub struct Data;

pub struct Encoder<Step>(Vec<u8>, PhantomData<Step>);

impl<Step> Encoder<Step> {
    pub fn new() -> Encoder<Empty> {
        Encoder(Vec::new(), PhantomData)
    }
}

impl<Empty> Encoder<Empty> {
    pub fn cn(self, cn: u8) -> Encoder<Cn> {
        let Encoder(mut v, _) = self;
        v.push(cn);
        Encoder(v, PhantomData)
    }
}

impl<Cn> Encoder<Cn> {
    pub fn sc(self, sc: &[u8]) -> Encoder<Sc> {
        let Encoder(mut v, _) = self;
        v.extend_from_slice(sc);
        Encoder(v, PhantomData)
    }
}

impl<Sc> Encoder<Sc> {
    pub fn data(self, data: Option<Bytes>) -> Encoder<Data> {
        let Encoder(mut v, _) = self;
        if let Some(b) = data {
            v.extend_from_slice(&b);
        }
        Encoder(v, PhantomData)
    }
}

impl<Data> Encoder<Data> {
    pub fn encode(self) -> Bytes {
        let Encoder(v, _) = self;
        Bytes::from_iter(v)
    }
}
