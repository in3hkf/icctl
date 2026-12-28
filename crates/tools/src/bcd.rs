//! Un byte BCD packed: due cifre decimali (0x00..=0x99 ↔ 0..=99).

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("byte BCD non valido: 0x{0:02X}")]
pub struct BcdError(pub u8);

/// Invariante: entrambi i nibble sono <= 9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bcd(u8);

impl Bcd {
    /// Da valore 0..=99. Per v >= 100 restituisce None.
    pub fn new(v: u8) -> Option<Self> {
        (v < 100).then(|| Bcd(((v / 10) << 4) | (v % 10)))
    }

    /// Restituisce (decine, unità).
    pub const fn digits(self) -> (u8, u8) {
        (self.0 >> 4, self.0 & 0x0F)
    }

    /// Da valore 0..=99.
    ///
    /// # Attenzione genera un panic se `v >= 100`.
    pub const fn from_valid(v: u8) -> Self {
        assert!(v < 100, "valore BCD fuori range");
        Bcd(((v / 10) << 4) | (v % 10))
    }

    /// Da valore qualsiasi, tenendo solo le ultime due cifre.
    /// Totale: comodo in `encode`, dove si lavora con `% 100`.
    pub fn from_value(v: u64) -> Self {
        let d = (v % 100) as u8;
        Bcd(((d / 10) << 4) | (d % 10))
    }

    /// Dal byte grezzo ricevuto dalla radio, validandolo.
    pub fn from_byte(b: u8) -> Result<Self, BcdError> {
        if (b >> 4) > 9 || (b & 0x0F) > 9 {
            Err(BcdError(b))
        } else {
            Ok(Bcd(b))
        }
    }

    /// Valore 0..=99.
    pub fn value(self) -> u8 {
        (self.0 >> 4) * 10 + (self.0 & 0x0F)
    }

