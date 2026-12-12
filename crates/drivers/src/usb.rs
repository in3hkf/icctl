use std::{
    io::{self, BufRead, BufReader, Write},
    println,
};

use ci_v::{connector::Connector, radio::Model};
use ci_v_link::{
    EOM_CODE,
    driver::{Driver, DriverError, ErrorKind},
    frame::{
        Frame as FrameTrait,
        decoder::{FrameDecodeError, decode_frame},
        encoder::{self, EncodeError},
    },
};
use serialport::{SerialPort, SerialPortType};
use std::{boxed::Box, string::String, vec::Vec};
use thiserror::Error;

// Verificato su macOS con IC-705: cu.usbmodem11201 (A) e cu.usbmodem11203 (B).
#[cfg(target_os = "macos")]
const PORT_PREFIXES: &[&str] = &["/dev/cu.usbmodem"];

// NON verificato su hardware: ipotesi CDC ACM (ttyACM*), con ttyUSB*
// per eventuali convertitori; si assume che la A abbia il numero più basso.
#[cfg(target_os = "linux")]
const PORT_PREFIXES: &[&str] = &["/dev/ttyACM", "/dev/ttyUSB"];

// TODO! Al momento su Windows non compila. Quando avrò necessità di usare icctl
// da Windows valuterò una qualche soluzione.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("Ricerca automatica della porta supportata solo su macOS e Linux");

#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    SerialPort(#[from] serialport::Error),
    #[error("I/O error from USB reports: {0}")]
    Io(#[from] std::io::Error),
    #[error("unexpected end of stream")]
    Eof,
    #[error("Encode error: {0}")]
    Encoder(#[from] EncodeError),
    #[error("Frame Decoder Error: {0}")]
    FrameDecoder(#[from] FrameDecodeError),
}

impl DriverError for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::Eof => ErrorKind::Disconnected,
            Self::Io(e) if e.kind() == io::ErrorKind::TimedOut => ErrorKind::Timeout,
            Self::SerialPort(e) => {
                if let serialport::ErrorKind::Io(eio) = e.kind() {
                    if eio == io::ErrorKind::TimedOut {
                        ErrorKind::Timeout
                    } else {
                        ErrorKind::Disconnected
                    }
                } else {
                    ErrorKind::Disconnected
                }
            }
            _ => ErrorKind::Disconnected,
        }
    }
}

/// Frame è la PDU del livello Data Link la cui rappresentazione nel protocollo
/// CI-V è la seguente:
///
/// ```text
/// +----------+---------+-----+
/// | PREAMBLE | PAYLOAD | EOM |
/// +----------+---------+-----+
/// 0          2        N+2  N+1
/// ```
///
/// | Campo    | Dimensione | Descrizione                |
/// |----------|------------|----------------------------|
/// | PREAMBLE | 2 Byte     | Preambolo: due byte FE     |
/// | PAYLOAD  | N Byte     | Payload: CI-V Cn+Sc+Data   |
/// | EOM      | 1 Byte     | End Of Message: un byte FD |
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Frame {
    pub payload: Vec<u8>,
    pub payload_len: usize,
}

impl ci_v_link::frame::Frame for Frame {
    fn with_payload<P: AsRef<[u8]>>(payload: P) -> Self {
        let payload_ref = payload.as_ref();
        let payload_len = payload_ref.len();

        Frame {
            payload: payload_ref.to_vec(),
            payload_len,
        }
    }

    fn payload(&self) -> &[u8] {
        &self.payload
    }
}

#[derive(Debug)]
pub struct UsbPort {
    reader: BufReader<Box<dyn SerialPort>>,
    rx_buffer: Vec<u8>,
}

impl UsbPort {
    pub fn name(&self) -> Option<String> {
        self.reader.get_ref().name()
    }
}

impl Driver for UsbPort {
    type Error = Error;
    type Frame = Frame;

