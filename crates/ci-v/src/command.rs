use std::convert::Infallible;

use crate::{
    command::{
        encoder::{Empty, Encoder},
        format::{Format, Reader},
    },
    radio::Model,
    types::Bytes,
};

pub mod encoder;
pub mod format;

pub const NG: u8 = 0xFA;
pub const OK: u8 = 0xFB;
pub const EVENT_FREQ: u8 = 0x00;
pub const EVENT_MODE: u8 = 0x01;

/// ResponseKind indica quale tipologia di risposta positiva è ammessa dal comando.
/// Le possibili varianti sono:
///   * Ok, nel caso un comando non risponda con una Data area ma solo con un Ack.
///   * Data, nel caso un comando risponda con una Data area. In questo caso NG è
///     sempre possibile.
pub enum ResponseKind {
    Ok,
    Data,
}

/// Command è uno dei possibili comandi del protocollo CI-V delle radio Icom.
/// Model permette di definire per quale modello di radio tale comando è
/// implementato.
pub trait Command<M: Model>: Sized + std::fmt::Debug {
    /// Command number identifica un comando o un gruppo di comandi, ognuno dei
    /// quali vieni distinto usando un Sub command number `Sc`.
    #[allow(non_upper_case_globals)]
    const Cn: u8;

    /// Sub command number.
    #[allow(non_upper_case_globals)]
    const Sc: &'static [u8];

    /// N è la dimensione massima necessaria per serializzare tale comando in
    /// un buffer. Serve?
    const N: usize;

    /// Response indica quale tipologia di risposta positiva arriva da tale comando.
    #[allow(non_upper_case_globals)]
    const Response: ResponseKind;

    /// ResponseDataArea definisce il tipo di `Data area` presente nella risposta che
    /// viene ottenuta dalla richiesta di questo comando.
    type ResponseDataArea: Format;

    /// response_data permette di decodificare la `Data area`, eventualmente, presente
    /// nella risposta.
    fn response_data(
        &self,
        payload: &[u8],
    ) -> Result<Self::ResponseDataArea, <Self::ResponseDataArea as Format>::Error> {
        let mut r = Reader::new(payload);
        r.read()
    }

    /// request_data ritorna la versione codificata della `Data area` per la richista
    /// di tale comando. Se il comando non prevede l'invio di alcuna `Data area`, la
    /// funzione ritorna `None`.
    fn request_data(&self) -> Option<Bytes> {
        None
    }

    /// encode esegue la codifica del comando come sequenza di byte utile al invio,
    /// come richiesta alla radio, al driver.
    /// Tale sequenza di bytes codifica un comando CI-V che contiene Cn ed,
    /// eventualmente, Sc e Data area nei comandi che fanno uso di tali valori.
    fn encode(&mut self) -> Bytes {
        Encoder::<Empty>::new()
            .cn(Self::Cn)
            .sc(Self::Sc)
            .data(self.request_data())
            .encode()
    }
}

#[derive(Debug)]
pub struct NoDataArea {}

impl Format for NoDataArea {
    type Error = Infallible;

    fn decode(_r: &mut format::Reader<'_>) -> Result<Self, Self::Error> {
        Ok(NoDataArea {})
    }

    fn encode(&self) -> Bytes {
        Bytes::from_iter(vec![])
    }
}
