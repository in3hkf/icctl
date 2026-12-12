use core::fmt::Display;
use std::{fmt::UpperHex, ops::Deref};

use ci_v_link::frame;
use thiserror::Error;

use crate::command::Response;

/// Address è il byte identificativo di una radio Icom o del Controller.
/// Ogni radio ha un valore preimpostato che può essere cambiato mediante i menù
/// della radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address(pub(crate) u8);

impl From<u8> for Address {
    fn from(value: u8) -> Self {
        Address(value)
    }
}

#[derive(Debug, Error)]
pub struct InvalidAddress;

impl Display for InvalidAddress {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Invalid CI-V Address: 0xFE or 0xFD are not valid addresses"
        )
    }
}

impl Address {
    /// 0xFE (preambolo) e 0xFD (terminatore) non sono indirizzi validi.
    pub const fn new(addr: u8) -> Result<Self, InvalidAddress> {
        match addr {
            frame::EOM_CODE | frame::PREAMBLE_CODE => Err(InvalidAddress),
            _ => Ok(Self(addr)),
        }
    }

    /// Restituisce Address come u8.
    pub const fn get(&self) -> u8 {
        self.0
    }
}

/// TransceiverId è il valore identificativo dello specifico modello di radio Icom.
/// Tale valore, non modificabile dai menù della radio, è quello restituito dal
/// comando CI-V 19 00.
#[derive(Debug)]
pub struct TransceiverId(pub u8);

impl Display for TransceiverId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Transceiver ID: {:X}", self.0)
    }
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Error {
    #[error("Response with wrong length: {0}")]
    Length(usize),
}

impl Response for TransceiverId {
    type Error = Error;

    fn response(payload: &[u8]) -> Result<Self, Self::Error> {
        let length = payload.len();
        // println!("Response payload: {payload:X?}");
        // Response payload: [19, 0, A4]
        if length != 3 {
            return Err(Error::Length(length));
        }
        let tid = payload[length - 1];
        Ok(TransceiverId(tid))
    }
}

impl TransceiverId {
    pub const fn get(&self) -> u8 {
        self.0
    }
}

impl UpperHex for TransceiverId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:X}", self.0)
    }
}

/// Bytes è una sequenza di byte.
#[derive(Debug, Clone)]
pub struct Bytes(Vec<u8>);

impl FromIterator<u8> for Bytes {
    fn from_iter<I: IntoIterator<Item = u8>>(iter: I) -> Self {
        Bytes(iter.into_iter().collect())
    }
}

impl Deref for Bytes {
    type Target = [u8];

    /// Accesso in sola lettura ai byte codificati.
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