    fn receive_frame(&mut self) -> Result<Self::Frame, Self::Error> {
        // Se `rx_buffer` ha `EOM_CODE` come ultimo byte, allora contiene già
        // un frame completo ed usato. Possiamo partire con la ricezione di un
        // nuovo frame e quindi ripuliamo il buffer in ricezione.
        if self.rx_buffer.last() == Some(&EOM_CODE) {
            self.rx_buffer.clear();
        }

        match self.reader.read_until(EOM_CODE, &mut self.rx_buffer) {
            Ok(n) => {
                // se read_until ritorna 0 significa che driver è arrivato ad EoF.
                if n == 0 {
                    return Err(Error::Eof);
                }

                return Ok(Frame::with_payload(decode_frame(&self.rx_buffer)?));
            }
            Err(e) => match e.kind() {
                std::io::ErrorKind::TimedOut => {
                    eprintln!("Timeout");
                    return Err(Error::from(e));
                }
                err @ _ => {
                    eprintln!("I/O Error: {err}");
                    return Err(Error::from(e));
                }
            },
        }
    }

    fn send_frame(&mut self, frame: &Self::Frame) -> Result<usize, Self::Error> {
        let mut tx_buffer = [0; 1024];
        let n = encoder::encode(frame, tx_buffer.as_mut_slice())?;
        println!("Sending Frame payload: {:X?}", &tx_buffer[0..n]);
        let m = self.reader.get_mut().write(&tx_buffer[0..n])?;
        Ok(m)
    }
}

/// UsbConnection è il connettore che permette di eseguire un collegamento con
/// una radio Icom mediante una porta USB.
#[derive(Debug, Default)]
pub struct UsbConnection(Option<String>);

impl UsbConnection {
    /// `port` permette di specificare un `endpoint` specifico. In assenza di
    /// tale valore, `UsbConnection` eseguirà una ricerca di una porta USB che
    /// abbia una connessione con il modello di radio voluto. La ricerca avviene
    /// nell'implementazione di `Connector` per `UsbConnection`.
    pub fn port(endpoint: &str) -> Self {
        UsbConnection(Some(endpoint.into()))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    /// Nessuna porta USB corrisponde al modello
    #[error("porta del modello non trovata")]
    PortNotFound,

    /// Errore nel dialogo con la porta seriale.
    #[error("errore della porta seriale: {0}")]
    Serial(#[from] serialport::Error),
}

impl<M: Model> Connector<M> for UsbConnection {
    type Driver = UsbPort;

    type Error = ConnectError;

    fn connect(self) -> Result<Self::Driver, Self::Error> {
        let endpoint = self
            .0
            .unwrap_or(find_port::<M>(PORT_PREFIXES)?.ok_or(ConnectError::PortNotFound)?);
        let port = serialport::new(&endpoint, 115200).open()?;
        println!("Port: {:?}", port.name());
        Ok(UsbPort {
            reader: BufReader::new(port),
            rx_buffer: vec![0u8; Self::Driver::BUFSIZE],
        })
    }
}

// Estrae il numero finale dal nome della porta. Ad esempio per
// `cu.usbmodem11201` viene restituito 11201.
// Per le porte senza numero finale la funzione ritorna u64::MAX.
fn port_number(name: &str) -> u64 {
    let start = name
        .rfind(|c: char| !c.is_ascii_digit())
        .map_or(0, |i| i + 1);
    name[start..].parse().unwrap_or(u64::MAX)
}

// Cerca la porta USB del modello `M`: tra quelle elencate da
// `serialport::available_ports()` sceglie quella con:
//  * product == Model::Name
//  * port name con numerazione inferiore. Ad esempio:
//    `cu.usbmodem11201` < `cu.usbmodem11203` oppure
//    `ttyACM2` < `ttyACM10`
fn find_port<M: Model>(prefixes: &[&str]) -> Result<Option<String>, serialport::Error> {
    Ok(serialport::available_ports()?
        .into_iter()
        .filter_map(|port_info| match port_info.port_type {
            SerialPortType::UsbPort(usb_port)
                if usb_port.product.as_deref() == Some(M::Name)
                    && prefixes.iter().any(|p| port_info.port_name.starts_with(p)) =>
            {
                Some(port_info.port_name)
            }
            _ => None,
        })
        .min_by_key(|name| port_number(name)))
}
