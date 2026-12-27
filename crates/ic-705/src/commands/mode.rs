use ci_v::command::{Command, NoDataArea, ResponseKind, format::Format};

use crate::Ic705;

pub use super::formats::{FilterSetting, Mode, OperatingMode, OperatingModeDecodeError};

pub fn read_operating_mode() -> ReadOperatingMode {
    ReadOperatingMode {}
}

pub fn set_operating_mode(op_mode: OperatingMode) -> SetOperatingMode {
    SetOperatingMode(op_mode)
}

#[derive(Debug)]
pub struct ReadOperatingMode {}

impl Command<Ic705> for ReadOperatingMode {
    const Cn: u8 = 0x04;

    const Sc: &'static [u8] = &[];

    const N: usize = 1;

    const Response: ResponseKind = ResponseKind::Data;

    type ResponseDataArea = OperatingMode;
}

#[derive(Debug)]
pub struct SetOperatingMode(OperatingMode);

impl Command<Ic705> for SetOperatingMode {
    const Cn: u8 = 0x06;

    const Sc: &'static [u8] = &[];

    const N: usize = 3;

    const Response: ResponseKind = ResponseKind::Ok;

    type ResponseDataArea = NoDataArea;

    fn request_data(&self) -> Option<ci_v::Bytes> {
        Some(self.0.encode())
    }
}
