use ci_v::{
    Bytes, TransceiverId,
    command::{self, Command, ResponseKind},
    radio::Model,
};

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

    fn encode(&mut self) -> Bytes {
        command::Encoder::with_cn(<Self as Command<M>>::Cn)
            .sc(<Self as Command<M>>::Sc)
            .encode()
    }
}
