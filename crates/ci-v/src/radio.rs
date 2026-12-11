use ci_v_link::{driver::Driver, frame::Frame};
use thiserror::Error;

use crate::{
    command::{Command, EVENT_FREQ, EVENT_MODE, NG, OK, Response},
    connector::Connector,
    controller::{Controller, controller},
    types::{Address, TransceiverId},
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

    // #[inline]
    // fn is_this_model(transceiver_id: TransceiverId) -> bool {
    //     transceiver_id.0 == Self::Transceiver_Id
    // }
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Error<D: Driver, R: Response> {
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

/// Radio
pub struct Radio<M> {
    model: M,
    address: Option<Address>,
    controller: Option<Controller>,
}

pub struct NoModel;

impl Radio<NoModel> {
    pub fn with_model<M: Model>(model: M) -> Radio<M> {
        Radio {
            model,
            address: None,
            controller: None,
        }
    }
}

impl<M: Model> Radio<M> {
    pub fn with_address(self, address: Address) -> Self {
        Self {
            address: Some(address),
            ..self
        }
    }

    pub fn connect<C: Connector<M> + Send + 'static>(self, connector: C) -> Self {
        Self {
            controller: Some(controller(connector)),
            ..self
        }
    }

    // exec invia alla Radio il comando
    // pub fn exec<C: Command<M>>(
    //     &mut self,
    //     mut cmd: C,
    // ) -> Result<C::Response, Error<D, C::Response>> {
    //     let command = cmd.encode();
    //     let mut payload: Vec<u8> = Vec::with_capacity(C::N + 5);
    //     payload.push(self.get_radio_address());
    //     payload.push(self.get_controller_address());
    //     payload.extend_from_slice(&command);
    //     let req_frame = D::Frame::with_payload(payload);

    //     self.driver
    //         .send_frame(&req_frame)
    //         .map_err(|e| Error::Driver(e))?;

    //     let res_frame = self.driver.receive_frame().map_err(|e| Error::Driver(e))?;
    //     let payload = res_frame.payload();
    //     match self.check_received_frame::<C>(payload) {
    //         CheckResult::IsNG(i) => {
    //             println!("Response is NG: {:X?}", payload[i]);
    //             Err(Error::NGResponse)
    //         }
    //         CheckResult::IsOK(_) => todo!(),
    //         CheckResult::IsRequest(s, e) => {
    //             println!(
    //                 "Response is a request: is Echo activated? {:X?}",
    //                 &payload[s..e]
    //             );
    //             Err(Error::IsEcho)
    //         }
    //         CheckResult::IsResponse(s, e) => {
    //             C::Response::response(&payload[s..e]).map_err(|e| Error::Command(e))
    //         }
    //         CheckResult::IsEvent(s, e) => {
    //             println!("Event: {:X?}", &payload[s..e]);
    //             Err(Error::EventReceived)
    //         }
    //         Unknown(s, e) => {
    //             println!("Unknown frame received: {:X?}", &payload[s..e]);
    //             Err(Error::Unknown)
    //         }
    //     }
    // }
}

// Private implementation
impl<M: Model> Radio<M> {
    fn get_radio_address(&self) -> u8 {
        match self.address {
            Some(ref addr) => addr.get(),
            None => M::Transceiver_Id,
        }
    }

    // #[doc(hidden)]
    // // check_received_frame permette di verificare che il frame ricevuto sia la
    // // risposta al comando inviato.
    // fn check_received_frame<C: Command<M>>(&self, payload: &[u8]) -> CheckResult {
    //     let (ctrl, radio) = (self.get_controller_address(), self.get_radio_address());
    //     let len = payload.len();

    //     // radio -> controller: il primo indirizzo è la destinazione
    //     if let Some(rest) = payload.strip_prefix(&[ctrl, radio]) {
    //         return match rest {
    //             [NG] => CheckResult::IsNG(2),
    //             [OK] => CheckResult::IsOK(2),
    //             // prima la risposta al comando inviato...
    //             [cn, tail @ ..] if *cn == C::Cn && tail.starts_with(C::Sc) => {
    //                 CheckResult::IsResponse(2, len)
    //             }
    //             // ...poi gli eventi spontanei (transceive)
    //             [EVENT_FREQ | EVENT_MODE, ..] => CheckResult::IsEvent(2, len),
    //             _ => Unknown(0, len),
    //         };
    //     }

    //     // controller -> radio (eco della nostra request)
    //     if payload.starts_with(&[radio, ctrl]) {
    //         return CheckResult::IsRequest(0, len);
    //     }

    //     Unknown(0, len)
    // }
}

// enum CheckResult {
//     IsNG(usize),
//     IsOK(usize),
//     IsRequest(usize, usize),
//     IsResponse(usize, usize),
//     IsEvent(usize, usize),
//     Unknown(usize, usize),
// }
