use crate::{Address, frame::Frame};

/// ErrorKind descrive la tipologia dell'errore occorso nel Driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// Il Driver è ancora funzionante, ma nessuna risposta ricevuta entro il
    /// timeout.
    Timeout,
    /// Il Driver è ancora funzionante, ma i dati ricevuti erano inutilizzabili
    /// ed è stato necessario risincronizzarsi.
    Protocol,
    /// Il Driver non è più utilizzabile: va scartato e ricreato con
    /// `Connector::connect`.
    Disconnected,
}

/// DriverError impone al tipo che implementa l'errore del driver di permettere
/// la classificazione della tipologia di errore occorso. L'intendo è quello di
/// discriminare gli errori che non compromettono le normali funzionalità del
/// driver da quelli che non permettono un ripristino di tali funzionalità.
pub trait DriverError: core::error::Error {
    /// Ritorna il valore di `ErrorKind` che permette di classificare la tipologia
    /// di errore occorsa nel driver.
    fn kind(&self) -> ErrorKind;
}

/// Driver rappresenta lo strato fisico della connessione tra controller e
/// radio e permette di inviare e ricevere trame `Frame`.
pub trait Driver: core::fmt::Debug {
    const BUFSIZE: usize = 1024;
    type Error: DriverError;
    type Frame: Frame;

    /// receive_frame riceve un singolo Frame dal link che il driver ha stabilito
    /// con la radio.
    fn receive_frame(&mut self) -> Result<Self::Frame, Self::Error>;

    /// send_frame invia sul link il Frame fornito come argomento.
    fn send_frame(&mut self, frame: &Self::Frame) -> Result<usize, Self::Error>;
}

pub trait Connector {
    type Driver: Driver;
    type Error: core::error::Error;

    fn connect(&self) -> Result<Self::Driver, Self::Error>;
    fn radio(&self) -> Address;
}
