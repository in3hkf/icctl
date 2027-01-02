use ci_v::{
    Bytes, Command,
    command::{
        NoDataArea,
        format::{self, Format, ReadError, Reader},
    },
};
use thiserror::Error;
use tools::bcd::compose;

use crate::{
    Ic705,
    commands::{
        OperatingFrequency, OperatingMode, OperatingModeDecodeError,
        formats::{ChannelType, MemoryName, MemoryNameDecodeError},
    },
};

pub use super::formats::{
    CallChannelError, Channel, ChannelError, ChannelGroup, ChannelGroupError, Csql,
    CsqlDecoderError, DataMode, DataModeDecodeError, DigitalSquelch, DigitalSquelchError,
    DtcsSetting, DtcsSettingDecodeError, DuplexAndTone, DuplexAndToneError, DuplexOffsetFrequency,
    DuplexOffsetFrequencyDecodeError, DvTxCallSigns, DvTxCallSignsDecoderError,
    FrequencyDecodeError, RepeaterToneFrequency, RepeaterToneFrequencyDecodeError,
    SplitAndMemoryError, SplitAndSelectMemory,
};

pub fn read_memory() -> ReadContentBuilder<Empty> {
    ReadContentBuilder(Empty)
}

pub fn set_memory() -> SetContentBuilder {
    SetContentBuilder::new()
}

#[derive(Debug)]
pub struct ReadContentBuilder<Mode>(Mode);

pub struct Empty;

pub struct WithGroup(ChannelGroup);

impl ReadContentBuilder<Empty> {
    pub fn group(self, group: u8) -> Result<ReadContentBuilder<WithGroup>, ChannelGroupError> {
        let cg = ChannelGroup::group(group)?;
        Ok(ReadContentBuilder(WithGroup(cg)))
    }

    pub fn call_group(self) -> ReadContentBuilder<WithGroup> {
        let ccg = ChannelGroup::call();
        ReadContentBuilder(WithGroup(ccg))
    }
}

pub struct SetContentBuilder;

impl SetContentBuilder {
    pub fn new() -> SetContentBuilder {
        SetContentBuilder
    }

    pub fn memory_content(self, content: MemoryContent) -> SetContent {
        SetContent(content)
    }
}

#[derive(Debug)]
pub struct WithGroupAndChannel {
    group: ChannelGroup,
    channel: Channel,
}

#[derive(Debug)]
pub struct WithGroupAndChannelBuilder<Mode>(Mode);

impl WithGroupAndChannelBuilder<Empty> {
    pub fn new() -> WithGroupAndChannelBuilder<Empty> {
        WithGroupAndChannelBuilder(Empty)
    }
}

impl<Empty> WithGroupAndChannelBuilder<Empty> {
    pub fn group(
        self,
        group: u8,
    ) -> Result<WithGroupAndChannelBuilder<WithGroup>, ChannelGroupError> {
        let cg = ChannelGroup::group(group)?;
        Ok(WithGroupAndChannelBuilder(WithGroup(cg)))
    }

    pub fn call_group(self) -> WithGroupAndChannelBuilder<WithGroup> {
        let ccg = ChannelGroup::call();
        WithGroupAndChannelBuilder(WithGroup(ccg))
    }
}

