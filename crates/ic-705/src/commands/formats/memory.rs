use ci_v::{
    Bytes,
    command::format::{Format, ReadError},
};
use thiserror::Error;
use tools::bcd::Bcd;

/// Memory group number
/// 0000 ~ 0099: Memory channel group
///        0100: Call channel group
#[derive(Debug)]
pub struct ChannelGroup(pub(crate) u8);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[error("Valid Channel Groups are between 0 and 99. Group {0} is not valid.")]
pub struct ChannelGroupError(u8);

impl ChannelGroup {
    /// group ritorna il `ChannelGroup` specificato nel parametro `group`se tale
    /// valore rientra nel range ammesso: 0000 - 0099. Altrimenti la funzione
    /// ritorna l'errore `ChannelGroupError`.
    pub fn group(group: u8) -> Result<Self, ChannelGroupError> {
        match group {
            n @ _ if n <= 100 => Ok(Self(n)),
            m @ _ => Err(ChannelGroupError(m)),
        }
    }

    /// call ritorna il gruppo di canali associato alle frequenze `Call`.
    /// Tale gruppo ha necessariamente valore 100.
    pub fn call() -> Self {
        Self(100)
    }

    #[inline]
    pub(crate) fn is_call_group(&self) -> bool {
        self.0 == 100
    }

    pub fn to_bcd(&self) -> Vec<u8> {
        if self.is_call_group() {
            return vec![0x01, 0x00];
        }

        let Some(bcd_value) = Bcd::new(self.0) else {
            panic!(
                "La costruzione del Memory Channel group non ha rispettato l'invariante 0 < ch < 99"
            );
        };
        let mut gr = vec![bcd_value.byte()];
        gr.insert(0, 0x00);

        gr
    }
}

#[doc(hidden)]
#[derive(Debug)]
pub(crate) enum ChannelType {
    Call(u8),
    NoCall(u8),
}

/// Memory channel numbers
/// • When Memory channel group is selected,
///     0000 ~ 0099: 00 ~ 99
/// • When Call channel group is selected,
///     0000, 0001: 144 C1, C2
///     0002, 0003: 430 C1, C2
#[derive(Debug)]
pub struct Channel(pub(crate) ChannelType);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[error("Valid Channels are between 0 and 99. Channel {0} is not valid.")]
pub struct ChannelError(u8);

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[error("Valid Call Channels are between 0 and 3. Call Channel {0} is not valid.")]
pub struct CallChannelError(u8);

impl Channel {
    /// channel ritorna il `Channel` specificato nel parametro `channel` se tale
    /// valore rientra nel range ammesso: 0000 - 0099. Altrimenti la funzione
    /// ritorna l'errore `ChannelError`.
    pub fn channel(channel: u8) -> Result<Self, ChannelError> {
        match channel {
            n @ _ if n <= 99 => Ok(Self(ChannelType::NoCall(n))),
            m @ _ => Err(ChannelError(m)),
        }
    }

    /// call ritorna il canale associato alle frequenze `Call`.
    /// Tale canale ha necessariamente uno dei valori:
    ///
    /// | Banda | C1 | C2 |
    /// |-------|----|----|
    /// | 144   | 0  | 1  |
    /// | 433   | 2  | 3  |
    ///
    pub fn call(channel: u8) -> Result<Self, CallChannelError> {
        match channel {
            n @ _ if n <= 3 => Ok(Self(ChannelType::Call(n))),
            m @ _ => Err(CallChannelError(m)),
        }
    }

    #[inline]
    pub(crate) fn is_call_channel(&self) -> bool {
        match self.0 {
            ChannelType::Call(_) => true,
            ChannelType::NoCall(_) => false,
        }
    }

    pub fn to_bcd(&self) -> Vec<u8> {
        let c = match self.0 {
            ChannelType::Call(c) => c,
            ChannelType::NoCall(c) => c,
        };

        let Some(bcd_value) = Bcd::new(c) else {
            panic!(
                "La costruzione del Memory Channel number non ha rispettato l'invariante 0 < ch <= 99"
            )
        };

        vec![0x00, bcd_value.byte()]
    }
}

