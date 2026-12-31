use ci_v::{Command, command::NoDataArea};

use crate::Ic705;

pub use super::formats::{
    BuildError, FrequencyBandEdge, FrequencyBuilder, OperatingFrequency, OperatingFrequencyError,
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

#[derive(Debug, Command)]
#[cn(0x00)]
#[response(Data)]
#[data_area(OperatingFrequency)]
#[models(Ic705)]
pub struct TransceiveFrequency;

#[derive(Debug, Command)]
#[cn(0x03)]
#[response(Data)]
#[data_area(OperatingFrequency)]
#[models(Ic705)]
pub struct ReadOperatingFrequency;

#[derive(Debug, Command)]
#[cn(0x05)]
#[response(Ok)]
#[data_area(NoDataArea)]
#[models(Ic705)]
pub struct SetOperatingFrequency(#[data] pub OperatingFrequency);

#[derive(Debug, Command)]
#[cn(0x02)]
#[response(Data)]
#[data_area(FrequencyBandEdge)]
#[models(Ic705)]
pub struct ReadBandEdgeFrequency;
