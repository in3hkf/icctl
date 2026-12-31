use std::{
    collections::{HashMap, VecDeque},
    sync::mpsc::{Sender, TryRecvError, channel},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use ci_v_link::{
    driver::{Driver, DriverError, ErrorKind},
    frame::Frame,
};
use thiserror::Error;

use crate::{
    FrameBuilder,
    connector::Connector,
    radio::{BROADCAST, Model, Radio},
    types::{Address, Bytes},
};

const REQ_TIMEOUT_MS: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    pub cn: u8,
    pub sc: &'static [u8],
}

impl Key {
    fn data_area<'a, F: Frame>(&self, frame: &'a F) -> Option<&'a [u8]> {
        let [_da, _sa, cn, rest @ ..] = frame.payload() else {
            return None;
        };

        if *cn != self.cn {
            return None;
        }

        rest.strip_prefix(self.sc)
    }

    pub(crate) fn is_in<F: Frame>(&self, frame: &F) -> bool {
        self.data_area(frame).is_some()
    }

    pub(crate) fn extract<F: Frame>(&self, frame: &F) -> Option<Bytes> {
        self.data_area(frame)
            .map(|data| Bytes::from_iter(data.iter().copied()))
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
pub struct Report {
    reporter: Sender<String>,
}

/// Contenuto di una risposta ricevuta dalla radio.
#[derive(Debug, Clone)]
pub enum Answer {
    Ok,
    Ng,
    /// Solo la parte data di un comando.
    Data(Bytes),
}

#[derive(Debug, Clone)]
pub enum Response {
    Timeout,
    Received(Answer),
}

#[derive(Debug, Clone)]
pub struct Request {
    pub(crate) cn: u8,
    pub(crate) sc: &'static [u8],
    pub(crate) cmd: Bytes,
    pub(crate) res: Sender<Response>,
}

#[derive(Debug, Clone)]
pub struct Subscriber {
    pub(crate) cn: u8,
    pub(crate) sc: &'static [u8],
    pub(crate) sub: Sender<Bytes>,
}

#[derive(Debug, Clone)]
pub(crate) enum Control {
    Require(Request),
    Subscribe(Subscriber),
    Reports(Report),
}

#[derive(Clone, Debug, Error)]
pub(crate) enum ControllerExitState {
    #[error("Connector error: {0}")]
    ConnectorError(String),
    #[error("Control channel is closed.")]
    ControlChClosed,
    #[error("Driver error: {0}")]
    DriverError(String),
    #[error("Controller thread terminated")]
    ControllerTerminated,
    #[error("Other error: {0}")]
    Other(String),
}

pub(crate) struct Controller {
    sender: Sender<Control>,
    state: ControllerState,
}

pub(crate) enum ControllerState {
    Active(Option<JoinHandle<ControllerExitState>>),
    Terminated(ControllerExitState),
}

impl ControllerState {
    pub(crate) fn with(handle: JoinHandle<ControllerExitState>) -> Self {
        ControllerState::Active(Some(handle))
    }

    pub(crate) fn check(&mut self) {
        if let ControllerState::Active(option_join_handle) = self {
            let is_finished = if let Some(join_handle) = option_join_handle {
                join_handle.is_finished()
            } else {
                // in questo caso option_join_handle è None e l'invariante
                // dovrebbe essere che Active non può mai contenere None,
                // quindi dovrei mettere panic!() al momento forzo false!
                false
            };

            if is_finished {
                if let Some(join_handle) = option_join_handle.take() {
                    match join_handle.join() {
                        Ok(state) => {
                            *self = ControllerState::Terminated(state);
                        }
                        Err(e) => {
                            *self = ControllerState::Terminated(ControllerExitState::Other(
                                format!("{e:?}"),
                            ));
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Error)]
#[error("Error in the controller: {source}")]
pub struct ControllerError {
    control: Option<Control>,
    #[source]
    source: ControllerExitState,
}

impl Controller {
    pub(crate) fn add_control(&mut self, control: Control) -> Result<(), ControllerError> {
        self.state.check();
        if let ControllerState::Terminated(e) = &self.state {
            return Err(ControllerError {
                control: Some(control),
                source: e.clone(),
            });
        }
        match self.sender.send(control) {
            Ok(_) => Ok(()),
            Err(e) => Err(ControllerError {
                control: Some(e.0),
                source: ControllerExitState::ControlChClosed,
            }),
        }
    }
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
                return ControllerExitState::ConnectorError(format!("{e}"));
            }
        };

        let mut current_request: Option<(Request, Instant)> = None;
        let mut requests: VecDeque<Request> = VecDeque::new();
        let mut subscribers: HashMap<Key, Vec<Subscriber>> = HashMap::new();
        let mut reports: Vec<Report> = Vec::new();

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
                    Control::Reports(report) => {
                        reports.push(report);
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
                    let payload = FrameBuilder::new()
                        .da(radio_address)
                        .sa(controller_address)
                        .command(&r.cmd);
                    if let Err(e) = driver.send_frame(&D::Frame::with_payload(payload.as_ref())) {
                        match e.kind() {
                            ErrorKind::Timeout => {
                                // Se non è stato inviato questo frame per un timeout,
                                // tale richesta va rimessa in coda nella stessa posizione.
                                requests.push_front(r);
                                eprintln!("Timeout sending frame to the radio: rescheduled");
                                continue;
                            }
                            ErrorKind::Protocol => {
                                // E' stato trovato un errore nella codifica del frame: va scartato.
                                eprintln!("Protocol error for payload: {payload:X?}");
                                continue;
                            }
                            ErrorKind::Disconnected => {
                                // Driver è disconnesso dalla Radio: errore non recuperabile.
                                eprintln!("Oops! Driver is disconnected from the radio.");
                                return ControllerExitState::DriverError(format!(
                                    "Driver disconnected!: {e}"
                                ));
                            }
                            _ => eprintln!(
                                // TODO! gestire un log o altro.
                                "Oops! Driver ErrorKind needs a revision here: {}",
                                line!()
                            ),
                        }
                    }
                    current_request = Some((r, Instant::now()));
                }
            }

            // Ricevo dal driver
            match driver.receive_frame() {
                Ok(frame) => frame_handler(
                    frame,
                    radio_address,
                    controller_address,
                    &mut current_request,
                    &mut subscribers,
                    &mut reports,
                ),
                Err(e) if e.kind() != ErrorKind::Disconnected => continue,
                Err(e) => {
                    eprintln!("Receiving from radio reports an uncoverable error: {e}.");
                    return ControllerExitState::DriverError(format!("{e}"));
                }
            }

            // Gestione del timeout per current_request.
            if current_request
                .as_ref()
                .is_some_and(|(_r, t)| t.elapsed() > REQ_TIMEOUT_MS)
            {
                let (r, _) = current_request.take().unwrap();
                let _ = r.res.send(Response::Timeout);
            }
        }
    });

    Controller {
        sender: tx,
        state: ControllerState::with(handle),
    }
}

