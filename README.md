<img src="https://raw.githubusercontent.com/in3hkf/icctl/main/assets/logo.svg" alt="icctl" width="396">
    
<br>
    
[![Crates.io](https://img.shields.io/crates/v/icctl.svg)](https://crates.io/crates/icctl)
[![Docs.rs](https://docs.rs/icctl/badge.svg)](https://docs.rs/icctl)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-BSD%203--Clause-blue.svg)](LICENSE)

Icom radio control using the CI-V protocol.

> **Scope note** — I built this crate for use in my own projects. 
> It isn't meant to become a widely adopted library, so maintenance is on a
> best-effort basis. That said, you're welcome to use it if it fits your needs.

`icctl` is a Rust workspace for talking to Icom radios. I'm developing it mainly
around my IC-705, connected over USB. The low-level link layer is `no_std`, with
the aim of making it usable on a microcontroller too, while the higher-level
layer, with commands and responses, is meant to run on a PC. Automatic USB port
detection covers macOS and Linux, although I've only tested it on macOS.

It's still a work in progress, so expect the API to change.