impl WithGroupAndChannelBuilder<WithGroup> {
    pub fn channel(self, channel: u8) -> Result<WithGroupAndChannel, WithGroupAndChannelError> {
        let ch = Channel::channel(channel)?;
        let WithGroup(group) = self.0;
        match (group.is_call_group(), ch.is_call_channel()) {
            (true, true) | (false, false) => Ok(WithGroupAndChannel { group, channel: ch }),
            (true, false) => {
                let ChannelType::NoCall(ch) = ch.0 else {
                    unreachable!("function is_call_channel return false, but Channel Type is Call");
                };
                Err(WithGroupAndChannelError::Channel(format!(
                    "Call Channel number value: {ch} not valid in Call Group: {}",
                    group.0
                )))
            }
            (false, true) => {
                let ChannelType::Call(ch) = ch.0 else {
                    unreachable!(
                        "function is_call_channel return true, but Channel Type is NoCall"
                    );
                };

                Err(WithGroupAndChannelError::Channel(format!(
                    "Call Channel number value: {ch} not valid for not Call group: {}",
                    group.0
                )))
            }
        }
    }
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

impl ReadContentBuilder<WithGroup> {
    pub fn channel(self, channel: u8) -> Result<ReadContent, ReadContentError> {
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

#[derive(Debug, Clone)]
pub struct Slot {
    freq: OperatingFrequency,
    op_mode: OperatingMode,
    data_mode: DataMode,
    duplex_tone: DuplexAndTone,
    digital_squelch: DigitalSquelch,
    repeater_tone_freq1: RepeaterToneFrequency,
    repeater_tone_freq2: RepeaterToneFrequency,
    dtcs_code: DtcsSetting,
    csql: Csql,
    duplex_offset: DuplexOffsetFrequency,
    dv_tx_call_signs: DvTxCallSigns,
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
    #[error("Slot reading reports: {0}")]
    DtcsCode(#[from] DtcsSettingDecodeError),
    #[error("Slot reading reports: {0}")]
    Csql(#[from] CsqlDecoderError),
    #[error("Slot reading reports: {0}")]
    DuplexOffset(#[from] DuplexOffsetFrequencyDecodeError),
    #[error("Slot reading reports: {0}")]
    DvTxCallSigns(#[from] DvTxCallSignsDecoderError),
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
        let dtcs_code = r.read::<DtcsSetting>()?;
        let csql = r.read::<Csql>()?;
        let duplex_offset = r.read::<DuplexOffsetFrequency>()?;
        let dv_tx_call_signs = r.read::<DvTxCallSigns>()?;

        Ok(Slot {
            freq,
            op_mode,
            data_mode,
            duplex_tone,
            digital_squelch,
            repeater_tone_freq1,
            repeater_tone_freq2,
            dtcs_code,
            csql,
            duplex_offset,
            dv_tx_call_signs,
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
        v.extend_from_slice(&self.dtcs_code.encode());
        v.extend_from_slice(&self.csql.encode());
        v.extend_from_slice(&self.duplex_offset.encode());
        v.extend_from_slice(&self.dv_tx_call_signs.encode());

        Bytes::from_iter(v)
    }
}

#[derive(Debug)]
pub struct MemoryContent {
    pub group_channel: WithGroupAndChannel,
    pub split_select: SplitAndSelectMemory,
    pub rx: Slot,
    pub tx: Slot,
    pub name: MemoryName,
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
    #[error("Memory Name reports: {0}")]
    Name(#[from] MemoryNameDecodeError),
}

impl Format for MemoryContent {
    type Error = MemoryContentError;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error> {
        let group_channel = r.read::<WithGroupAndChannel>()?;
        let split_select = r.read::<SplitAndSelectMemory>()?;
        let rx = r.read::<Slot>()?;
        let tx = r.read::<Slot>()?;
        let name = r.read::<MemoryName>()?;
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
        v.extend_from_slice(&self.split_select.encode());
        v.extend_from_slice(&self.rx.encode());
        v.extend_from_slice(&self.tx.encode());
        v.extend_from_slice(&self.name.encode());
        Bytes::from_iter(v)
    }
}

macro_rules! step_builder {
    // Ultimo passo: costruisce il target
    (@step $target:ident; [$($done:ident: $done_ty:ty),*];
     $state:ident => $field:ident: $ty:ty) => {
        #[must_use]
        pub struct $state { $($done: $done_ty),* }

        impl $state {
            pub fn $field(self, $field: $ty) -> $target {
                $target { $($done: self.$done,)* $field }
            }
        }
    };

    // Passo intermedio: genera lo stato e prosegue
    (@step $target:ident; [$($done:ident: $done_ty:ty),*];
     $state:ident => $field:ident: $ty:ty, $next:ident => $($rest:tt)+) => {
        #[must_use]
        pub struct $state { $($done: $done_ty),* }

        impl $state {
            pub fn $field(self, $field: $ty) -> $next {
                $next { $($done: self.$done,)* $field }
            }
        }

        step_builder!(@step $target; [$($done: $done_ty,)* $field: $ty]; $next => $($rest)+);
    };

    // Punto di ingresso
    ($target:ident; $first:ident => $($rest:tt)+) => {
        impl $target {
            pub fn builder() -> $first {
                $first {}
            }
        }

        step_builder!(@step $target; []; $first => $($rest)+);
    };
}

// Slot builder generation.
step_builder! {
    Slot;
    NeedsFreq           => freq: OperatingFrequency,
    NeedsOpMode         => op_mode: OperatingMode,
    NeedsDataMode       => data_mode: DataMode,
    NeedsDuplexTone     => duplex_tone: DuplexAndTone,
    NeedsDigitalSquelch => digital_squelch: DigitalSquelch,
    NeedsRepeaterTone1  => repeater_tone_freq1: RepeaterToneFrequency,
    NeedsRepeaterTone2  => repeater_tone_freq2: RepeaterToneFrequency,
    NeedsDtcsCode       => dtcs_code: DtcsSetting,
    NeedsCsql           => csql: Csql,
    NeedsDuplexOffset   => duplex_offset: DuplexOffsetFrequency,
    NeedsCallSigns      => dv_tx_call_signs: DvTxCallSigns
}

// MemoryContent builder generation.
step_builder! {
    MemoryContent;
    NeedsGroupChannel => group_channel: WithGroupAndChannel,
    NeedsSplitSelect  => split_select: SplitAndSelectMemory,
    NeedsRx           => rx: Slot,
    NeedsTx           => tx: Slot,
    NeedsName         => name: MemoryName
}

// Commands

#[derive(Debug, Command)]
#[cn(0x1A)]
#[sc([0x00])]
#[response(Data)]
#[data_area(MemoryContent)]
#[models(Ic705)]
pub struct ReadContent(#[data] pub WithGroupAndChannel);

#[derive(Debug, Command)]
#[cn(0x1A)]
#[sc([0x00])]
#[response(Ok)]
#[data_area(NoDataArea)]
#[models(Ic705)]
pub struct SetContent(#[data] pub MemoryContent);
