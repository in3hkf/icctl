use std::convert::identity;

use ci_v::{
    Bytes,
    command::format::{Format, ReadError, Reader},
};
use thiserror::Error;
use tools::bcd::{self, Bcd, BcdSliceExt};

/// Operating frequency (p. 17).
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

#[derive(Debug)]
pub struct EdgeNumber(u8);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[error("Valid Edge number for IC-705 is in the range: 0-30. The value {0} is not valid.")]
pub struct EdgeNumberError(u8);

impl EdgeNumber {
    pub fn new(number: u8) -> Result<Self, EdgeNumberError> {
        if number > 30 {
            return Err(EdgeNumberError(number));
        }

        Ok(EdgeNumber(number))
    }
}

/// Band edge frequency settings
/// p. 17.
#[derive(Debug)]
pub struct FrequencyBandEdge {
    edge_number: Option<EdgeNumber>,
    lower_edge: OperatingFrequency,
    higher_edge: OperatingFrequency,
}

impl FrequencyBandEdge {
    pub fn new() -> FrequencyBandEdgeBuilder<NoEdges> {
        FrequencyBandEdgeBuilder {
            edge_number: None,
            mode: NoEdges {},
        }
    }
}

pub struct NoEdges {}

pub struct WithLowerEdge(OperatingFrequency);
pub struct WithHigherEdge(OperatingFrequency);

pub struct WithTwoEdges {
    lower: OperatingFrequency,
    higher: OperatingFrequency,
}

pub struct FrequencyBandEdgeBuilder<Mode> {
    edge_number: Option<EdgeNumber>,
    mode: Mode,
}

impl FrequencyBandEdgeBuilder<NoEdges> {
    pub fn edge_number(self, en: EdgeNumber) -> FrequencyBandEdgeBuilder<NoEdges> {
        Self {
            edge_number: Some(en),
            ..self
        }
    }

    pub fn lower_edge(self, lower: OperatingFrequency) -> FrequencyBandEdgeBuilder<WithLowerEdge> {
        let FrequencyBandEdgeBuilder {
            edge_number,
            mode: _,
        } = self;

        FrequencyBandEdgeBuilder {
            edge_number,
            mode: WithLowerEdge(lower),
        }
    }

    pub fn higher_edge(
        self,
        higher: OperatingFrequency,
    ) -> FrequencyBandEdgeBuilder<WithHigherEdge> {
        let FrequencyBandEdgeBuilder {
            edge_number,
            mode: _,
        } = self;

        FrequencyBandEdgeBuilder {
            edge_number,
            mode: WithHigherEdge(higher),
        }
    }
}

impl FrequencyBandEdgeBuilder<WithLowerEdge> {
    pub fn edge_number(self, en: EdgeNumber) -> FrequencyBandEdgeBuilder<WithLowerEdge> {
        let FrequencyBandEdgeBuilder {
            edge_number: _,
            mode,
        } = self;

        FrequencyBandEdgeBuilder {
            edge_number: Some(en),
            mode,
        }
    }

    pub fn higher_edge(self, higher: OperatingFrequency) -> FrequencyBandEdgeBuilder<WithTwoEdges> {
        let FrequencyBandEdgeBuilder { edge_number, mode } = self;

        FrequencyBandEdgeBuilder {
            edge_number,
            mode: WithTwoEdges {
                lower: mode.0,
                higher: higher,
            },
        }
    }
}

impl FrequencyBandEdgeBuilder<WithHigherEdge> {
    pub fn edge_number(self, en: EdgeNumber) -> FrequencyBandEdgeBuilder<WithHigherEdge> {
        let FrequencyBandEdgeBuilder {
            edge_number: _,
            mode,
        } = self;

        FrequencyBandEdgeBuilder {
            edge_number: Some(en),
            mode,
        }
    }

    pub fn lower_edge(self, lower: OperatingFrequency) -> FrequencyBandEdgeBuilder<WithTwoEdges> {
        let FrequencyBandEdgeBuilder { edge_number, mode } = self;

        FrequencyBandEdgeBuilder {
            edge_number,
            mode: WithTwoEdges {
                lower: lower,
                higher: mode.0,
            },
        }
    }
}

impl FrequencyBandEdgeBuilder<WithTwoEdges> {
    pub fn edge_number(self, en: EdgeNumber) -> FrequencyBandEdgeBuilder<WithTwoEdges> {
        let FrequencyBandEdgeBuilder {
            edge_number: _,
            mode,
        } = self;

        FrequencyBandEdgeBuilder {
            edge_number: Some(en),
            mode,
        }
    }

