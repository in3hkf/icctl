use std::{
    collections::HashMap,
    sync::mpsc::{Sender, channel},
    thread::{self, JoinHandle},
};

use ci_v_link::driver::{self, Driver};

use crate::types::Bytes;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    pub cn: u8,
    pub sc: &'static [u8],
}

impl From<&Request> for Key {
    fn from(r: &Request) -> Self {
        Key { cn: r.cn, sc: r.sc }
    }
}

impl From<&Subscriber> for Key {
    fn from(s: &Subscriber) -> Self {
        Key { cn: s.cn, sc: s.sc }
    }
}
#[derive(Debug, Clone)]
pub struct Request {
    cn: u8,
    sc: &'static [u8],
    cmd: Bytes,
    res: Sender<Bytes>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Frequency(Bytes),
    Mode(Bytes),
}

#[derive(Debug, Clone)]
pub struct Subscriber {
    cn: u8,
    sc: &'static [u8],
    sub: Sender<Event>,
}

#[derive(Debug, Clone)]
pub(crate) enum Control {
    Require(Request),
    Subscribe(Subscriber),
}

pub(crate) struct Controller {
    sender: Sender<Control>,
    handle: JoinHandle<()>,
}

pub(crate) fn controller<D, F>(factory: F) -> Controller
where
    D: Driver,
    F: FnOnce() -> Result<D, D::Error> + Send + 'static,
{
    let (tx, rx) = channel();

    let handle = thread::spawn(move || {
        let mut driver = factory();
        let mut requests: Vec<Request>;
        let mut subscribers: HashMap<Key, Vec<Subscriber>>;
    });

    Controller { sender: tx, handle }
}
