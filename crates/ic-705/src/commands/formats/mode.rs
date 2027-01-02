use ci_v::{
    Bytes,
    command::format::{Format, ReadError, Reader},
};
use thiserror::Error;
use tools::bcd::{Bcd, BcdSliceExt};

/// Operating mode
/// p. 17
#[derive(Debug, Clone, Copy)]
pub enum Mode {
    Lsb,
    Usb,
    Am,
    Cw,
    Rtty,
    Fm,
    Wfm,
    Cw_R,
    Rtty_R,
    Dv,
}

impl Mode {
    pub(crate) fn as_u8(&self) -> u8 {
        match self {
            Mode::Lsb => 0,
            Mode::Usb => 1,
            Mode::Am => 2,
            Mode::Cw => 3,
            Mode::Rtty => 4,
            Mode::Fm => 5,
            Mode::Wfm => 6,
            Mode::Cw_R => 7,
            Mode::Rtty_R => 8,
            Mode::Dv => 17,
        }
    }
}

/// Filter setting
/// p. 17
#[derive(Debug, Default, Clone, Copy)]
pub enum FilterSetting {
    #[default]
    Fil1,
    Fil2,
    Fil3,
}

impl FilterSetting {
    pub(crate) fn as_u8(&self) -> u8 {
        match self {
            FilterSetting::Fil1 => 1,
            FilterSetting::Fil2 => 3,
            FilterSetting::Fil3 => 3,
        }
    }
}

/// Operating mode as command formats is the combination of Mode and Filter
/// setting, as described in p. 18.
#[derive(Debug, Clone, Copy)]
pub struct OperatingMode(Mode, FilterSetting);

impl OperatingMode {
    pub fn with_mode(mode: Mode) -> OperatingMode {
        OperatingMode(mode, FilterSetting::default())
    }

    pub fn change_filter(self, filter: FilterSetting) -> OperatingMode {
        OperatingMode(self.0, filter)
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum OperatingModeDecodeError {
    #[error("Operating Mode decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error("Operating Mode value {0} is not valid.")]
    ModeValue(u8),
    #[error("Filter setting value {0} is not valid.")]
    FilterSettingValue(u8),
}

impl Format for OperatingMode {
    type Error = OperatingModeDecodeError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let mode = match r.u8()? {
            0 => Ok(Mode::Lsb),
            1 => Ok(Mode::Usb),
            2 => Ok(Mode::Am),
            3 => Ok(Mode::Cw),
            4 => Ok(Mode::Rtty),
            5 => Ok(Mode::Fm),
            6 => Ok(Mode::Wfm),
            7 => Ok(Mode::Cw_R),
            8 => Ok(Mode::Rtty_R),
            17 => Ok(Mode::Dv),
            v @ _ => Err(OperatingModeDecodeError::ModeValue(v)),
        }?;

        let fil = match r.u8()? {
            1 => Ok(FilterSetting::Fil1),
            2 => Ok(FilterSetting::Fil2),
            3 => Ok(FilterSetting::Fil3),
            v @ _ => Err(OperatingModeDecodeError::FilterSettingValue(v)),
        }?;

        Ok(OperatingMode(mode, fil))
    }

    fn encode(&self) -> ci_v::Bytes {
        let mode = Bcd::from_valid(self.0.as_u8());
        let fil = Bcd::from_valid(self.1.as_u8());

        Bytes::from_iter(vec![mode, fil].bytes())
    }
}

/// Data mode. P. 18.
/// 00 -> Data mode OFF
/// 01 -> Data mode ON
#[derive(Debug, Default, Clone, Copy)]
pub enum DataMode {
    #[default]
    Off,
    On,
}

impl DataMode {
    #[inline]
    pub fn on(self) -> Self {
        Self::On
    }

    #[inline]
    pub fn off(self) -> Self {
        Self::Off
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DataModeDecodeError {
    #[error("Data Mode decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error("Data Mode value {0} is not valid.")]
    DataModeValue(u8),
}

impl Format for DataMode {
    type Error = DataModeDecodeError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        match r.u8()? {
            0 => Ok(DataMode::Off),
            1 => Ok(DataMode::On),
            n @ _ => Err(DataModeDecodeError::DataModeValue(n)),
        }
    }

    fn encode(&self) -> Bytes {
        match self {
            DataMode::Off => Bytes::from_iter(vec![0]),
            DataMode::On => Bytes::from_iter(vec![1]),
        }
    }
}

/// Digital squelch setting (p. 18).
///
/// Encoded as 1 byte, `[x|0]`:
///
/// | `x` | Digital squelch function       |
/// |-----|--------------------------------|
/// | `0` | OFF                            |
/// | `1` | Call sign squelch ON (DSQL)    |
/// | `2` | Code squelch ON (CSQL)         |
///
#[derive(Debug, Default, Clone, Copy)]
pub enum DigitalSquelch {
    #[default]
    Off,
    OnDsql,
    OnCsql,
}

impl DigitalSquelch {
    pub fn off(self) -> Self {
        Self::Off
    }

    pub fn on_dsql(self) -> Self {
        Self::OnDsql
    }

    pub fn on_csql(self) -> Self {
        Self::OnCsql
    }
}

#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum DigitalSquelchError {
    #[error("Digital Squelch value error: {0} ")]
    Value(u8),
    #[error("Operating Frequency decoding error: {0}")]
    Reader(#[from] ReadError),
}

impl Format for DigitalSquelch {
    type Error = DigitalSquelchError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let (d, z) = r.bcd()?.digits();
        if z != 0 {
            return Err(DigitalSquelchError::Value(z));
        }
        match d {
            0 => Ok(DigitalSquelch::Off),
            1 => Ok(DigitalSquelch::OnDsql),
            2 => Ok(DigitalSquelch::OnCsql),
            n @ _ => Err(DigitalSquelchError::Value(n)),
        }
    }

    fn encode(&self) -> Bytes {
        let mut v: u8 = 0;

        match self {
            DigitalSquelch::Off => (),
            DigitalSquelch::OnDsql => v += 10,
            DigitalSquelch::OnCsql => v += 20,
        };

        Bytes::from_iter(vec![v])
    }
}