#[derive(Debug, Default)]
pub enum Split {
    #[default]
    Off,
    On,
}

#[derive(Debug, Default)]
pub enum SelectMemory {
    Off,
    #[default]
    Star1,
    Star2,
    Star3,
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
#[error("Select Memory with no valid value: {0}")]
pub struct SelectMemoryError(u8);

impl SelectMemory {
    fn with(value: u8) -> Result<Self, SelectMemoryError> {
        match value {
            0 => Ok(SelectMemory::Off),
            1 => Ok(SelectMemory::Star1),
            2 => Ok(SelectMemory::Star2),
            3 => Ok(SelectMemory::Star3),
            n @ _ => Err(SelectMemoryError(n)),
        }
    }
}

/// Encoded as 1 byte, `[x|y]`:
///
/// | `x` | Split |
/// |-----|-------|
/// | `0` | OFF   |
/// | `1` | ON    |
///
/// | `y` | Select memory |
/// |-----|---------------|
/// | `0` | OFF           |
/// | `1` | ★1            |
/// | `2` | ★2            |
/// | `3` | ★3            |
///
/// For the Call channel, `y` must be set to `0`.
#[derive(Debug, Default)]
pub struct SplitAndSelectMemory(Split, SelectMemory);

impl SplitAndSelectMemory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn split(self, split: Split) -> Self {
        Self(split, self.1)
    }

    pub fn select_memory(self, sm: SelectMemory) -> Self {
        Self(self.0, sm)
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum SplitAndMemoryError {
    #[error("Split and Select memory value error: {0} ")]
    Value(u8),
    #[error(transparent)]
    SelectMemory(#[from] SelectMemoryError),
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for SplitAndSelectMemory {
    type Error = SplitAndMemoryError;

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        let b = r.u8()?;
        match b {
            s @ 0..=3 => Ok(SplitAndSelectMemory(Split::Off, SelectMemory::with(s)?)),
            s @ 10..=13 => Ok(SplitAndSelectMemory(Split::On, SelectMemory::with(s / 10)?)),
            s @ _ => Err(SplitAndMemoryError::Value(s)),
        }
    }

    fn encode(&self) -> ci_v::Bytes {
        let mut v: u8 = 0;
        match self.1 {
            SelectMemory::Off => (),
            SelectMemory::Star1 => v += 1,
            SelectMemory::Star2 => v += 2,
            SelectMemory::Star3 => v += 3,
        };

        if let Split::On = self.0 {
            v *= 10;
        }

        Bytes::from_iter(vec![v])
    }
}

/// Memory name - 16 bytes.
/// All characters are usable (p. 19).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryName(String);

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum MemoryNameError {
    #[error("nome troppo lungo: {0} byte (max {max})", max = MemoryName::LEN)]
    TooLong(usize),
    #[error("carattere non ammesso: byte {0:#04x}")]
    InvalidByte(u8),
}

impl MemoryName {
    pub const LEN: usize = 16;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_allowed(b: u8) -> bool {
        b == b' ' || b.is_ascii_graphic() // graphic: 0x21..=0x7E
    }
}

impl TryFrom<&str> for MemoryName {
    type Error = MemoryNameError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        // Gli spazi finali sono padding: li tolgo per avere un round-trip coerente.
        let s = s.trim_end_matches(' ');

        if let Some(b) = s.bytes().find(|&b| !Self::is_allowed(b)) {
            return Err(MemoryNameError::InvalidByte(b));
        }

        if s.len() > Self::LEN {
            return Err(MemoryNameError::TooLong(s.len()));
        }
        Ok(Self(s.to_owned()))
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum MemoryNameDecodeError {
    #[error("Memory name decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error(transparent)]
    MemoryName(#[from] MemoryNameError),
}

impl Format for MemoryName {
    type Error = MemoryNameDecodeError;

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        Ok(MemoryName::try_from(r.text(Self::LEN)?)?)
    }

    fn encode(&self) -> ci_v::Bytes {
        ci_v::Bytes::from_iter(
            self.0
                .bytes()
                .chain(std::iter::repeat(b' '))
                .take(Self::LEN),
        )
    }
}
