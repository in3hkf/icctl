use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use all_model::commands::read_transceiver_id;
use ci_v::radio::Radio;
use drivers::usb::UsbPort;
use ic_705::Ic705;
use ic_705::commands::read_memory;

pub fn main() -> anyhow::Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || r.store(false, Ordering::SeqCst))?;

    let ep = "/dev/cu.usbmodem1201".into();

    let driver = UsbPort::connect(ep)?;
    let mut ic705 = Radio::with_model(Ic705).driver(driver);

    let res = ic705.exec(read_transceiver_id())?;

    println!("Response: {res}");

    let cmd = read_memory().group(1)?.channel(11)?;

    let res = ic705.exec(cmd)?;

    println!("Response: {res:?}");

    Ok(())
}
