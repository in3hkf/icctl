use std::fmt::{Display, UpperHex};

use ci_v::{
    Bytes,
    command::format::{Format, ReadError},
};
use thiserror::Error;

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

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum Error {
    #[error("Response with wrong length: {0}")]
    Length(usize),
    #[error("TransceiverId decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for TransceiverId {
    type Error = Error;

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        let tid = r.u8()?;
        Ok(TransceiverId(tid))
    }

    fn encode(&self) -> ci_v::Bytes {
        Bytes::from_iter(vec![self.0])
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
