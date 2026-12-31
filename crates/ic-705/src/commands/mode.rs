use ci_v::{Command, command::NoDataArea};

use crate::Ic705;

pub use super::formats::{FilterSetting, Mode, OperatingMode, OperatingModeDecodeError};

pub fn read_operating_mode() -> ReadOperatingMode {
    ReadOperatingMode {}
}

pub fn set_operating_mode(op_mode: OperatingMode) -> SetOperatingMode {
    SetOperatingMode(op_mode)
}

#[derive(Debug, Command)]
#[cn(0x01)]
#[response(Data)]
#[data_area(OperatingMode)]
#[models(Ic705)]
pub struct TransceiveMode;

#[derive(Debug, Command)]
#[cn(0x04)]
#[response(Data)]
#[data_area(OperatingMode)]
#[models(Ic705)]
pub struct ReadOperatingMode;

#[derive(Debug, Command)]
#[cn(0x06)]
#[response(Ok)]
#[data_area(NoDataArea)]
#[models(Ic705)]
pub struct SetOperatingMode(#[data] pub OperatingMode);
