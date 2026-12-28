use ci_v::command::{Command, NoDataArea, ResponseKind, format::Format};

use crate::{Ic705, commands::formats::FrequencyBandEgde};

pub use super::formats::{
    BuildError, FrequencyBuilder, OperatingFrequency, OperatingFrequencyError,
};

pub fn read_operating_frequency() -> ReadOperatingFrequency {
    ReadOperatingFrequency {}
}

pub fn set_operating_frequency(f: OperatingFrequency) -> SetOperatingFrequency {
    SetOperatingFrequency(f)
}

pub fn read_band_edge_frequency() -> ReadBandEdgeFrequency {
    ReadBandEdgeFrequency {}
}

#[derive(Debug)]
pub struct ReadOperatingFrequency {}

impl Command<Ic705> for ReadOperatingFrequency {
    const Cn: u8 = 0x03;

    const Sc: &'static [u8] = &[];

    const N: usize = 1;

    const Response: ResponseKind = ResponseKind::Data;

    type ResponseDataArea = OperatingFrequency;
}

#[derive(Debug)]
pub struct SetOperatingFrequency(OperatingFrequency);

impl Command<Ic705> for SetOperatingFrequency {
    const Cn: u8 = 0x05;

    const Sc: &'static [u8] = &[];

    const N: usize = 6;

    const Response: ResponseKind = ResponseKind::Ok;

    type ResponseDataArea = NoDataArea;

    fn request_data(&self) -> Option<ci_v::Bytes> {
        Some(self.0.encode())
    }
}

#[derive(Debug)]
pub struct ReadBandEdgeFrequency {}

impl Command<Ic705> for ReadBandEdgeFrequency {
    const Cn: u8 = 0x02;

    const Sc: &'static [u8] = &[];

    const N: usize = 1;

    const Response: ResponseKind = ResponseKind::Data;

    type ResponseDataArea = FrequencyBandEgde;
}
