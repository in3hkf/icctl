//! # icctl
//!
//! Controllo di radio Icom tramite il protocollo CI-V.
//!
//! `icctl` è un workspace Rust per dialogare con le radio Icom, sviluppato
//! principalmente attorno all'IC-705 collegato via USB.
//!
//!
//! ## I crate
//!
//! | Crate | Contenuto |
//! |-------|-----------|
//! | [`ci-v-link`](https://docs.rs/ci-v-link) | Livello di collegamento `no_std`: frame e trait per parlare con la radio |
//! | [`ci-v`](https://docs.rs/ci-v) | Livello superiore: comandi CI-V e relative risposte |
//! | [`ci-v-derive`](https://docs.rs/ci-v-derive) | Macro derive per definire i comandi |
//! | [`icctl-drivers`](https://docs.rs/icctl-drivers) | Driver di comunicazione, per esempio via USB |
//! | [`ic-705`](https://docs.rs/ic-705) | Supporto specifico per l'IC-705 |
//! | [`icctl-models`](https://docs.rs/icctl-models) | Raccolta dei comandi comuni a tutti i modelli di radio Icom |
//! | [`icctl-tools`](https://docs.rs/icctl-tools) | Funzioni di utilità condivise |
//! | [`icctl-cli`](https://crates.io/crates/icctl-cli) | Strumento a riga di comando |
//!
//! ## Architettura
//!
//! La parte che si occupa del collegamento con la radio è separata da quella
//! che interpreta i comandi. `ci-v-link` è `no_std`, con l'obiettivo di poterlo
//! usare anche su un microcontrollore; il livello dei comandi è pensato per
//! girare su un PC.
//!
//! ## Installazione dello strumento a riga di comando
//!
//! ```sh
//! cargo install icctl-cli
//! ```
//!
//! Il comando installato si chiama `icctl`.
//!
//! ## Piattaforme
//!
//! La ricerca automatica della porta USB è prevista per macOS e Linux, ed è
//! stata provata solo su macOS. Windows al momento non è supportato.
//!
//! ## Stato del progetto
//!
//! Il lavoro è ancora in corso e l'API può cambiare. Il progetto è nato per uso
//! personale e la manutenzione è garantita solo nei limiti del possibile:
//! sei comunque libero di usarlo, se risponde alle tue esigenze.
