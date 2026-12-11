use std::{
    collections::{HashMap, VecDeque},
    sync::mpsc::{RecvTimeoutError, Sender, channel},
    thread::{self, JoinHandle},
    time::Duration,
};

use ci_v_link::{
    driver::{Driver, DriverError, ErrorKind},
    frame::Frame,
};

use crate::{
    connector::Connector,
    radio::Model,
    types::{Address, Bytes},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    pub cn: u8,
    pub sc: &'static [u8],
}

impl Key {
    pub(crate) fn search<F: Frame>(&self, in_frame: F) -> bool {
        false
    }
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
pub struct Subscriber {
    cn: u8,
    sc: &'static [u8],
    sub: Sender<Bytes>,
}

#[derive(Debug, Clone)]
pub(crate) enum Control {
    Require(Request),
    Subscribe(Subscriber),
}

pub(crate) enum ControllerExitState {
    FactoryError(String),
    ControlChClosed,
    DriverError(String),
}

pub(crate) struct Controller {
    address: Option<Address>,
    sender: Sender<Control>,
    handle: JoinHandle<ControllerExitState>,
}

impl Controller {
    pub(crate) fn get_address(&self) -> u8 {
        match self.address {
            Some(ref addr) => addr.get(),
            None => 0xE0,
        }
    }
}

pub(crate) fn controller<M, D, C>(connector: C) -> Controller
where
    M: Model,
    D: Driver,
    C: Connector<M, Driver = D> + Send + 'static,
{
    let (tx, rx) = channel();

    let handle = thread::spawn(move || {
        let mut driver = match connector.connect() {
            Ok(d) => d,
            Err(e) => {
                return ControllerExitState::FactoryError(format!("{e}"));
            }
        };
        let mut requests: VecDeque<Request> = VecDeque::new();
        let mut subscribers: HashMap<Key, Vec<Subscriber>> = HashMap::new();

        loop {
            // Ricevo i nuovi Control
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(control) => match control {
                    Control::Require(request) => {
                        requests.push_back(request);
                    }
                    Control::Subscribe(subscriber) => {
                        subscribers
                            .entry(Key::from(&subscriber))
                            .or_default()
                            .push(subscriber);
                    }
                },
                Err(e) => match e {
                    RecvTimeoutError::Timeout => (),
                    RecvTimeoutError::Disconnected => {
                        eprintln!("Controller control channel closed!");
                        return ControllerExitState::ControlChClosed;
                    }
                },
            }
            // Ricevo dal driver
            match driver.receive_frame() {
                Ok(_) => todo!(),
                Err(e) if e.kind() != ErrorKind::Disconnected => continue,
                Err(e) => {
                    eprintln!("Receiving from radio reports an uncoverable error: {e}.");
                    return ControllerExitState::DriverError(format!("{e}"));
                }
            }
        }
    });

    Controller {
        sender: tx,
        handle,
        address: None,
    }
}
