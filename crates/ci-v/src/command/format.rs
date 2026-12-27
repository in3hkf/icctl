use thiserror::Error;
use tools::bcd::{Bcd, BcdError};

use crate::Bytes;

/// `Format` permette di eseguire la codifica di `command formats` in `Bytes`
/// con i singoli byte codificati in BCD e la decodifica dal `Reader` nel tipo
/// che implementa questo trait.
pub trait Format: Sized {
    /// Errore di decodifica; deve poter nascere da un errore di lettura.
    type Error: std::error::Error;
    // type Error: std::error::Error + From<ReadError>;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Self::Error>;
    fn encode(&self) -> Bytes;
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReadError {
    #[error("dati troncati: servono {needed} byte, ne restano {left}")]
    Truncated { needed: usize, left: usize },
    #[error("{0} byte in eccesso dopo la fine dei dati")]
    TrailingBytes(usize),
    #[error("i byte letti non corrispondono a quelli attesi")]
    Mismatch,
    #[error("testo non ASCII")]
    NotAscii,
    #[error(transparent)]
    Bcd(#[from] BcdError),
}

/// Lettore di `&[u8]`: permette di scomporre uno stream di byte in uno o più
/// `command formats`.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    buf: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf }
    }

    pub fn remaining(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Prossimo byte, senza consumarlo.
    pub fn peek(&self) -> Option<u8> {
        self.buf.first().copied()
    }

    /// Consuma `n` byte e li restituisce agganciati al buffer originale.
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], ReadError> {
        if self.buf.len() < n {
            return Err(ReadError::Truncated {
                needed: n,
                left: self.buf.len(),
            });
        }
        let (head, tail) = self.buf.split_at(n);
        self.buf = tail;
        Ok(head)
    }

    pub fn u8(&mut self) -> Result<u8, ReadError> {
        Ok(self.bytes(1)?[0])
    }

    /// Un byte BCD validato.
    pub fn bcd(&mut self) -> Result<Bcd, ReadError> {
        Ok(Bcd::from_byte(self.u8()?)?)
    }

    /// `n` byte BCD validati, nell'ordine in cui arrivano.
    /// Se un byte non è BCD valido, il Reader non avanza: la lettura è atomica.
    pub fn bcd_slice(&mut self, n: usize) -> Result<Vec<Bcd>, ReadError> {
        let raw = self.peek_bytes(n)?;
        let digits = raw
            .iter()
            .map(|&b| Bcd::from_byte(b))
            .collect::<Result<Vec<_>, _>>()?;
        self.bytes(n)?; // consuma solo a validazione riuscita
        Ok(digits)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], ReadError> {
        let b = self.bytes(N)?;
        // `bytes` garantisce la lunghezza N.
        Ok(b.try_into().expect("lunghezza garantita da bytes()"))
    }

    /// Consuma e verifica un prefisso (ad esempio Cn/Sc).
    pub fn expect(&mut self, prefix: &[u8]) -> Result<(), ReadError> {
        if self.bytes(prefix.len())? == prefix {
            Ok(())
        } else {
            Err(ReadError::Mismatch)
        }
    }

    /// Consuma tutto il resto (campi a lunghezza variabile).
    pub fn rest(&mut self) -> &'a [u8] {
        core::mem::take(&mut self.buf)
    }

    /// Sotto-lettore sui prossimi `n` byte: utile per blocchi a lunghezza
    /// fissa, di cui poi puoi chiamare `finish()` per verificare che siano
    /// stati letti per intero.
    pub fn sub(&mut self, n: usize) -> Result<Reader<'a>, ReadError> {
        Ok(Reader::new(self.bytes(n)?))
    }

    /// Testo ASCII di `n` byte, senza copia.
    pub fn text(&mut self, n: usize) -> Result<&'a str, ReadError> {
        let b = self.bytes(n)?;
        if !b.is_ascii() {
            return Err(ReadError::NotAscii);
        }
        // ASCII è UTF-8 valido.
        core::str::from_utf8(b).map_err(|_| ReadError::NotAscii)
    }

    /// Legge un format del dominio; il tipo `T` decide come.
    pub fn read<T: Format>(&mut self) -> Result<T, T::Error> {
        T::decode(self)
    }

    /// Verifica che sia stato consumato tutto.
    pub fn finish(self) -> Result<(), ReadError> {
        if self.buf.is_empty() {
            Ok(())
        } else {
            Err(ReadError::TrailingBytes(self.buf.len()))
        }
    }

    /// Guarda i prossimi `n` byte senza consumarli.
    pub fn peek_bytes(&self, n: usize) -> Result<&'a [u8], ReadError> {
        self.buf.get(..n).ok_or(ReadError::Truncated {
            needed: n,
            left: self.buf.len(),
        })
    }
}
