use ci_v::{
    Bytes,
    command::{
        DataAreaDecoder,
        format::{Format, ReadError, Reader},
    },
};
use thiserror::Error;
use tools::bcd::{Bcd, BcdSliceExt};

/// Operating mode
/// p. 17
#[derive(Debug)]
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
#[derive(Debug, Default)]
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
#[derive(Debug)]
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

    fn decode(r: &mut ci_v::command::format::Reader<'_>) -> Result<Self, Self::Error> {
        let mode = match r.bcd()?.byte() {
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

        let fil = match r.bcd()?.byte() {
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

impl DataAreaDecoder for OperatingMode {
    type Error = OperatingModeDecodeError;

    fn decode(payload: &[u8]) -> Result<Self, Self::Error> {
        let mut r = Reader::new(payload);
        r.read()
    }
}
