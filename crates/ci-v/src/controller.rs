use std::{
    collections::{HashMap, VecDeque},
    sync::mpsc::{Sender, TryRecvError, channel},
    thread::{self, JoinHandle},
    time::Duration,
};

use ci_v_link::{
    driver::{Driver, DriverError, ErrorKind},
    frame::Frame,
};

use crate::{
    connector::Connector,
    radio::{Model, Radio},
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
    sender: Sender<Control>,
    handle: JoinHandle<ControllerExitState>,
}

pub(crate) fn controller<M, D, C>(radio: &Radio<M>, connector: C) -> Controller
where
    M: Model,
    D: Driver,
    C: Connector<M, Driver = D> + Send + 'static,
{
    let (tx, rx) = channel();

    let radio_address = radio.get_radio_address();
    let controller_address = radio.get_controller_address();

    let handle = thread::spawn(move || {
        let radio_address = radio_address;
        let controller_address = controller_address;

        let mut driver = match connector.connect() {
            Ok(d) => d,
            Err(e) => {
                return ControllerExitState::FactoryError(format!("{e}"));
            }
        };

        let mut current_request: Option<Request> = None;
        let mut requests: VecDeque<Request> = VecDeque::new();
        let mut subscribers: HashMap<Key, Vec<Subscriber>> = HashMap::new();

        loop {
            // Ricevo i nuovi Control
            match rx.try_recv() {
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
                    TryRecvError::Empty => (),
                    TryRecvError::Disconnected => {
                        eprintln!("Controller control channel closed!");
                        return ControllerExitState::ControlChClosed;
                    }
                },
            }

            // Se nessuna richesta è presente, invio la prossima richiesta in coda.
            if current_request.is_none() {
                if let Some(r) = requests.pop_front() {
                    // driver.send_frame(...) TODO! Aggiungere helper per creare Frame da Request.
                    current_request = Some(r);
                    // TODO! Valutare se aggiungere la gestione di un timeout per la ricezione della
                    // risposta a tale request. Infatti se gli eventi di transceiver sono attivi e
                    // l'utente ha agito sulla sintonia o sul mode tale richiesta non otterà mai una
                    // risposta.
                }
            }

            // Ricevo dal driver
            match driver.receive_frame() {
                Ok(_) => todo!(),
                // TODO! In caso di qualche errore nella gestione del frame ricevuto
                //       forse vale la pena pensare ad un canale di segnalazione al
                //       quale ControlledRadio può sottoscriversi per ricevere tali
                //       segnalazioni.
                Err(e) if e.kind() != ErrorKind::Disconnected => continue,
                Err(e) => {
                    eprintln!("Receiving from radio reports an uncoverable error: {e}.");
                    return ControllerExitState::DriverError(format!("{e}"));
                }
            }

            // TODO! Eventuale gestione del timeout per current_request.
        }
    });

    Controller { sender: tx, handle }
}
