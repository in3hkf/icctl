use crate::commands::formats::TransceiverId;

pub fn read_transceiver_id() -> ReadTransceiverID {
    ReadTransceiverID
}

use ci_v::Command;

#[derive(Debug, Command)]
#[cn(0x19)]
#[sc([0x00])]
#[response(Data)]
#[data_area(TransceiverId)]
pub struct ReadTransceiverID;
