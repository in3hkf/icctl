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

    ic705.request(read_transceiver_id())?.exec(|response| {
        println!("{response}");
    });

    thread::sleep(Duration::from_secs(3));

    Ok(())
}
