use ci_v::{Command, command::NoDataArea};

pub use super::formats::Transceive;
use crate::Ic705;

pub fn read_transceive() -> ReadTransceive {
    ReadTransceive {}
}

pub fn set_transceive(transceive: Transceive) -> SetTransceive {
    SetTransceive(transceive)
}

#[derive(Debug, Command)]
#[cn(0x1A)]
#[sc([0x05, 0x01, 0x31])]
#[response(Data)]
#[data_area(Transceive)]
#[models(Ic705)]
pub struct ReadTransceive;

#[derive(Debug, Command)]
#[cn(0x1A)]
#[sc([0x05, 0x01, 0x31])]
#[response(Ok)]
#[data_area(NoDataArea)]
#[models(Ic705)]
pub struct SetTransceive(#[data] pub Transceive);
