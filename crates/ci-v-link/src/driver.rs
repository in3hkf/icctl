use crate::{Address, frame::Frame};

/// DriverError impone al tipo che implementa l'errore del driver di permettere
/// la classificazione della tipologia di errore occorso. L'intendo è quello di
/// discriminare gli errori che non compromettono le normali funzionalità del
/// driver da quelli che non permettono un ripristino di tali funzionalità.
pub trait DriverError: core::error::Error {
    /// `true` se si può riprovare (timeout, frame corrotto),
    /// `false` se il driver non può più proseguire.
    fn is_recoverable(&self) -> bool;
}

pub enum Error {
    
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

    fn connect(&self) -> Result<Self::Driver, Error>;
    fn radio(&self) -> Address;
}
