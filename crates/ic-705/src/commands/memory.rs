use ci_v::{
    Bytes,
    command::{
        Command, ResponseKind,
        format::{self, Format, ReadError, Reader},
    },
};
use thiserror::Error;
use tools::bcd::{Bcd, compose};

use crate::{
    Ic705,
    commands::{
        OperatingFrequency, OperatingMode, OperatingModeDecodeError,
        formats::{
            CallChannelError, Channel, ChannelError, ChannelGroup, ChannelGroupError, ChannelType,
            DataMode, DataModeDecodeError, DigitalSquelch, DigitalSquelchError, DuplexAndTone,
            DuplexAndToneError, FrequencyDecodeError, RepeaterToneFrequency,
            RepeaterToneFrequencyDecodeError, SplitAndMemoryError, SplitAndSelectMemory,
        },
    },
};

pub fn read_memory() -> ReadContent<Empty> {
    ReadContent(Empty)
}

#[derive(Debug)]
pub struct ReadContent<Mode>(Mode);

pub struct Empty;

pub struct WithGroup(ChannelGroup);

impl ReadContent<Empty> {
    pub fn group(self, group: u8) -> Result<ReadContent<WithGroup>, ChannelGroupError> {
        let cg = ChannelGroup::group(group)?;
        Ok(ReadContent(WithGroup(cg)))
    }

    pub fn call_group(self) -> ReadContent<WithGroup> {
        let ccg = ChannelGroup::call();
        ReadContent(WithGroup(ccg))
    }
}

#[derive(Debug)]
pub struct WithGroupAndChannel {
    group: ChannelGroup,
    channel: Channel,
}