    pub fn build(self) -> FrequencyBandEdge {
        let FrequencyBandEdgeBuilder { edge_number, mode } = self;

        FrequencyBandEdge {
            edge_number,
            lower_edge: mode.lower,
            higher_edge: mode.higher,
        }
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum FrequencyBandEdgeDecodeError {
    #[error("invalid BCD byte: {0:#04x}")]
    Bcd(u8),
    #[error(transparent)]
    EdgeNumber(#[from] EdgeNumberError),
    #[error(transparent)]
    FrequencyRange(#[from] OperatingFrequencyError),
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error("Band edge format error: 0x2D not found in the first 7 bytes: {0:X?}")]
    Format(Vec<u8>),
    #[error(transparent)]
    FrequencyDecode(#[from] FrequencyDecodeError),
}

impl Format for FrequencyBandEdge {
    type Error = FrequencyBandEdgeDecodeError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let look = r.peek_bytes(7)?;
        match look.iter().position(|&b| b == 0x2D).unwrap_or(usize::MAX) {
            5 => {
                let lower = r.read::<OperatingFrequency>()?;
                r.u8()?;
                let higher = r.read::<OperatingFrequency>()?;

                Ok(FrequencyBandEdge {
                    edge_number: None,
                    lower_edge: lower,
                    higher_edge: higher,
                })
            }
            6 => {
                let en = EdgeNumber::new(r.u8()?)?;
                let lower = r.read::<OperatingFrequency>()?;
                r.u8()?;
                let higher = r.read::<OperatingFrequency>()?;

                Ok(FrequencyBandEdge {
                    edge_number: Some(en),
                    lower_edge: lower,
                    higher_edge: higher,
                })
            }
            _ => Err(FrequencyBandEdgeDecodeError::Format(look.into())),
        }
    }

    fn encode(&self) -> Bytes {
        let mut v: Vec<u8> = Vec::new();
        if let Some(en) = &self.edge_number {
            v.push(Bcd::from_valid(en.0).byte());
        }
        v.extend_from_slice(&self.lower_edge.encode());
        v.push(0x2D);
        v.extend_from_slice(&self.higher_edge.encode());

        Bytes::from_iter(v)
    }
}

#[derive(Debug, Default)]
pub enum Duplex {
    #[default]
    Off,
    DuplexMinus,
    DiplexPlus,
}

#[derive(Debug, Default)]
pub enum Tone {
    #[default]
    Off,
    Tone,
    Tsql,
    Dtcs,
}

/// Duplex and Tone settings (p. 18).
///
/// Encoded as 1 byte, `[x|y]`:
///
/// | `x` | Duplex |
/// |-----|--------|
/// | `0` | OFF    |
/// | `1` | DUP-   |
/// | `2` | DUP+   |
///
/// | `y` | Tone |
/// |-----|------|
/// | `0` | OFF  |
/// | `1` | TONE |
/// | `2` | TSQL |
/// | `3` | DTCS |
///
#[derive(Debug, Default)]
pub struct DuplexAndTone(Duplex, Tone);

impl DuplexAndTone {
    pub fn duplex(self, duplex: Duplex) -> Self {
        Self(duplex, self.1)
    }

    pub fn tone(self, tone: Tone) -> Self {
        Self(self.0, tone)
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DuplexAndToneError {
    #[error("Duplex value error: {0} ")]
    DuplexValue(u8),
    #[error("Tone value error: {0} ")]
    ToneValue(u8),
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for DuplexAndTone {
    type Error = DuplexAndToneError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let (d, t) = r.bcd()?.digits();

        let duplex = match d {
            0 => Ok(Duplex::Off),
            1 => Ok(Duplex::DuplexMinus),
            2 => Ok(Duplex::DiplexPlus),
            n @ _ => Err(DuplexAndToneError::DuplexValue(n)),
        }?;

        let tone = match t {
            0 => Ok(Tone::Off),
            1 => Ok(Tone::Tone),
            2 => Ok(Tone::Tsql),
            3 => Ok(Tone::Dtcs),
            n @ _ => Err(DuplexAndToneError::ToneValue(n)),
        }?;

        Ok(DuplexAndTone(duplex, tone))
    }

    fn encode(&self) -> Bytes {
        let mut v: u8 = 0;
        match self.1 {
            Tone::Off => (),
            Tone::Tone => v += 1,
            Tone::Tsql => v += 2,
            Tone::Dtcs => v += 3,
        };

        match self.0 {
            Duplex::Off => (),
            Duplex::DuplexMinus => v += 10,
            Duplex::DiplexPlus => v += 20,
        };

        Bytes::from_iter(vec![v])
    }
}

/// Repeater tone/tone squelch frequency settings (p. 22).
#[derive(Debug)]
pub struct RepeaterToneFrequency(f32);

impl RepeaterToneFrequency {
    pub fn with(digits: impl IntoIterator<Item = Bcd>) -> Self {
        let dhz = digits
            .into_iter()
            .fold(0_u32, |acc, b| acc * 100 + u32::from(b.value()));

        RepeaterToneFrequency(dhz as f32 / 10.0)
    }

    pub fn to_bcd_bytes(&self) -> Vec<u8> {
        // invariante: 0.0 <= self.0 <= 299.9, quindi dhz <= 2999
        let dhz = (self.0 * 10.0).round() as u16;
        let bcd = |n: u16| (((n / 10) << 4) | (n % 10)) as u8;

        vec![0x00, bcd(dhz / 100), bcd(dhz % 100)]
    }
}

#[derive(Debug, Default)]
pub struct RepeaterToneFrequencyBuilder {
    dhz: Option<u8>,
    hz: Option<u16>,
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeaterToneBuildError {
    #[error("dHz (0.1 Hz) must be in 0-9, got {0}")]
    #[allow(non_camel_case_types)]
    dHz(u8),
    #[error("Hz must be in 0-299, got {0}")]
    Hz(u16),
}

impl RepeaterToneFrequencyBuilder {
    pub fn dhz(self, dhz: u8) -> Self {
        Self {
            dhz: Some(dhz),
            ..self
        }
    }

    pub fn hz(self, hz: u16) -> Self {
        Self {
            hz: Some(hz),
            ..self
        }
    }

    pub fn build(self) -> Result<RepeaterToneFrequency, RepeaterToneBuildError> {
        let dhz = self.dhz.unwrap_or(0);
        let hz = self.hz.unwrap_or(0);

        if dhz > 9 {
            return Err(RepeaterToneBuildError::dHz(dhz));
        }

        if hz > 299 {
            return Err(RepeaterToneBuildError::Hz(hz));
        }

        Ok(RepeaterToneFrequency(f32::from(hz) + f32::from(dhz) * 0.1))
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum RepeaterToneFrequencyDecodeError {
    #[error("invalid BCD byte: {0:#04x}")]
    Bcd(u8),
    #[error(transparent)]
    Range(#[from] RepeaterToneBuildError),
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for RepeaterToneFrequency {
    type Error = RepeaterToneFrequencyDecodeError;

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        let digits = r.bcd_slice(3)?;
        Ok(RepeaterToneFrequency::with(digits))
    }

    fn encode(&self) -> ci_v::Bytes {
        let v: Vec<u8> = self.to_bcd_bytes();
        Bytes::from_iter(v)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DtcsPolarity {
    Normal = 0,
    Reverse = 1,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DtcsError {
    #[error("codice DTCS fuori intervallo: {0:o}")]
    Code(u16),
    #[error("dati DTCS non validi")]
    Data,
}

/// Codice DTCS: tre cifre ottali.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DtcsCode(u8, u8);

/// DTCS code and polarity setting (p. 22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DtcsSetting {
    pub tx: DtcsPolarity,
    pub rx: DtcsPolarity,
    pub code: DtcsCode,
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DtcsSettingDecodeError {
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error("{0} Dtcs Polarity value is not valid: {1}")]
    Polarity(String, u8),
    #[error("Fixed value is not 0, but: {0}")]
    ZeroFixed(u8),
    #[error("{0} digit out of range: {1}")]
    Digit(u8, u8),
}

impl Format for DtcsSetting {
    type Error = DtcsSettingDecodeError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let (p_tx, p_rx) = r.bcd()?.digits();

        let tx_polarity = match p_tx {
            0 => Ok(DtcsPolarity::Normal),
            1 => Ok(DtcsPolarity::Reverse),
            n @ _ => Err(DtcsSettingDecodeError::Polarity("Transmit".into(), n)),
        }?;

        let rx_polarity = match p_rx {
            0 => Ok(DtcsPolarity::Normal),
            1 => Ok(DtcsPolarity::Reverse),
            n @ _ => Err(DtcsSettingDecodeError::Polarity("Receive".into(), n)),
        }?;

        let (z, f) = r.bcd()?.digits();

        if z != 0 {
            return Err(DtcsSettingDecodeError::ZeroFixed(z));
        }

        if f > 7 {
            return Err(DtcsSettingDecodeError::Digit(1, f));
        }

        let (s, t) = r.bcd()?.digits();

        if s > 7 {
            return Err(DtcsSettingDecodeError::Digit(2, s));
        }

        if t > 7 {
            return Err(DtcsSettingDecodeError::Digit(3, t));
        }

        Ok(DtcsSetting {
            tx: tx_polarity,
            rx: rx_polarity,
            code: DtcsCode(f, (s << 4) | t),
        })
    }

    fn encode(&self) -> Bytes {
        let mut polarity: u8 = 0;
        if self.tx == DtcsPolarity::Reverse {
            polarity += 10;
        }
        if self.rx == DtcsPolarity::Reverse {
            polarity += 1;
        }

        Bytes::from_iter(vec![polarity, self.code.0, self.code.1])
    }
}

/// Duplex Offset frequency setting (p. 17).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DuplexOffsetFrequency(u32);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[error(
    "Valid DuplexOffset Frequency for IC-705 is in the range: 0-9.999.999 Hz. The value {0} is not valid."
)]
pub struct DuplexOffsetFrequencyError(u32);

impl DuplexOffsetFrequency {
    pub fn new() -> FrequencyBuilder {
        FrequencyBuilder::default()
    }

    pub fn with_value(f: u32) -> Result<DuplexOffsetFrequency, DuplexOffsetFrequencyError> {
        match f {
            hz @ 0..=9_999_900 => Ok(DuplexOffsetFrequency(hz)),
            hz @ _ => Err(DuplexOffsetFrequencyError(hz)),
        }
    }

    pub(crate) fn compose(digits: impl IntoIterator<Item = Bcd>) -> DuplexOffsetFrequency {
        DuplexOffsetFrequency(
            digits
                .into_iter()
                .enumerate()
                .map(|(i, b)| b.value() as u32 * 100u32.pow(i as u32 + 1))
                .sum(),
        )
    }

    pub(crate) fn decompose(&self) -> impl Iterator<Item = Bcd> {
        (0..3).map(move |i| Bcd::from_value(self.0 as u64 / 100u64.pow(i + 1)))
    }
}

#[derive(Debug, Default)]
pub struct DuplexOffsetFrequencyBuilder {
    hz: Option<u16>,
    khz: Option<u16>,
    mhz: Option<u16>,
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuplexOffsetBuildError {
    #[error("Hz must be in 100-900, got {0}")]
    Hz(u16),
    #[error("kHz must be in 0-999, got {0}")]
    Khz(u16),
    #[error("MHz must be in 0-9, got {0}")]
    Mhz(u16),
}

impl DuplexOffsetFrequencyBuilder {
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

    pub fn build(self) -> Result<DuplexOffsetFrequency, BuildError> {
        let hz = self.hz.unwrap_or(0);
        let khz = self.khz.unwrap_or(0);
        let mhz = self.mhz.unwrap_or(0);

        if hz < 100 || hz > 900 {
            return Err(BuildError::Hz(hz));
        }

        if khz > 999 {
            return Err(BuildError::Khz(khz));
        }

        if mhz > 9 {
            return Err(BuildError::Mhz(mhz));
        }

        Ok(DuplexOffsetFrequency(
            u32::from(mhz) * 1_000_000 + u32::from(khz) * 1_000 + u32::from(hz),
        ))
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DuplexOffsetFrequencyDecodeError {
    #[error("invalid BCD byte: {0:#04x}")]
    Bcd(u8),
    #[error(transparent)]
    Range(#[from] DuplexOffsetFrequencyError),
    #[error("DuplexOffset Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for DuplexOffsetFrequency {
    type Error = FrequencyDecodeError;

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        let v = r.bcd_slice(3)?;
        Ok(DuplexOffsetFrequency::compose(v.into_iter().rev()))
    }

    fn encode(&self) -> ci_v::Bytes {
        let v: Vec<Bcd> = self.decompose().collect();
        Bytes::from_iter(v.bytes())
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

    // DuplexOffsetFrequency

    #[test]
    fn duplex_offset_frequency_compose() {
        assert_eq!(
            DuplexOffsetFrequency(5_432_100u32),
            DuplexOffsetFrequency::compose(vec![21, 43, 05].into_iter().map(Bcd::from_valid))
        );
    }

    #[test]
    fn duplex_offset_frequency_decompose() {
        assert_eq!(
            vec![21, 43, 05]
                .into_iter()
                .map(Bcd::from_valid)
                .collect::<Vec<Bcd>>(),
            DuplexOffsetFrequency(5_432_100u32)
                .decompose()
                .collect::<Vec<Bcd>>()
        )
    }
}
