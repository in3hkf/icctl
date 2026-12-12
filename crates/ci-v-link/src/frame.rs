pub const PREAMBLE_CODE: u8 = 0xFE;
pub const EOM_CODE: u8 = 0xFD;

/// Frame è la PDU del livello Data Link la cui rappresentazione nel protocollo
/// CI-V è la seguente:
///
/// ```text
/// +----------+---------+-----+
/// | PREAMBLE | PAYLOAD | EOM |
/// +----------+---------+-----+
/// 0          2        N+2  N+1
/// ```
///
/// | Campo    | Dimensione | Descrizione                      |
/// |----------|------------|----------------------------------|
/// | PREAMBLE | 2 Byte     | Preambolo: due byte FE           |
/// | PAYLOAD  | N Byte     | Payload: CI-V Da+Sa+Cn+Sc+Data   |
/// | EOM      | 1 Byte     | End Of Message: un byte FD       |
///
/// Il trait Frame è l'interfaccia tra il Driver e lo strato superiore.
pub trait Frame {
    /// permette di costruire un'istanza di Frame con il `payload` passato come
    /// parametro.
    fn with_payload<P: AsRef<[u8]>>(payload: P) -> Self;

    /// restituisce il `payload` di tale Frame come slice.
    fn payload(&self) -> &[u8];
}

pub mod decoder;
pub mod encoder;
mod state_decoder;
