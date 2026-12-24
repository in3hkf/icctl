use ci_v::command::{self, Command, NoDataArea, ResponseKind};

use crate::Ic705;

pub use super::formats::{
    BuildError, FrequencyBuilder, OperatingFrequency, OperatingFrequencyError,
};

pub fn read_operating_frequency() -> ReadOperatingFrequency {
    ReadOperatingFrequency {}
}

pub fn set_operating_frequency(f: OperatingFrequency) -> SetOperatingFrequency {
    SetOperatingFrequency(f)
}

#[derive(Debug)]
pub struct ReadOperatingFrequency {}

impl Command<Ic705> for ReadOperatingFrequency {
    const Cn: u8 = 0x03;

    const Sc: &'static [u8] = &[];

    const N: usize = 1;

    const Response: ResponseKind = ResponseKind::Data;

    type ResponseDataArea = OperatingFrequency;

    fn encode(&mut self) -> ci_v::Bytes {
        command::Encoder::with_cn(Self::Cn).encode()
    }
}

#[derive(Debug)]
pub struct SetOperatingFrequency(OperatingFrequency);

impl Command<Ic705> for SetOperatingFrequency {
    const Cn: u8 = 0x05;

    const Sc: &'static [u8] = &[];

    const N: usize = 6;

    const Response: ResponseKind = ResponseKind::Ok;

    type ResponseDataArea = NoDataArea;

    fn encode(&mut self) -> ci_v::Bytes {
        command::Encoder::with_cn(Self::Cn)
            .formats::<OperatingFrequency>(&self.0)
            .encode()
    }
}
