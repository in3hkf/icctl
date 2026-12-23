use std::any::TypeId;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use all_model::commands::read_transceiver_id;
use ci_v::TransceiverId;
use ci_v::radio::{Radio, RadioResponse, RadioResponseHandler};
use drivers::usb::{UsbConnection, UsbPort};
use ic_705::Ic705;
use ic_705::commands::{MemoryContent, read_memory};

struct ResponsePrinter<D> {
    d: PhantomData<D>,
}

impl<D: Debug> ResponsePrinter<D> {
    pub fn print(&self, response: RadioResponse<D>) {
        match response {
            RadioResponse::Timeout(msg) => println!("{msg}"),
            RadioResponse::DataReceived(data) => println!("Data: {data:X?}"),
            RadioResponse::OKReceived => println!("OK received"),
            RadioResponse::NGReceived => println!("NG received"),
            RadioResponse::Error(e) => println!("{e}"),
        }
    }
}

impl RadioResponseHandler for ResponsePrinter<TransceiverId> {
    type Data = TransceiverId;

    fn handling(&mut self, radio_response: RadioResponse<Self::Data>) {
        self.print(radio_response);
    }
}

impl RadioResponseHandler for ResponsePrinter<MemoryContent> {
    type Data = MemoryContent;

    fn handling(&mut self, radio_response: RadioResponse<Self::Data>) {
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
        .request(read_transceiver_id())?
        .receive_and(ResponsePrinter::<TransceiverId> { d: PhantomData });

    ic705
        .request(read_memory().group(1)?.channel(10)?)?
        .receive_and(ResponsePrinter::<MemoryContent> { d: PhantomData });

    ic705
        .request(read_memory().group(1)?.channel(11)?)?
        .receive_and(ResponsePrinter::<MemoryContent> { d: PhantomData });

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(100));
    }

    Ok(())
}
