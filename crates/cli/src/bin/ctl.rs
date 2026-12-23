use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use all_model::commands::read_transceiver_id;
use ci_v::radio::Radio;
use drivers::usb::{UsbConnection, UsbPort};
use ic_705::Ic705;
use ic_705::commands::read_memory;

pub fn main() -> anyhow::Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || r.store(false, Ordering::SeqCst))?;

    let mut ic705 = Radio::with_model(Ic705).connect(UsbConnection::default());

    // Questo sleep basta a garatire che lo spawn in controller possa riuscire
    // a connettersi con la radio e nel caso a terminare.
    thread::sleep(Duration::from_millis(100));

    ic705
        .request(read_transceiver_id())?
        .on_response(|response| {
            println!("{response}");
        });

    ic705
        .request(read_memory().group(1)?.channel(10)?)?
        .on_response(|response| {
            println!("Memory G1.C10: {response:?}");
        });

    ic705
        .request(read_memory().group(1)?.channel(11)?)?
        .on_response(|response| {
            println!("Memory G1.C11: {response:?}");
        });

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(100));
    }

    Ok(())
}
