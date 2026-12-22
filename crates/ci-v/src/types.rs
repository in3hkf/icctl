use core::fmt::Display;
use std::{fmt::UpperHex, ops::Deref};

use ci_v_link::frame;
use thiserror::Error;

use crate::command::DataAreaDecoder;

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

impl DataAreaDecoder for TransceiverId {
    type Error = Error;

    fn decode(payload: &[u8]) -> Result<Self, Self::Error> {
        let length = payload.len();
        // println!("Response payload: {payload:X?}");
        // Response payload: [A4]
        if length != 1 {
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

impl Bytes {
    /// Copia i byte della slice in un nuovo `Bytes`.
    pub fn copy_from_slice(data: &[u8]) -> Self {
        Bytes(data.to_vec())
    }
}

impl From<&[u8]> for Bytes {
    fn from(data: &[u8]) -> Self {
        Bytes::copy_from_slice(data)
    }
}

/// Unset indica la mancanza di indicazione del relativo indirizzo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Unset {}

/// Builder del payload CI-V `Da + Sa + Command`.
///
/// Usa il typestate: `Unset` = campo non ancora impostato, `Address` = impostato.
/// `command` è disponibile solo dopo aver impostato sia `da` sia `sa`.
#[derive(Debug, Clone, Copy)]
pub struct FrameBuilder<Da, Sa> {
    da: Da,
    sa: Sa,
}

impl FrameBuilder<Unset, Unset> {
    pub const fn new() -> Self {
        Self {
            da: Unset {},
            sa: Unset {},
        }
    }
}

impl Default for FrameBuilder<Unset, Unset> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Sa> FrameBuilder<Unset, Sa> {
    /// Imposta l'indirizzo di destinazione (Da).
    pub fn da(self, da: Address) -> FrameBuilder<Address, Sa> {
        FrameBuilder { da, sa: self.sa }
    }
}

impl<Da> FrameBuilder<Da, Unset> {
    /// Imposta l'indirizzo sorgente (Sa).
    pub fn sa(self, sa: Address) -> FrameBuilder<Da, Address> {
        FrameBuilder { da: self.da, sa }
    }
}

impl FrameBuilder<Address, Address> {
    /// Imposta il command (`Cn + Sc + Data`) e restituisce il payload
    /// `Da + Sa + Command`.
    pub fn command(self, command: &Bytes) -> Bytes {
        [self.da.get(), self.sa.get()]
            .into_iter()
            .chain(command.iter().copied())
            .collect()
    }
}
