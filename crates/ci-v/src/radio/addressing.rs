use crate::{Address, radio::Model};

const DEFAULT_CONTROLLER_ADDRESS: Address = Address(0xE0);
pub(crate) const BROADCAST: Address = Address(0x00);

/// `Addressing` permette di gestire indirizzamento di default e personalizzato
/// per la radio ed il controller. I valori di default sono:
///   - per la radio: il transceiver ID del suo modello,
///   - per il controller: il valore 0xE0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Addressing {
    pub(super) radio: Address,
    pub(super) controller: Address,
}

impl Addressing {
    // Costruisce l'indirizzamento di default per il dato modello.
    pub(crate) const fn for_model<M: Model>() -> Self {
        Self {
            radio: Address(M::Transceiver_Id),
            controller: DEFAULT_CONTROLLER_ADDRESS,
        }
    }

    /// Restituisce l'indirizzo della radio, quello di default oppure quello
    /// impostato nel metodo `Radio::radio_address()`.
    pub const fn radio(&self) -> Address {
        self.radio
    }

    /// Restituisce l'indirizzo del controller, quello di default oppure quello
    /// impostato nel metodo `Radio::controller_address()`.
    pub const fn controller(&self) -> Address {
        self.controller
    }
}