    /// Byte da mettere sul filo.
    pub fn byte(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for Bcd {
    type Error = BcdError;
    fn try_from(b: u8) -> Result<Self, BcdError> {
        Bcd::from_byte(b)
    }
}

pub trait BcdSliceExt {
    fn bytes(&self) -> impl Iterator<Item = u8> + '_;
}

impl BcdSliceExt for [Bcd] {
    fn bytes(&self) -> impl Iterator<Item = u8> + '_ {
        self.iter().map(|b| b.0)
    }
}

/// Compone un valore da cifre BCD, dalla più significativa alla meno.
pub fn compose(digits: impl IntoIterator<Item = Bcd>) -> u64 {
    digits
        .into_iter()
        .fold(0, |acc, b| acc * 100 + u64::from(b.value()))
}

/// Scompone `v` in `n` byte BCD, dal meno significativo al più.
pub fn decompose(v: u64, n: u32) -> impl Iterator<Item = Bcd> {
    (0..n).map(move |i| Bcd::from_value(v / 100u64.pow(i)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scorciatoia: Bcd da valore 0..=99.
    fn bcd(v: u8) -> Bcd {
        Bcd::new(v).unwrap()
    }

    fn decomposed(v: u64, n: u32) -> Vec<u8> {
        decompose(v, n).map(Bcd::byte).collect()
    }

    // ---------- Bcd::new ----------

    #[test]
    fn new_encodes_known_values() {
        assert_eq!(bcd(0).byte(), 0x00);
        assert_eq!(bcd(9).byte(), 0x09);
        assert_eq!(bcd(10).byte(), 0x10);
        assert_eq!(bcd(45).byte(), 0x45);
        assert_eq!(bcd(99).byte(), 0x99);
    }

    #[test]
    fn new_rejects_values_over_99() {
        assert_eq!(Bcd::new(100), None);
        assert_eq!(Bcd::new(255), None);
    }

    // ---------- Bcd::from_value ----------

    #[test]
    fn from_value_keeps_last_two_digits() {
        assert_eq!(Bcd::from_value(0), bcd(0));
        assert_eq!(Bcd::from_value(99), bcd(99));
        assert_eq!(Bcd::from_value(100), bcd(0));
        assert_eq!(Bcd::from_value(145), bcd(45));
        assert_eq!(Bcd::from_value(145_575_000), bcd(0));
        // u64::MAX = 18446744073709551615
        assert_eq!(Bcd::from_value(u64::MAX), bcd(15));
    }

    #[test]
    fn from_value_agrees_with_new_on_valid_range() {
        for v in 0..=99u8 {
            assert_eq!(Bcd::from_value(u64::from(v)), bcd(v));
        }
    }

    // ---------- Bcd::from_byte / TryFrom ----------

    #[test]
    fn from_byte_accepts_valid_and_rejects_invalid_exhaustively() {
        let mut valid_count = 0;
        for raw in 0..=255u8 {
            let valid = (raw >> 4) <= 9 && (raw & 0x0F) <= 9;
            match Bcd::from_byte(raw) {
                Ok(b) => {
                    assert!(valid, "0x{raw:02X} non dovrebbe essere valido");
                    assert_eq!(b.byte(), raw);
                    valid_count += 1;
                }
                Err(e) => {
                    assert!(!valid, "0x{raw:02X} dovrebbe essere valido");
                    assert_eq!(e, BcdError(raw));
                }
            }
        }
        assert_eq!(valid_count, 100);
    }

    #[test]
    fn from_byte_rejects_each_nibble_separately() {
        assert_eq!(Bcd::from_byte(0xA0), Err(BcdError(0xA0))); // nibble alto
        assert_eq!(Bcd::from_byte(0x0A), Err(BcdError(0x0A))); // nibble basso
        assert_eq!(Bcd::from_byte(0x9A), Err(BcdError(0x9A)));
        assert_eq!(Bcd::from_byte(0xFF), Err(BcdError(0xFF)));
    }

    #[test]
    fn try_from_matches_from_byte() {
        assert_eq!(Bcd::try_from(0x45u8), Ok(bcd(45)));
        assert_eq!(Bcd::try_from(0xB3u8), Err(BcdError(0xB3)));
    }

    #[test]
    fn error_message_shows_the_byte() {
        assert_eq!(BcdError(0xA0).to_string(), "byte BCD non valido: 0xA0");
    }

    // ---------- value / byte ----------

    #[test]
    fn value_and_byte_round_trip() {
        for v in 0..=99u8 {
            let b = bcd(v);
            assert_eq!(b.value(), v);
            assert_eq!(Bcd::from_byte(b.byte()), Ok(b));
        }
    }

    // ---------- compose ----------

    #[test]
    fn compose_empty_is_zero() {
        assert_eq!(compose(std::iter::empty()), 0);
    }

    #[test]
    fn compose_single_digit_pair() {
        assert_eq!(compose([bcd(45)]), 45);
    }

    #[test]
    fn compose_is_most_significant_first() {
        assert_eq!(compose([bcd(12), bcd(34)]), 1234);
        assert_eq!(compose([bcd(34), bcd(12)]), 3412);
    }

    #[test]
    fn compose_ignores_leading_zero_bytes() {
        assert_eq!(compose([bcd(0), bcd(0), bcd(50)]), 50);
    }

    #[test]
    fn compose_frequency_little_endian() {
        // Payload CI-V: 00 50 57 45 01 (LE) = 145.575.000 Hz
        let raw = [0x00u8, 0x50, 0x57, 0x45, 0x01];
        let digits = raw.iter().map(|&b| Bcd::from_byte(b).unwrap());
        let le: Vec<Bcd> = digits.collect();
        assert_eq!(compose(le.into_iter().rev()), 145_575_000);
    }

    #[test]
    fn compose_non_palindromic_offset_little_endian() {
        // 3 byte LE: 00 00 50 -> 50 00 00 = 500_000 (non è lo stesso in BE)
        let le = [bcd(0), bcd(0), bcd(50)];
        assert_eq!(compose(le.into_iter().rev()), 500_000);
        assert_eq!(compose(le), 50); // letto come BE darebbe un altro valore
    }

    #[test]
    fn compose_max_nine_bytes_does_not_overflow() {
        let digits = [bcd(99); 9];
        assert_eq!(compose(digits), 999_999_999_999_999_999);
    }

    // ---------- decompose ----------

    #[test]
    fn decompose_is_least_significant_first() {
        assert_eq!(decomposed(1234, 2), vec![0x34, 0x12]);
    }

    #[test]
    fn decompose_frequency_little_endian() {
        assert_eq!(
            decomposed(145_575_000, 5),
            vec![0x00, 0x50, 0x57, 0x45, 0x01]
        );
    }

    #[test]
    fn decompose_pads_with_zeros() {
        assert_eq!(decomposed(0, 5), vec![0x00; 5]);
        assert_eq!(decomposed(7, 3), vec![0x07, 0x00, 0x00]);
    }

    #[test]
    fn decompose_zero_bytes_is_empty() {
        assert_eq!(decompose(12345, 0).count(), 0);
    }

    #[test]
    fn decompose_truncates_excess_digits() {
        // Comportamento documentato: le cifre in eccesso vengono scartate.
        assert_eq!(decomposed(12345, 2), vec![0x45, 0x23]);
    }

    #[test]
    fn decompose_yields_exactly_n_items() {
        assert_eq!(decompose(145_575_000, 5).count(), 5);
        assert_eq!(decompose(1, 9).count(), 9);
    }

    // ---------- round trip ----------

    #[test]
    fn round_trip_little_endian() {
        for &(v, n) in &[
            (0u64, 1u32),
            (5, 1),
            (99, 1),
            (100, 2),
            (600_000 / 100, 3),
            (145_575_000, 5),
            (7_300_000_000, 5),
            (9_999_999_999, 5),
            (999_999_999_999_999_999, 9),
        ] {
            let le: Vec<Bcd> = decompose(v, n).collect();
            assert_eq!(compose(le.into_iter().rev()), v, "v={v}, n={n}");
        }
    }

    #[test]
    fn round_trip_big_endian() {
        for &(v, n) in &[(0u64, 2u32), (1234, 2), (9999, 2), (42, 4)] {
            let mut be: Vec<Bcd> = decompose(v, n).collect();
            be.reverse();
            assert_eq!(compose(be), v, "v={v}, n={n}");
        }
    }

    #[test]
    fn round_trip_through_raw_bytes() {
        // Dal filo al valore e ritorno, passando per la validazione.
        let raw = [0x00u8, 0x50, 0x57, 0x45, 0x01];
        let digits: Vec<Bcd> = raw.iter().map(|&b| Bcd::from_byte(b).unwrap()).collect();
        let v = compose(digits.into_iter().rev());
        assert_eq!(decomposed(v, 5), raw);
    }
}
