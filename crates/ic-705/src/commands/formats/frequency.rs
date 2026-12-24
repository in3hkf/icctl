use ci_v::{
    Bytes,
    command::{
        DataAreaDecoder,
        format::{Format, ReadError, Reader},
    },
};
use thiserror::Error;
use tools::bcd::{self, Bcd, BcdSliceExt};

/// Operating frequency
/// p. 18
#[derive(Debug)]
pub struct OperatingFrequency(u64);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[error(
    "Valid Operating Frequency for IC-705 is in the range: 0-499.999.999 Hz. The value {0} is not valid."
)]
pub struct OperatingFrequencyError(u64);

impl OperatingFrequency {
    pub fn new() -> FrequencyBuilder {
        FrequencyBuilder::default()
    }

    pub fn with_value(f: u64) -> Result<OperatingFrequency, OperatingFrequencyError> {
        match f {
            hz @ 0..=499_999_999 => Ok(OperatingFrequency(hz)),
            hz @ _ => Err(OperatingFrequencyError(hz)),
        }
    }
}

#[derive(Debug, Default)]
pub struct FrequencyBuilder {
    hz: Option<u16>,
    khz: Option<u16>,
    mhz: Option<u16>,
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildError {
    #[error("Hz must be in 0-999, got {0}")]
    Hz(u16),
    #[error("kHz must be in 0-999, got {0}")]
    Khz(u16),
    #[error("MHz must be in 0-499, got {0}")]
    Mhz(u16),
}

impl FrequencyBuilder {
    pub fn hz(self, hz: u16) -> Self {
        Self {
            hz: Some(hz),
            ..self
        }
    }

    pub fn khz(self, khz: u16) -> Self {
        Self {
            khz: Some(khz),
            ..self
        }
    }

    pub fn mhz(self, mhz: u16) -> Self {
        Self {
            mhz: Some(mhz),
            ..self
        }
    }

    pub fn build(self) -> Result<OperatingFrequency, BuildError> {
        let hz = self.hz.unwrap_or(0);
        let khz = self.khz.unwrap_or(0);
        let mhz = self.mhz.unwrap_or(0);

        if hz > 999 {
            return Err(BuildError::Hz(hz));
        }

        if khz > 999 {
            return Err(BuildError::Khz(khz));
        }

        if mhz > 499 {
            return Err(BuildError::Mhz(mhz));
        }

        Ok(OperatingFrequency(
            u64::from(mhz) * 1_000_000 + u64::from(khz) * 1_000 + u64::from(hz),
        ))
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum FrequencyDecodeError {
    #[error("invalid BCD byte: {0:#04x}")]
    Bcd(u8),
    #[error(transparent)]
    Range(#[from] OperatingFrequencyError),
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for OperatingFrequency {
    type Error = FrequencyDecodeError;

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        let v = r.bcd_slice(5)?;
        Ok(OperatingFrequency(bcd::compose(v.into_iter().rev())))
    }

    fn encode(&self) -> ci_v::Bytes {
        let v: Vec<Bcd> = bcd::decompose(self.0, 5).collect();
        Bytes::from_iter(v.bytes())
    }
}

impl DataAreaDecoder for OperatingFrequency {
    type Error = FrequencyDecodeError;

    fn decode(payload: &[u8]) -> Result<Self, Self::Error> {
        let mut r = Reader::new(payload);
        r.read()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builder() -> FrequencyBuilder {
        OperatingFrequency::new()
    }

    // --- with_value ---

    #[test]
    fn with_value_accetta_i_valori_validi() {
        for f in [0, 1, 999, 1_000, 145_500_000, 433_000_000, 499_999_999] {
            assert_eq!(OperatingFrequency::with_value(f).unwrap().0, f);
        }
    }

    #[test]
    fn with_value_rifiuta_i_valori_fuori_range() {
        for f in [500_000_000, 500_000_001, 1_000_000_000, u64::MAX] {
            assert_eq!(
                OperatingFrequency::with_value(f).unwrap_err(),
                OperatingFrequencyError(f)
            );
        }
    }

    #[test]
    fn errore_di_with_value_contiene_il_valore() {
        let msg = OperatingFrequencyError(500_000_000).to_string();
        assert!(msg.contains("500000000"));
    }

    // --- builder: valori validi ---

    #[test]
    fn builder_vuoto_vale_zero() {
        assert_eq!(builder().build().unwrap().0, 0);
    }

    #[test]
    fn singoli_campi() {
        assert_eq!(builder().hz(123).build().unwrap().0, 123);
        assert_eq!(builder().khz(123).build().unwrap().0, 123_000);
        assert_eq!(builder().mhz(123).build().unwrap().0, 123_000_000);
    }

    #[test]
    fn tutti_i_campi_in_qualsiasi_ordine() {
        let a = builder().mhz(145).khz(500).hz(25).build().unwrap();
        let b = builder().hz(25).khz(500).mhz(145).build().unwrap();
        assert_eq!(a.0, 145_500_025);
        assert_eq!(b.0, a.0);
    }

    #[test]
    fn l_ultimo_valore_impostato_vince() {
        assert_eq!(builder().khz(100).khz(200).build().unwrap().0, 200_000);
        // anche un valore errato può essere sovrascritto
        assert_eq!(builder().khz(1000).khz(200).build().unwrap().0, 200_000);
    }

    #[test]
    fn massima_frequenza_valida() {
        let f = builder().mhz(499).khz(999).hz(999).build().unwrap();
        assert_eq!(f.0, 499_999_999);
    }

    // --- builder: errori ---

    #[test]
    fn hz_fuori_range() {
        for v in [1000, 4096, u16::MAX] {
            assert_eq!(builder().hz(v).build().unwrap_err(), BuildError::Hz(v));
        }
    }

    #[test]
    fn khz_fuori_range() {
        for v in [1000, 4096, u16::MAX] {
            assert_eq!(builder().khz(v).build().unwrap_err(), BuildError::Khz(v));
        }
    }

    #[test]
    fn mhz_fuori_range() {
        for v in [500, 999, u16::MAX] {
            assert_eq!(builder().mhz(v).build().unwrap_err(), BuildError::Mhz(v));
        }
    }

    #[test]
    fn con_piu_errori_viene_segnalato_prima_hz_poi_khz() {
        let err = builder().mhz(500).khz(1000).hz(1000).build().unwrap_err();
        assert_eq!(err, BuildError::Hz(1000));

        let err = builder().mhz(500).khz(1000).build().unwrap_err();
        assert_eq!(err, BuildError::Khz(1000));
    }

    #[test]
    fn messaggi_di_build_error() {
        assert_eq!(
            BuildError::Hz(1000).to_string(),
            "Hz must be in 0-999, got 1000"
        );
        assert_eq!(
            BuildError::Khz(1000).to_string(),
            "kHz must be in 0-999, got 1000"
        );
        assert_eq!(
            BuildError::Mhz(500).to_string(),
            "MHz must be in 0-499, got 500"
        );
    }
}
