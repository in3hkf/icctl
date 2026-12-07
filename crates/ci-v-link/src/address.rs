use core::fmt::Display;

use thiserror::Error;

use crate::frame;

/// Address è il byte identificativo di una radio Icom o del Controller.
/// Ogni radio ha un valore preimpostato che può essere cambiato mediante i menù
/// della radio.
pub struct Address(pub(crate) u8);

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
