use std::convert::Infallible;

use crate::{
    command::format::Format,
    radio::{Model, RadioResponseHandler},
    types::Bytes,
};

pub mod format;

pub const NG: u8 = 0xFA;
pub const OK: u8 = 0xFB;
pub const EVENT_FREQ: u8 = 0x00;
pub const EVENT_MODE: u8 = 0x01;

/// DataAreaDecoder permette di decodificare la Data area ottenuta in risposta
/// dai comandi del protocollo CI-V che prevedono dati come risposta.
/// Esistono comandi che rispondono con un messaggio che è una versione, anche,
/// estesa del comando inviato come, ad esempio, i comandi di Read di uno degli
/// stati o configurazioni della radio. Oppure, la risposta può essere un Ack,
/// che può assumero solo due forme OK o NG (No Good). L'Ack però non prevede
/// la presenza di Data area.
pub trait DataAreaDecoder: Sized + std::fmt::Debug {
    /// Error che può accadere nella decodifica della Data are presente nella risposta.
    type Error: std::error::Error;

    /// decode esegue la decodifica da una sequenza di byte e, se non si verificano
    /// errori, restituisce un'istanza di Data area prevista dal rispettivo comando.
    fn decode(payload: &[u8]) -> Result<Self, Self::Error>;
}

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
    /// un buffer.
    const N: usize;

    /// Response indica quale tipologia di risposta positiva arriva da tale comando.
    #[allow(non_upper_case_globals)]
    const Response: ResponseKind;

    /// ResponseDataArea definisce il tipo di `Data area` presente nella risposta
    /// che viene ottenuta dalla richiesta di questo comando.
    type ResponseDataArea: DataAreaDecoder;

    /// encode esegue la codifica del comando come sequenza di byte utile al invio,
    /// come richiesta alla radio, al driver.
    /// Tale sequenza di bytes codifica un comando CI-V che contiene Cn ed,
    /// eventualmente, Sc e Data area nei comandi che fanno uso di tali valori.
    fn encode(&mut self) -> Bytes;
}

/// Si crea una versione codificata di un comando con [`Encoder::with_cn`], che
/// richiede il comando `Cn`, e poi si concatenano nell'ordine corretto i campi
/// opzionali `Sc` e i `format` che compongono `Data area`.
///
/// ```ignore
/// let bytes = Encoder::with_cn(0x1A)
///     .sc(&[0x05])
///     .format(&group.to_bcd())
///     .format(&channel.to_bcd())
///     .encode();
/// ```
#[derive(Debug, Clone)]
pub struct Encoder;

impl Encoder {
    /// Avvia la codifica con il codice comando `Cn`.
    ///
    /// È l'unico modo per iniziare la codifica di un comando: non può esistere
    /// la rappresentazione `Bytes` di un qualsiasi comando che sia privo `Cn`.
    pub fn with_cn(cn: u8) -> WithCn {
        let mut v = Vec::with_capacity(16);
        v.push(cn);
        WithCn(v)
    }
}

/// Rappresenta l'encoder di un comando che è composto solo dal campo `Cn`.
#[derive(Debug)]
pub struct WithCn(Vec<u8>);

/// Rappresenta l'encoder di un comando che è composto da `Cn` e `Sc`.
#[derive(Debug)]
pub struct WithSc(Vec<u8>);

/// Rappresenta l'encoder di un comando composto da `Cn`, l'eventuale `Sc` e almeno
/// un `format` di `Data`.
#[derive(Debug)]
pub struct WithData(Vec<u8>);

impl WithCn {
    /// Aggiunge il subcommand `Sc` (opzionale).
    ///
    /// Può essere chiamato al più una volta, subito dopo `Cn`.
    pub fn sc(mut self, sc: &[u8]) -> WithSc {
        self.0.extend_from_slice(sc);
        WithSc(self.0)
    }

    /// Aggiunge il primo `format` del campo `Data`, senza `Sc`.
    pub fn format(mut self, f: &[u8]) -> WithData {
        self.0.extend_from_slice(f);
        WithData(self.0)
    }

    /// Aggiunge il primo `format` o i primi `formats` del campo `Data` da un
    /// implementatore di Format.
    pub fn formats<T: Format>(mut self, f: &T) -> WithData {
        self.0.extend_from_slice(&f.encode());
        WithData(self.0)
    }

    /// Termina la codifica di un comando composto dal solo `Cn`.
    pub fn encode(self) -> Bytes {
        Bytes::from_iter(self.0)
    }
}

impl WithSc {
    /// Aggiunge il primo `format` del campo `Data`.
    pub fn format(mut self, f: &[u8]) -> WithData {
        self.0.extend_from_slice(f);
        WithData(self.0)
    }

    /// Aggiunge il `format` o i `formats` del campo `Data` da un implementatore
    /// di Format.
    pub fn formats<T: Format>(mut self, f: &T) -> WithData {
        self.0.extend_from_slice(&f.encode());
        WithData(self.0)
    }

    /// Termina la codifica di un comando composto da `Cn + Sc`.
    pub fn encode(self) -> Bytes {
        Bytes::from_iter(self.0)
    }
}

impl WithData {
    /// Aggiunge un ulteriore `format` al campo `Data`.
    ///
    /// Può essere chiamato quante volte serve: i byte vengono concatenati
    /// nell'ordine delle chiamate.
    pub fn format(mut self, f: &[u8]) -> Self {
        self.0.extend_from_slice(f);
        self
    }

    /// Aggiunge il `format` o i `formats` del campo `Data` da un implementatore
    /// di Format.
    pub fn formats<T: Format>(mut self, f: &T) -> WithData {
        self.0.extend_from_slice(&f.encode());
        WithData(self.0)
    }

    /// Termina la codifica di un comando completo `Cn + Sc? + Data`.
    pub fn encode(self) -> Bytes {
        Bytes::from_iter(self.0)
    }
}

#[derive(Debug)]
pub struct NoDataArea {}

impl DataAreaDecoder for NoDataArea {
    type Error = Infallible;

    fn decode(_payload: &[u8]) -> Result<Self, Self::Error> {
        Ok(NoDataArea {})
    }
}
