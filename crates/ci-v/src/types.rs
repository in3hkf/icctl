use core::fmt::Display;
use std::{fmt::UpperHex, ops::Deref};

use thiserror::Error;

use crate::command::Response;

/// TransceiverId è il valore identificativo dello specifico modello di radio Icom.
/// Tale valore, non modificabile dai menù della radio, è quello restituito dal
/// comando CI-V 19 00.
#[derive(Debug)]
pub struct TransceiverId(pub u8);

impl core::fmt::Display for TransceiverId {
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
