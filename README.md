# hazard3-embassy

[![Crates.io](https://img.shields.io/crates/v/hazard3-embassy.svg)](https://crates.io/crates/hazard3-embassy)
[![Docs.rs](https://docs.rs/hazard3-embassy/badge.svg)](https://docs.rs/hazard3-embassy)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Platform: RP2040/RP2350](https://img.shields.io/badge/Platform-RP2040%20%7C%20RP2350-orange.svg)](https://www.raspberrypi.com/)

An asynchronous `no_std` Rust driver for the Hi-Link **LD2410C** 24 GHz millimeter-wave human presence radar. The library supports the Embassy async ecosystem and provides optional backends for the RP2040 and RP2350 families.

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
hazard3-embassy = "0.2.0"
```

The default configuration uses the Hazard 3 RP2350A backend. To select a different target or HAL backend explicitly:

```toml
[dependencies.hazard3-embassy]
version = "0.2.0"
default-features = false
features = ["hal-hazard3", "rp235xa"]
```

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

Configure the UART for 256,000 baud, then read decoded presence data:

```rust
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::peripherals::UART0;
use embassy_rp::uart::{
    BufferedInterruptHandler, BufferedUart, Config as UartConfig,
};
use hazard3_embassy::{Ld2410, TargetState};
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
    UART0_IRQ => BufferedInterruptHandler<UART0>;
});

static TX_BUF: StaticCell<[u8; 16]> = StaticCell::new();
static RX_BUF: StaticCell<[u8; 256]> = StaticCell::new();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    let mut uart_config = UartConfig::default();
    uart_config.baudrate = 256_000;

    let uart = BufferedUart::new(
        p.UART0,
        p.PIN_0,
        p.PIN_1,
        Irqs,
        TX_BUF.init([0u8; 16]),
        RX_BUF.init([0u8; 256]),
        uart_config,
    );
    let (_tx, rx) = uart.split();
    let mut radar = Ld2410::new(rx);

    loop {
        match radar.read_presence().await {
            Ok(data) => match data.target_state {
                Some(TargetState::Moving) => {
                    // Active movement detected
                }
                Some(TargetState::Static) => {
                    // A stationary person or micro-movement detected
                }
                Some(TargetState::Combined) => {
                    // Moving and stationary targets detected
                }
                _ => {
                    // No presence detected
                }
            },
            Err(_) => {
                // The UART read failed; handle or retry as appropriate
            }
        }
    }
}
```

## License

Licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.

## Author

Jorge Andre Castro
