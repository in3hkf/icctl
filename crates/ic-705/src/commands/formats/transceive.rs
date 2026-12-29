use ci_v::{Bytes, Format, command::format::ReadError};
use thiserror::Error;

#[derive(Debug, Clone, Copy, Default)]
pub enum Transceive {
    #[default]
    Off = 0,
    On = 1,
}

impl Transceive {
    pub fn activated() -> Self {
        Transceive::On
    }

    pub fn deactivated() -> Self {
        Transceive::Off
    }

    pub fn on(self) -> Self {
        Transceive::On
    }

    pub fn off(self) -> Self {
        Transceive::Off
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum TransceiveDecoderError {
    #[error("Transceive decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error(
        "Valid values are 00 to turn OFF or 01 to turn ON the Transceive function. So {0} is not valid."
    )]
    Value(u8),
}

impl Format for Transceive {
    type Error = TransceiveDecoderError;

    fn decode(r: &mut ci_v::Reader<'_>) -> Result<Self, Self::Error> {
        match r.u8()? {
            0 => Ok(Transceive::Off),
            1 => Ok(Transceive::On),
            n @ _ => Err(TransceiveDecoderError::Value(n)),
        }
    }

    fn encode(&self) -> ci_v::Bytes {
        Bytes::from_iter(vec![*self as u8])
    }
}
