use std::{
    marker::PhantomData,
    sync::mpsc::{Receiver, channel},
    thread,
};

use ci_v_link::driver::Driver;
use thiserror::Error;

use crate::{
    command::{Command, DataAreaDecoder},
    connector::Connector,
    controller::{self, Answer, Control, Controller, ControllerError, Request, controller},
    radio::addressing::Addressing,
    types::Address,
};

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

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Error<D: Driver, R: DataAreaDecoder> {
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
/// TODO! Controller ha un JoinHandle legato al thread del controller. Va aggiunta
/// la verifica dello stato del handle per capire la salute del thread di controllo.
/// Attualmente c'è la funzione exit_state, ma non mi piace molto: la funzione join
/// consuma JoinHandel...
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
            cmd: command.encode(),
            res: s,
        };

        self.controller.add_control(Control::Require(req))?;

        Ok(RadioRequest {
            receiver: r,
            dad: PhantomData,
        })
    }
}

// Forse RadioRequest potrebbe avere anche un generico Mode che permette
// di differenziare come va gestito il receiver e di conseguenza quale
// API si preferisce usare di caso in caso.
pub struct RadioRequest<D: DataAreaDecoder> {
    receiver: Receiver<controller::Response>,
    dad: PhantomData<D>,
}

impl<D: DataAreaDecoder> RadioRequest<D> {
    pub fn on_response<F: FnOnce(D) + Send + 'static>(self, exec: F) {
        let RadioRequest { receiver, dad: _ } = self;

        thread::spawn(move || {
            loop {
                // Blocca il thread finché arriva un messaggio (o il Sender viene droppato)
                // TODO! Vanno sistemati la gestione degli errori e i tracciamenti con
                // qualcosa di meglio... Intanto così per validare l'idea e il giro completo.
                match receiver.recv() {
                    Ok(res) => match res {
                        controller::Response::Timeout => {
                            eprintln!("Timeout received from controller...");
                            continue;
                        }
                        controller::Response::Received(Answer::Data(bytes)) => {
                            match D::decode(&bytes) {
                                Ok(response) => {
                                    exec(response);
                                    return;
                                }
                                Err(e) => eprintln!("Oops! Error {e}"),
                            }
                        }
                        // TODO! Sistemare sto casino! Va modificato il trait Response?!
                        controller::Response::Received(Answer::Ok) => println!("Ok received"),
                        controller::Response::Received(Answer::Ng) => println!("NG received"),
                    },
                    Err(e) => {
                        eprintln!("Receiving response from controller reports: {e}");
                        return;
                    }
                }
            }
        });
    }
}
