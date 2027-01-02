use std::fmt::Debug;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use all_model::commands::read_transceiver_id;
use ci_v::command::format::Format;
use ci_v::radio::{Radio, RadioResponse, RadioResponseHandler};
use drivers::usb::UsbConnection;
use ic_705::Ic705;
use ic_705::commands::DtcsSettingDecodeError::Polarity;
use ic_705::commands::{
    Csql, DataMode, DigitalSquelch, DtcsCode, DtcsPolarity, DtcsSetting, DuplexAndTone,
    DuplexOffsetFrequency, DvTxCallSigns, FilterSetting, MemoryContent, MemoryName, Mode,
    OperatingFrequency, OperatingMode, ReadOperatingFrequency, RepeaterToneFrequency, Slot,
    SplitAndSelectMemory, Transceive, TransceiveFrequency, TransceiveMode, WithGroupAndChannel,
    WithGroupAndChannelBuilder, read_band_edge_frequency, read_memory, read_operating_frequency,
    read_operating_mode, read_transceive, set_memory, set_operating_frequency, set_operating_mode,
    set_transceive,
};

struct ResponsePrinter {}

impl ResponsePrinter {
    pub fn print<D: Debug>(&self, response: RadioResponse<D>) {
        match response {
            RadioResponse::Timeout(msg) => println!("{msg}"),
            RadioResponse::DataReceived(data) => println!("Data: {data:?}"),
            RadioResponse::OKReceived => println!("OK received"),
            RadioResponse::NGReceived => println!("NG received"),
            RadioResponse::Error(e) => println!("{e}"),
        }
    }
}

impl<D: Format + Debug> RadioResponseHandler<D> for ResponsePrinter {
    fn handling(&mut self, radio_response: RadioResponse<D>) {
        self.print(radio_response);
    }
}

pub fn main() -> anyhow::Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || r.store(false, Ordering::SeqCst))?;

    let mut ic705 = Radio::with_model(Ic705).connect(UsbConnection::default());

    // Questo sleep basta a garatire che lo spawn in controller possa riuscire
    // a connettersi con la radio e nel caso a terminare.
    thread::sleep(Duration::from_millis(100));

    ic705
        .subscribe::<TransceiveFrequency>()?
        .spawn(move |event| match event {
            Ok(freq) => {
                println!("Event received: {freq:?}");
                std::ops::ControlFlow::<()>::Continue(())
            }
            Err(e) => {
                eprintln!("Event non decodificabile: {e}");
                std::ops::ControlFlow::<()>::Continue(())
            }
        });

    ic705
        .subscribe::<TransceiveMode>()?
        .spawn(move |event| match event {
            Ok(freq) => {
                println!("Event received: {freq:?}");
                std::ops::ControlFlow::<()>::Continue(())
            }
            Err(e) => {
                eprintln!("Event non decodificabile: {e}");
                std::ops::ControlFlow::<()>::Continue(())
            }
        });

    ic705
        .request(read_transceiver_id())?
        .wait_response()
        .handling_with(ResponsePrinter {});

    ic705
        .request(read_memory().group(1)?.channel(10)?)?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_memory().group(1)?.channel(11)?)?
        .receive_and(ResponsePrinter {});

    ic705
        .request(set_operating_frequency(
            OperatingFrequency::new().mhz(144).khz(500).build()?,
        ))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_operating_frequency())?
        .receive_and(ResponsePrinter {});

    ic705
        .request(set_operating_mode(
            OperatingMode::with_mode(Mode::Lsb).change_filter(FilterSetting::Fil3),
        ))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_operating_mode())?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_band_edge_frequency())?
        .receive_and(ResponsePrinter {});

    ic705
        .request(set_operating_frequency(
            OperatingFrequency::new().mhz(14).khz(125).build()?,
        ))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_band_edge_frequency())?
        .receive_and(ResponsePrinter {});

    thread::sleep(Duration::from_secs(3));

    ic705
        .request(set_operating_frequency(
            OperatingFrequency::new().mhz(145).khz(500).build()?,
        ))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(set_operating_mode(OperatingMode::with_mode(Mode::Fm)))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_transceive())?
        .receive_and(ResponsePrinter {});

    ic705
        .request(set_transceive(Transceive::deactivated()))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_transceive())?
        .receive_and(ResponsePrinter {});

    thread::sleep(Duration::from_secs(10));

    ic705
        .request(set_transceive(Transceive::activated()))?
        .receive_and(ResponsePrinter {});

    ic705
        .request(read_transceive())?
        .receive_and(ResponsePrinter {});

    let tx_slot = Slot::builder()
        .freq(OperatingFrequency::new().mhz(144).khz(800).build()?)
        .op_mode(OperatingMode::with_mode(Mode::Fm))
        .data_mode(DataMode::Off)
        .duplex_tone(DuplexAndTone::default())
        .digital_squelch(DigitalSquelch::Off)
        .repeater_tone_freq1(RepeaterToneFrequency::builder().build()?)
        .repeater_tone_freq2(RepeaterToneFrequency::builder().build()?)
        .dtcs_code(DtcsSetting {
            tx: DtcsPolarity::Normal,
            rx: DtcsPolarity::Normal,
            code: DtcsCode::new(0o023)?,
        })
        .csql(Csql::new(0)?)
        .duplex_offset(DuplexOffsetFrequency::with_value(0)?)
        .dv_tx_call_signs(DvTxCallSigns::new());

    let rx_slot = tx_slot.clone();

    let memory_content = MemoryContent::builder()
        .group_channel(WithGroupAndChannelBuilder::new().group(4)?.channel(2)?)
        .split_select(SplitAndSelectMemory::default())
        .rx(rx_slot)
        .tx(tx_slot)
        .name(MemoryName::try_from("APRS")?);

    ic705
        .request(set_memory().memory_content(memory_content))?
        .receive_and(ResponsePrinter {});

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(100));
    }

    Ok(())
}
