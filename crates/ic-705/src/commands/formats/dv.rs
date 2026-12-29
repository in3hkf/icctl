use ci_v::{Bytes, Format, command::format::ReadError};
use thiserror::Error;

/// DV Digital code squelch setting (p. 23).
/// CSQL is a value in the range: 0 - 99.
#[derive(Debug)]
pub struct Csql(u8);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
#[error("CSQL value must be in the range 0 .. 99, so the value: {0} is not valid")]
pub struct CsqlError(u8);

impl Csql {
    pub fn new(csql: u8) -> Result<Csql, CsqlError> {
        if csql > 99 {
            return Err(CsqlError(csql));
        }

        Ok(Csql(csql))
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CsqlDecoderError {
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error(transparent)]
    Csql(#[from] CsqlError),
}

impl Format for Csql {
    type Error = CsqlDecoderError;

    fn decode(r: &mut ci_v::Reader<'_>) -> Result<Self, Self::Error> {
        let csql = r.u8()?;
        Ok(Csql::new(csql)?)
    }

    fn encode(&self) -> ci_v::Bytes {
        Bytes::from_iter(vec![self.0])
    }
}

/// DV TX call signs settings (24 characters) (p. 23).
///
/// Encoded as 24 byte in three chunks of 8 bytes each:
/// `[UR][R1][R2]`:
///
/// | `Chunk` | Description                                  | Length   |
/// |         |                                              | in bytes |
/// |---------|----------------------------------------------|----------|
/// | `UR`    | UR (Destination) call sign setting           |  8       |
/// | `R1`    | R1 (Access/Area repeater) call sign setting  |  8       |
/// | `R2`    | R2 (Link/Gateway repeater) call sign setting |  8       |
///
/// Character's code of th call sign could be one of:
///
/// | Character | ASCII code |
/// |-----------|------------|
/// |  0 - 9    |  30 - 39   |
/// |  A - Z    |  41 - 5A   |
/// | (Space)   |     20     |
/// |    /      |     2F     |
///
#[derive(Debug)]
pub struct DvTxCallSigns {
    ur: String,
    r1: String,
    r2: String,
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DvTxCallSignsError {
    #[error("DV TX Call Signs element {0} has an invalid length: {1}. Max is 8 bytes.")]
    ElementLength(String, usize),
    #[error(
        "Character {2} (position: {1}) is not valid for {0} DV TX Call signs. Valid characters are: 0 to 9, A to Z, space and /"
    )]
    InvalidCharacter(String, usize, char),
}

impl DvTxCallSigns {
    /// Crea una versione con tutti i campi R1 ed R2 composti da una stringa con
    /// 8 spazi, mentre UR è inizializzato con `CQCQCQ  `.
    /// Tale comportamento è quello, che all'apparenza, viene seguito dalla
    /// radio nel caso, almeno nella gestione della memoria, nessuna
    /// configurazione specifica sia stata effettuata.
    pub fn new() -> Self {
        Self {
            ur: "CQCQCQ  ".into(),
            r1: " ".repeat(8),
            r2: " ".repeat(8),
        }
    }

    pub fn ur(self, ur: &str) -> Result<Self, DvTxCallSignsError> {
        let ur_len = ur.len();
        if ur_len > 8 {
            return Err(DvTxCallSignsError::ElementLength("UR".into(), ur_len));
        }

        DvTxCallSigns::is_valid_string(ur, "UR")?;

        Ok(Self {
            ur: ur.into(),
            ..self
        })
    }

    pub fn r1(self, r1: &str) -> Result<Self, DvTxCallSignsError> {
        let r1_len = r1.len();
        if r1_len > 8 {
            return Err(DvTxCallSignsError::ElementLength("R1".into(), r1_len));
        }

        DvTxCallSigns::is_valid_string(r1, "R1")?;

        Ok(Self {
            r1: r1.into(),
            ..self
        })
    }

    pub fn r2(self, r2: &str) -> Result<Self, DvTxCallSignsError> {
        let r2_len = r2.len();
        if r2_len > 8 {
            return Err(DvTxCallSignsError::ElementLength("R2".into(), r2_len));
        }

        DvTxCallSigns::is_valid_string(r2, "R2")?;

        Ok(Self {
            r2: r2.into(),
            ..self
        })
    }

    fn is_valid_string(s: &str, element: &str) -> Result<(), DvTxCallSignsError> {
        match s
            .char_indices()
            .find(|&(_, c)| !matches!(c, ' ' | '/' | '0'..='9' | 'A'..='Z'))
        {
            None => Ok(()),
            Some((pos, c)) => Err(DvTxCallSignsError::InvalidCharacter(element.into(), pos, c)),
        }
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DvTxCallSignsDecoderError {
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error(transparent)]
    DvTxCallSigns(#[from] DvTxCallSignsError),
}

impl Format for DvTxCallSigns {
    type Error = DvTxCallSignsDecoderError;

    fn decode(r: &mut ci_v::Reader<'_>) -> Result<Self, Self::Error> {
        let ur = r.text(8)?;
        let r1 = r.text(8)?;
        let r2 = r.text(8)?;

        Ok(DvTxCallSigns::new().ur(ur)?.r1(r1)?.r2(r2)?)
    }

    fn encode(&self) -> Bytes {
        let mut dv_tx_call_signs: Vec<u8> = Vec::with_capacity(24);
        dv_tx_call_signs.extend_from_slice(self.ur.as_bytes());
        dv_tx_call_signs.extend_from_slice(self.r1.as_bytes());
        dv_tx_call_signs.extend_from_slice(self.r2.as_bytes());

        Bytes::from_iter(dv_tx_call_signs)
    }
}