#[derive(Debug, Error)]
pub enum WithGroupAndChannelError {
    #[error("Group and Channel decoding error: {0}")]
    Reader(#[from] ReadError),
    #[error("Group error: {0}")]
    Group(String),
    #[error("Channel error: {0}")]
    Channel(String),
    #[error("Group error: {0}")]
    ChannelGroup(#[from] ChannelGroupError),
    #[error("Call Channel error: {0}")]
    CallChannel(#[from] CallChannelError),
    #[error("Channel number error: {0}")]
    ChannelNumber(#[from] ChannelError),
}

impl Format for WithGroupAndChannel {
    type Error = WithGroupAndChannelError;

    fn decode(r: &mut format::Reader<'_>) -> Result<Self, Self::Error> {
        // leggiamo i due byte del gruppo
        let group = match compose(r.bcd_slice(2)?.into_iter()) {
            n @ 0..=100 => ChannelGroup::group(n as u8)?,
            n @ _ => {
                return Err(WithGroupAndChannelError::Group(format!(
                    "Group value: {n} not valid"
                )));
            }
        };

        // leggiamo i due byte del canale
        let channel = match (group.is_call_group(), compose(r.bcd_slice(2)?.into_iter())) {
            (true, n @ 0..=3) => Channel::call(n as u8)?,
            (true, n @ _) => {
                return Err(WithGroupAndChannelError::Channel(format!(
                    "Call Channel number value: {n} not valid"
                )));
            }
            (false, n @ 0..=99) => Channel::channel(n as u8)?,
            (false, n @ _) => {
                return Err(WithGroupAndChannelError::Channel(format!(
                    "Channel number value: {n} not valid"
                )));
            }
        };

        Ok(WithGroupAndChannel { group, channel })
    }

    fn encode(&self) -> ci_v::Bytes {
        let mut v = Vec::with_capacity(4);
        v.append(&mut self.group.to_bcd());
        v.append(&mut self.channel.to_bcd());

        Bytes::from_iter(v)
    }
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReadContentError {
    #[error("Channel error: {0}")]
    Channel(#[from] ChannelError),

    #[error("Using Call Channel {0} in a no Channel Group {1}")]
    CallChannelNoCallGroup(u8, u8),

    #[error("Using No Call Channel {0} in a Call Channel Group {1}")]
    NoCallChannelCallGroup(u8, u8),
}

impl ReadContent<WithGroup> {
    pub fn channel(
        self,
        channel: u8,
    ) -> Result<ReadContent<WithGroupAndChannel>, ReadContentError> {
        let ch = Channel::channel(channel)?;
        let WithGroup(group) = self.0;
        match (group.is_call_group(), ch.is_call_channel()) {
            (true, true) | (false, false) => {
                Ok(ReadContent(WithGroupAndChannel { group, channel: ch }))
            }
            (true, false) => {
                let ChannelType::NoCall(ch) = ch.0 else {
                    unreachable!("function is_call_channel return false, but Channel Type is Call");
                };
                Err(ReadContentError::NoCallChannelCallGroup(ch, group.0))
            }
            (false, true) => {
                let ChannelType::Call(ch) = ch.0 else {
                    unreachable!(
                        "function is_call_channel return true, but Channel Type is NoCall"
                    );
                };
                Err(ReadContentError::CallChannelNoCallGroup(ch, group.0))
            }
        }
    }
}

impl Command<Ic705> for ReadContent<WithGroupAndChannel> {
    const Cn: u8 = 0x1A;

    const Sc: &'static [u8] = &[0x00];

    const N: usize = 6;

    const Response: ResponseKind = ResponseKind::Data;

    type ResponseDataArea = MemoryContent;

    fn request_data(&self) -> Option<Bytes> {
        Some(self.0.encode())
    }
}

#[derive(Debug)]
pub struct Slot {
    freq: OperatingFrequency,
    op_mode: OperatingMode,
    data_mode: DataMode,
    duplex_tone: DuplexAndTone,
    digital_squelch: DigitalSquelch,
    repeater_tone_freq1: RepeaterToneFrequency,
    repeater_tone_freq2: RepeaterToneFrequency,
    rest: Vec<Bcd>,
}

#[derive(Debug, Error)]
pub enum SlotError {
    #[error("Reader error: {0}")]
    Reader(#[from] ReadError),
    #[error("Slot reading reports: {0}")]
    Frequency(#[from] FrequencyDecodeError),
    #[error("Slot reading reports: {0}")]
    DataMode(#[from] DataModeDecodeError),
    #[error("Slot reading reports: {0}")]
    OpMode(#[from] OperatingModeDecodeError),
    #[error("Slot reading reports: {0}")]
    DuplexTone(#[from] DuplexAndToneError),
    #[error("Slot reading reports: {0}")]
    DigitalSquelch(#[from] DigitalSquelchError),
    #[error("Slot reading reports: {0}")]
    RepeaterTone(#[from] RepeaterToneFrequencyDecodeError),
}

impl Format for Slot {
    type Error = SlotError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let freq = r.read::<OperatingFrequency>()?;
        let op_mode = r.read::<OperatingMode>()?;
        let data_mode = r.read::<DataMode>()?;
        let duplex_tone = r.read::<DuplexAndTone>()?;
        let digital_squelch = r.read::<DigitalSquelch>()?;
        let repeater_tone_freq1 = r.read::<RepeaterToneFrequency>()?;
        let repeater_tone_freq2 = r.read::<RepeaterToneFrequency>()?;

        let rest = r.bcd_slice(31)?;

        Ok(Slot {
            freq,
            op_mode,
            data_mode,
            duplex_tone,
            digital_squelch,
            repeater_tone_freq1,
            repeater_tone_freq2,
            rest,
        })
    }

    fn encode(&self) -> Bytes {
        let mut v: Vec<u8> = Vec::new();
        v.extend_from_slice(&self.freq.encode());
        v.extend_from_slice(&self.op_mode.encode());
        v.extend_from_slice(&self.data_mode.encode());
        v.extend_from_slice(&self.duplex_tone.encode());
        v.extend_from_slice(&self.digital_squelch.encode());
        v.extend_from_slice(&self.repeater_tone_freq1.encode());
        v.extend_from_slice(&self.repeater_tone_freq2.encode());
        v.extend_from_slice(
            self.rest
                .iter()
                .map(|b| b.byte())
                .collect::<Vec<u8>>()
                .as_slice(),
        );

        Bytes::from_iter(v)
    }
}

#[derive(Debug)]
pub struct MemoryContent {
    pub group_channel: WithGroupAndChannel,
    pub split_select: SplitAndSelectMemory,
    pub rx: Slot,
    pub tx: Slot,
    pub name: String,
}

#[derive(Debug, Error)]
pub enum MemoryContentError {
    #[error("Reader error: {0}")]
    Reader(#[from] ReadError),
    #[error("Group and Channel decoding error: {0}")]
    GroupAndChannel(#[from] WithGroupAndChannelError),
    #[error("Split and Select memory error: {0}")]
    SplitSelect(#[from] SplitAndMemoryError),
    #[error("Memory Content reports: {0}")]
    Slot(#[from] SlotError),
}

impl Format for MemoryContent {
    type Error = MemoryContentError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let group_channel = r.read::<WithGroupAndChannel>()?;
        let split_select = r.read::<SplitAndSelectMemory>()?;
        let rx = r.read::<Slot>()?;
        let tx = r.read::<Slot>()?;
        let name = String::from(r.text(16)?);
        Ok(MemoryContent {
            group_channel,
            split_select,
            rx,
            tx,
            name,
        })
    }

    fn encode(&self) -> Bytes {
        let mut v: Vec<u8> = Vec::new();
        v.extend_from_slice(&self.group_channel.encode());
        v.extend_from_slice(&self.rx.encode());
        v.extend_from_slice(&self.tx.encode());
        v.extend_from_slice(self.name.as_bytes());
        Bytes::from_iter(v)
    }
}
