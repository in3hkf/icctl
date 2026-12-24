use ci_v::command::{self, Command, NoDataArea, ResponseKind};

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

    fn encode(&mut self) -> ci_v::Bytes {
        command::Encoder::with_cn(Self::Cn).encode()
    }
}

#[derive(Debug)]
pub struct SetOperatingMode(OperatingMode);

impl Command<Ic705> for SetOperatingMode {
    const Cn: u8 = 0x06;

    const Sc: &'static [u8] = &[];

    const N: usize = 3;

    const Response: ResponseKind = ResponseKind::Ok;

    type ResponseDataArea = NoDataArea;

    fn encode(&mut self) -> ci_v::Bytes {
        command::Encoder::with_cn(Self::Cn)
            .formats::<OperatingMode>(&self.0)
            .encode()
    }
}
