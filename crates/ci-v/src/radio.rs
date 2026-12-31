use std::{
    marker::PhantomData,
    ops::ControlFlow,
    sync::mpsc::{Receiver, TryRecvError, channel},
    thread::{self, JoinHandle},
};

use ci_v_link::driver::Driver;
use thiserror::Error;

use crate::{
    Bytes,
    command::{
        Command, ResponseKind, encode,
        format::{Format, Reader},
    },
    connector::Connector,
    controller::{
        self, Answer, Control, Controller, ControllerError, Request, Subscriber, controller,
    },
    radio::addressing::Addressing,
    types::Address,
};

pub(crate) use addressing::BROADCAST;

/// Model permette di identificare in maniera univoca un modello specifico di
/// radio Icom. Una radio Icom ha un valore univoco, ed unico specifico del
/// modello stesso, chiamato transceiver ID. Tale valore è restituito dal
/// comando CI-V 19 00, e coincide con il valore di default del indirizzo della
/// radio stessa. In questo trait aggiungiamo anche un altro parametro che
/// permette di avere il nome del modello, come ad esempio IC-705.
pub trait Model {
    #[allow(non_upper_case_globals)]
    const Transceiver_Id: u8;
    #[allow(non_upper_case_globals)]
    const Name: &'static str;

    #[inline]
    fn model() -> &'static str {
        Self::Name
    }
}

/// RadioResponseHandler permette di gestire la risposta ottenuta dalla radio.
pub trait RadioResponseHandler<Data: Format>: Send + 'static {
    fn handling(&mut self, radio_response: RadioResponse<Data>);
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Error<D: Driver, R: Format> {
    #[error("Driver error: {0}")]
    Driver(D::Error),
    #[error("Command error: {0}")]
    Command(R::Error),
    #[error("Frame is a Transceive Event not a command response")]
    EventReceived,
    #[error("Command resposne in NG")]
    NGResponse,
    #[error("Command request received. Is echo on?")]
    IsEcho,
    #[error("Unknown frame received")]
    Unknown,
}

mod addressing;

/// Radio
pub struct Radio<M> {
    model: M,
    addressing: Addressing,
}

pub struct NoModel;

impl Radio<NoModel> {
    pub fn with_model<M: Model>(model: M) -> Radio<M> {
        Radio {
            model,
            addressing: Addressing::for_model::<M>(),
        }
    }
}

impl<M: Model> Radio<M> {
    pub fn radio_address(mut self, radio: impl Into<Address>) -> Self {
        self.addressing.radio = radio.into();
        self
    }

    pub fn controller_address(mut self, controller: impl Into<Address>) -> Self {
        self.addressing.controller = controller.into();
        self
    }

    pub fn connect<C: Connector<M> + Send + 'static>(&self, connector: C) -> ControlledRadio<M> {
        ControlledRadio {
            controller: controller(&self, connector),
            model: PhantomData,
        }
    }
}

// Private implementation
impl<M: Model> Radio<M> {
    pub(crate) fn get_radio_address(&self) -> Address {
        self.addressing.radio()
    }

    pub(crate) fn get_controller_address(&self) -> Address {
        self.addressing.controller()
    }
}

/// `ControlledRadio` è una radio Icom che ha una connessione controllata e il
/// cui dialogo avviene attraverso il driver fornito dal connector. Attraverso
/// `ControlledRadio` avvengono tutte le interazioni con la radio: si possono
/// inviare richieste di comandi, sottoscriversi ad eventi e risposte di comandi
/// di interesse.
pub struct ControlledRadio<M> {
    controller: Controller,
    // TODO! Potrebbe essere utile avere Model: Copy ?
    // Si potrebbe evitare questo Phantom... Ma non si avrebbe comunque un grande vantaggio!
    model: PhantomData<M>,
}

impl<M: Model> ControlledRadio<M> {
    pub fn request<C: Command<M>>(
        &mut self,
        mut command: C,
    ) -> Result<RadioRequest<C::ResponseDataArea>, ControllerError> {
        let (s, r) = channel::<controller::Response>();
        let req = Request {
            cn: C::Cn,
            sc: C::Sc,
            cmd: encode(&command),
            res: s,
        };

        self.controller.add_control(Control::Require(req))?;

        Ok(RadioRequest {
            receiver: r,
            response_kind: C::Response,
            dad: PhantomData,
        })
    }

