use ci_v_link::{EOM_CODE, PREAMBLE_CODE};
use thiserror::Error;

pub mod usb;

#[derive(Error, PartialEq, Eq, Debug)]
pub enum FrameDecodeError {
    #[error("Missing Preamble bytes")]
    MissingPreamble,
    #[error("Missing EOM byte")]
    MissingEom,
}

pub fn decode_frame(buf: &[u8]) -> Result<&[u8], FrameDecodeError> {
    // Si costruisce il load eliminando il byte che segnala EOM che deve
    // trovarsi necessariamente in fondo al buffer.
    let load = buf
        .strip_suffix(&[EOM_CODE])
        .ok_or(FrameDecodeError::MissingEom)?;

    // il buffer inizia direttamente con N >= 2 byte 0xFE.
    let lead = load.iter().take_while(|&&b| b == PREAMBLE_CODE).count();
    if lead >= 2 {
        return Ok(&load[lead..]);
    }

    // rumore prima del preambolo.
    let start = load
        .windows(2)
        .position(|w| w == [PREAMBLE_CODE, PREAMBLE_CODE])
        .ok_or(FrameDecodeError::MissingPreamble)?;
    let tail = &load[start..];
    let run = tail.iter().take_while(|&&b| b == PREAMBLE_CODE).count();
    Ok(&tail[run..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard() {
        assert_eq!(
            decode_frame(&[0xFE, 0xFE, 0xE0, 0xA4, 0x03, 0xFD]),
            Ok(&[0xE0, 0xA4, 0x03][..])
        );
    }

    #[test]
    fn power_on_long_preamble() {
        let mut f = vec![0xFE; 150];
        f.extend_from_slice(&[0xE0, 0xA4, 0x18, 0x01, 0xFD]);
        assert_eq!(decode_frame(&f), Ok(&[0xE0, 0xA4, 0x18, 0x01][..]));
    }

    #[test]
    fn noise_before_preamble() {
        assert_eq!(
            decode_frame(&[0x12, 0x34, 0xFE, 0xFE, 0xFE, 0xE0, 0xFD]),
            Ok(&[0xE0][..])
        );
    }

    #[test]
    fn errors() {
        assert_eq!(
            decode_frame(&[0xFE, 0xFE, 0xE0]),
            Err(FrameDecodeError::MissingEom)
        );
        assert_eq!(
            decode_frame(&[0xFE, 0xE0, 0xFD]),
            Err(FrameDecodeError::MissingPreamble)
        );
    }
}
