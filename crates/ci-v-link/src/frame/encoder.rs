use thiserror::Error;

use crate::{EOM_CODE, PREAMBLE_CODE, frame::Frame};

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EncodeError {
    #[error("Target Space insufficient (expected {expected:?}, found {found:?})")]
    TargetSpace { expected: usize, found: usize },
}

/// `encode` esegue l'encoding di `frame`in `target`. Se la codifica avviene
/// con successo la funzione restituisce il numero di byte usati durante
/// l'encoding.
pub fn encode<F: Frame>(frame: &F, target: &mut [u8]) -> Result<usize, EncodeError> {
    // Il messaggio CI-V è formato da:
    // [FE][FE][Da][Sa][Cn][Sc][Data Area][FD]
    // Frame rappresenta la parte da Da a Data Area, quindi la dimensione
    // totale del messaggio è data dalla dimensione di Frame più i tre byte
    // del preambolo, FE FE, e il byte terminatore FD.
    let total_len = frame.payload().len() + 3;

    // Errore ritornato da `encode` in caso mancanza di spazio in `target`.
    // Deve essere Copy perchè ci sono tre invocazioni a `ok_or`.
    let target_space_error = EncodeError::TargetSpace {
        expected: total_len,
        found: target.len(),
    };

    // Verifico che target abbia lunghezza almeno di `total_len` byte.
    let msg = target.get_mut(..total_len).ok_or(target_space_error)?;
    // preamble è composto dai due byte di preamble (FE)
    let (preamble, rest) = msg.split_first_chunk_mut::<2>().ok_or(target_space_error)?;
    // payload è composto da [Da][Sa][Cn][Sc][Data Area]
    let (payload, terminator) = rest.split_last_chunk_mut::<1>().ok_or(target_space_error)?;

    *preamble = [PREAMBLE_CODE, PREAMBLE_CODE];
    payload.copy_from_slice(&frame.payload());
    *terminator = [EOM_CODE];

    Ok(total_len)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct TestFrame {
        payload: [u8; 64],
        payload_len: usize,
    }

    impl Frame for TestFrame {
        fn with_payload<P: AsRef<[u8]>>(payload: P) -> Self {
            let p = payload.as_ref();
            let mut buf = [0u8; 64];
            buf[..p.len()].copy_from_slice(p); // panic se p.len() > 64
            Self {
                payload: buf,
                payload_len: p.len(),
            }
        }

        fn payload(&self) -> &[u8] {
            &self.payload[..self.payload_len]
        }
    }

    impl Default for TestFrame {
        fn default() -> Self {
            Self {
                payload: [0; 64],
                payload_len: Default::default(),
            }
        }
    }

    #[test]
    fn encodes_read_frequency_request() {
        let mut b = [0u8; 64];
        b[0..3].copy_from_slice(&[0xA4, 0xE0, 0x03]);

        let f = TestFrame {
            payload: b,
            payload_len: 3,
        };

        let mut buf = [0u8; 16];
        let n = encode(&f, &mut buf).unwrap();
        assert_eq!(n, 6);
        assert_eq!(&buf[..n], &[0xFE, 0xFE, 0xA4, 0xE0, 0x03, 0xFD]);
    }

    #[test]
    fn rejects_small_buffer() {
        let mut b = [0u8; 64];
        b[0..6].copy_from_slice(&[0xA4, 0xE0, 0x03, 0x00, 0x00, 0x00]);

        let f = TestFrame {
            payload: b,
            payload_len: 6,
        };

        let mut buf = [0u8; 4];
        assert_eq!(
            encode(&f, &mut buf),
            Err(EncodeError::TargetSpace {
                expected: 9,
                found: 4
            })
        );
    }
}