    pub fn subscribe<C: Command<M>>(
        &mut self,
    ) -> Result<Events<C::ResponseDataArea>, ControllerError> {
        let (s, r) = channel::<Bytes>();
        let sub = Subscriber {
            cn: C::Cn,
            sc: C::Sc,
            sub: s,
        };

        self.controller.add_control(Control::Subscribe(sub))?;

        Ok(Events {
            rx: r,
            _data: PhantomData,
        })
    }
}

pub struct RadioRequest<D: Format> {
    receiver: Receiver<controller::Response>,
    response_kind: ResponseKind,
    dad: PhantomData<D>,
}

#[derive(Debug)]
pub enum RadioResponse<D> {
    Timeout(String),
    DataReceived(D),
    OKReceived,
    NGReceived,
    Error(String),
}

impl<D: Format> RadioResponse<D> {
    pub fn handling_with<H: RadioResponseHandler<D>>(self, mut handler: H) {
        handler.handling(self);
    }
}

impl<D: Format> RadioRequest<D> {
    pub fn receive_and<H: RadioResponseHandler<D>>(self, mut handler: H) {
        let RadioRequest {
            receiver,
            response_kind,
            dad: _,
        } = self;

        thread::spawn(move || {
            handler.handling(Self::receive(receiver, response_kind));
        });
    }

    pub fn wait_response(self) -> RadioResponse<D> {
        let RadioRequest {
            receiver,
            response_kind,
            dad: _,
        } = self;

        // Blocca il thread finché arriva un messaggio (o il Sender viene droppato)
        Self::receive(receiver, response_kind)
    }

    fn receive(
        receiver: Receiver<controller::Response>,
        _response_kind: ResponseKind,
    ) -> RadioResponse<D> {
        match receiver.recv() {
            Ok(res) => match res {
                controller::Response::Timeout => {
                    RadioResponse::Timeout(format!("Timeout on controller"))
                }
                controller::Response::Received(Answer::Data(bytes)) => {
                    // Qui si può usare response_kind per capire se Data era attesa o meno.
                    match D::decode(&mut Reader::new(&bytes)) {
                        Ok(response) => RadioResponse::DataReceived(response),
                        Err(e) => {
                            RadioResponse::Error(format!("Radio Response decoder reports: {e}"))
                        }
                    }
                }
                controller::Response::Received(Answer::Ok) => RadioResponse::OKReceived,
                controller::Response::Received(Answer::Ng) => RadioResponse::NGReceived,
            },
            Err(e) => {
                RadioResponse::Error(format!("Receiving response from controller reports: {e}"))
            }
        }
    }
}

/// Events rappresenta gli eventi generati dalle risposte al comando
/// sottoscritto, oppure agli eventi di `transceive`.
pub struct Events<D> {
    rx: Receiver<Bytes>,
    _data: PhantomData<fn() -> D>,
}

#[derive(Debug, Error)]
pub enum EventError<E: std::error::Error + 'static> {
    #[error("nessun evento disponibile")]
    Empty,
    #[error("sottoscrizione chiusa")]
    Closed,
    #[error("evento non decodificabile: {0}")]
    Decode(#[source] E),
}

/// Motivo per cui il thread di gestione è terminato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit<T> {
    /// Il controller ha chiuso il canale.
    Closed,
    /// L'handler ha chiesto di fermarsi.
    Stopped(T),
}

impl<D: Format> Events<D> {
    fn decode(bytes: Bytes) -> Result<D, D::Error> {
        D::decode(&mut Reader::new(&bytes)) // Reader::new: adatta al tuo
    }

    pub fn try_recv(&self) -> Result<D, EventError<D::Error>>
    where
        D::Error: 'static,
    {
        let bytes = self.rx.try_recv().map_err(|e| match e {
            TryRecvError::Empty => EventError::Empty,
            TryRecvError::Disconnected => EventError::Closed,
        })?;

        Self::decode(bytes).map_err(EventError::Decode)
    }

    pub fn spawn<T, F>(self, mut handler: F) -> JoinHandle<Exit<T>>
    where
        D: 'static,
        T: Send + 'static,
        F: FnMut(Result<D, D::Error>) -> ControlFlow<T> + Send + 'static,
    {
        thread::spawn(move || {
            for event in self {
                if let ControlFlow::Break(value) = handler(event) {
                    return Exit::Stopped(value);
                }
            }
            Exit::Closed
        })
    }
}

impl<D: Format> Iterator for Events<D> {
    type Item = Result<D, D::Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.rx.recv().ok().map(Self::decode)
    }
}
