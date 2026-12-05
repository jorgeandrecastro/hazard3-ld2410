# hazard3-ld2410

[![Crates.io](https://img.shields.io/crates/v/hazard3-ld2410.svg)](https://crates.io/crates/hazard3-ld2410)
[![Docs.rs](https://docs.rs/hazard3-ld2410/badge.svg)](https://docs.rs/hazard3-ld2410)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Platform: RP2040/RP2350](https://img.shields.io/badge/Platform-RP2040%20%7C%20RP2350-orange.svg)](https://www.raspberrypi.com/)

An asynchronous `no_std` Rust driver for the Hi-Link **LD2410C** 24 GHz millimeter-wave human presence radar. It supports both the Hazard 3 and upstream Embassy RP HALs on supported RP2040 and RP2350 targets.

## Features

- Fully asynchronous API using `async`/`await`
- `no_std` and allocation-free operation
- Automatic LD2410C frame-header synchronization
- Corrupt-frame and desynchronization recovery
- Optional `defmt` logging support
- RP2040 and RP2350-A/RP2350-B support
- Hazard 3 HAL and upstream Embassy RP HAL backend selection

## Hardware

| Parameter | Specification |
| :--- | :--- |
| Interface | UART |
| Baud rate | 256,000 baud |
| Supply voltage | 5 V |
| Logic level | 3.3 V |
| Radar frequency | 24 GHz FMCW |
| Maximum detection range | Approximately 6 m |
| Output frame rate | Approximately 10 Hz |

### UART0 wiring

| LD2410C | RP2040/RP2350 |
| :--- | :--- |
| TX | GP1 (UART0 RX) |
| RX | GP0 (UART0 TX) |
| VCC | VBUS, 5 V |
| GND | Ground |

## Installation

Add the library to your application:

```toml
[dependencies]
hazard3-ld2410 = "0.2.0"
```

The default configuration uses the Hazard 3 backend on RP2350A. Select exactly one HAL backend and target:

```toml
[dependencies.hazard3-ld2410]
version = "0.2.0"
default-features = false
features = ["hal-hazard3", "rp235xa"]
```

For the upstream Embassy HAL on RP2350A, select:

```toml
[dependencies.hazard3-ld2410]
version = "0.2.0"
default-features = false
features = ["hal-upstream", "rp235xa"]
```

For Embassy on RP2040, use `features = ["hal-upstream", "rp2040"]`. The Hazard 3 backend supports RP235x only. The driver accepts the UART receive type from either HAL through `embedded-io-async`.

### Available features

| Feature | Purpose |
| :--- | :--- |
| `rp2040` | RP2040 target |
| `rp235xa` | RP2350A target |
| `rp235xb` | RP2350B target |
| `rp235x` | Alias for `rp235xa` |
| `hal-hazard3` | Hazard 3 `hazard3-rp` backend |
| `hal-upstream` | Upstream `embassy-rp` backend |
| `defmt` | `defmt` logging support |

## Usage

Configure the UART for 256,000 baud using the selected HAL and pass its receive half (`rx`) to the driver:

```rust
use hazard3_ld2410::{Ld2410, TargetState};
let mut radar = Ld2410::new(rx);

loop {
    match radar.read_presence().await {
        Ok(data) => match data.target_state {
            Some(TargetState::Moving) => { /* moving target */ }
            Some(TargetState::Static) => { /* stationary target */ }
            Some(TargetState::Combined) => { /* both target types */ }
            _ => { /* no presence */ }
        },
        Err(_) => { /* handle or retry after a UART error */ }
    }
}
```

## Development

Install the targets you intend to check, then run:

```sh
cargo fmt --check
cargo test --no-default-features
cargo check --target riscv32imac-unknown-none-elf --no-default-features --features hal-hazard3,rp235xa
cargo check --target thumbv8m.main-none-eabihf --no-default-features --features hal-upstream,rp235xa
cargo check --target thumbv6m-none-eabi --no-default-features --features hal-upstream,rp2040
```

## License

Licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.

## Author

Jorge Andre Castro
