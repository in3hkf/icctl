use ci_v::{
    Bytes,
    command::{self, Command, ResponseKind, format::Reader},
    radio::Model,
};

use crate::commands::formats::TransceiverId;

pub fn read_transceiver_id() -> ReadTransceiverID {
    ReadTransceiverID
}

#[derive(Debug)]
pub struct ReadTransceiverID;

impl<M: Model> Command<M> for ReadTransceiverID {
    const Cn: u8 = 0x19;

    const Sc: &'static [u8] = &[0x0];

    const N: usize = 2;

    const Response: ResponseKind = ResponseKind::Data;

    type ResponseDataArea = TransceiverId;

    fn response_data(
        &self,
        payload: &[u8],
    ) -> Result<Self::ResponseDataArea, <Self::ResponseDataArea as command::format::Format>::Error>
    {
        let mut r = Reader::new(payload);
        r.read::<TransceiverId>()
    }

    fn request_data(&self) -> Option<Bytes> {
        None
    }
}