pub(crate) fn frame_handler<F: Frame>(
    frame: F,
    radio: Address,
    controller: Address,
    request: &mut Option<(Request, Instant)>,
    subscribers: &mut HashMap<Key, Vec<Subscriber>>,
    reports: &mut Vec<Report>,
) {
    let payload = frame.payload();

    let [da, sa, cmd @ ..] = payload else {
        // Il payload non è nel formato atteso:
        // [Da, Sa, Cmd]
        report("Non-compliant frame payload", payload, reports);
        return;
    };

    // Va gestito tutto ciò che la radio invia al controller, quindi deve essere:
    // * Da = E0 oppure l'indirizzo del controller,
    // * Sa = indirizzo della radio.
    // Se invece Da contiene l'indirizzo della radio e Sa E0 (o l'indirizzo del
    // controller), allora il messaggio è l'eco che la radio invia al controller
    // e, come tale, va scartato.
    if (*da != BROADCAST.get() && *da != controller.get()) || *sa != radio.get() {
        report("Echo Frame", payload, reports);
        return;
    }

    let [c_n, rest @ ..] = cmd else {
        // Il comando ricevuto è vuoto e ciò, ovviamente, non è permesso.
        report("Non-compliant command", payload, reports);
        return;
    };
    // E' stata ricevuta la risposta alla richiesta attuale?
    // Ack: FB = OK, FA = NG (senza Sc né data).
    // Altrimenti Cn e Sc devono coincidere con quelli della richiesta e
    // nella risposta resta solo la parte data.
    let answer = request.as_ref().and_then(|(req, ..)| match *c_n {
        0xFB => Some(Answer::Ok),
        0xFA => Some(Answer::Ng),
        cn if cn == req.cn => rest
            .strip_prefix(req.sc)
            .map(|data| Answer::Data(Bytes::copy_from_slice(data))),
        _ => None,
    });

    // Se sì, inviamola al richiedente.
    if let Some(answer) = answer {
        if let Some((req, _)) = request.take() {
            if let Err(e) = req.res.send(Response::Received(answer)) {
                eprintln!("Response channel already closed for this request: {req:?} [{e}]");
            }
        }
    }

    // Notifichiamo eventuali sottoscrittori all'attuale Frame.
    // I subscriber ricevono la sola `Data area` del comando.
    subscribers.retain(|key, subs| {
        if key.is_in(&frame) {
            if let Some(bytes) = key.extract(&frame) {
                subs.retain(|s| s.sub.send(bytes.clone()).is_ok());
            }
        }
        !subs.is_empty()
    });
}

fn report(msg: &str, payload: &[u8], reports: &mut Vec<Report>) {
    let report = format!("{msg}. Payload: {payload:X?}");

    reports.retain(|r| r.reporter.send(report.clone()).is_ok());
}
