// Copyright (C) 2026 Jorge Andre Castro


//! # hazard3-embassy
//!
//! An asynchronous `no_std` driver for the **LD2410C** 24 GHz FMCW human presence
//! radar, designed for the [Embassy](https://embassy.dev) ecosystem on RP2040
//! and RP2350 platforms.
//!
//! ## Features
//!
//! - Fully asynchronous API (`async`/`await`)
//! - Allocation-free operation (`no_std`, `no_alloc`)
//! - Automatic frame-header synchronization
//! - Optional `defmt` logging support
//! - RP2040, RP2350-A, and RP2350-B support
//!
//! ## LD2410C frame format
//!
//! ```text
//! Offset  Taille  Description
//! ------  ------  -----------
//! 0..4    4       Header  : F4 F3 F2 F1
//! 4..6    2       Length  : 0D 00 (13 bytes)
//! 6       1       Type    : 02
//! 7       1       Marker  : AA
//! 8       1       Target state (0=none, 1=moving, 2=static, 3=combined)
//! 9..11   2       Moving distance (cm, little-endian)
//! 11      1       Moving energy (0-100)
//! 12..14  2       Static distance (cm, little-endian)
//! 14      1       Static energy (0-100)
//! 15..17  2       Detection distance (cm, little-endian)
//! 17      1       Tail : 55
//! 18      1       Checksum
//! 19..23  4       Footer : F8 F7 F6 F5
//! ```
//!
//! ## Wiring
//!
//! ```text
//! LD2410C TX  →  Pico GP1 (RX)
//! LD2410C RX  →  Pico GP0 (TX)
//! LD2410C VCC →  Pico VBUS (5V)
//! LD2410C GND →  Pico GND
//! ```
//!
//! ## Usage example
//!
//! ```rust,no_run
//! use hazard3_rp::bind_interrupts;
//! use hazard3_rp::uart::{BufferedUart, BufferedInterruptHandler, Config as UartConfig};
//! use hazard3_rp::peripherals::UART0;
//! use hazard3_embassy::{Ld2410, TargetState};
//! use static_cell::StaticCell;
//!
//! bind_interrupts!(struct Irqs {
//!     UART0_IRQ => BufferedInterruptHandler<UART0>;
//! });
//!
//! static TX_BUF: StaticCell<[u8; 16]>  = StaticCell::new();
//! static RX_BUF: StaticCell<[u8; 256]> = StaticCell::new();
//!
//! # async fn example(p: hazard3_rp::Peripherals) {
//! let mut uart_config = UartConfig::default();
//! uart_config.baudrate = 256_000;
//!
//! let uart = BufferedUart::new(
//!     p.UART0,
//!     p.PIN_0,  // TX
//!     p.PIN_1,  // RX
//!     Irqs,
//!     TX_BUF.init([0u8; 16]),
//!     RX_BUF.init([0u8; 256]),
//!     uart_config,
//! );
//! let (_tx, rx) = uart.split();
//! let mut radar = Ld2410::new(rx);
//!
//! loop {
//!     match radar.read_presence().await {
//!         Ok(data) => {
//!             match data.target_state {
//!                 Some(TargetState::Moving)   => { /* moving target */ }
//!                 Some(TargetState::Static)   => { /* stationary target */ }
//!                 Some(TargetState::Combined) => { /* both target types */ }
//!                 _                           => { /* no presence */ }
//!             }
//!         }
//!         Err(_) => { /* UART error; retry */ }
//!     }
//! }
//! # }
//! ```

#![no_std]
#![forbid(unsafe_code)]

pub mod error;
use error::Ld2410Error;
use embedded_io_async::Read;

/// Detection state reported by the LD2410C radar.
///
/// The LD2410C distinguishes actively moving targets from stationary targets
/// detected through micro-movement, such as breathing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TargetState {
    /// No presence detected in the coverage area.
    None     = 0x00,
    /// An actively moving target was detected.
    Moving   = 0x01,
    /// A stationary target or micro-movement was detected.
    Static   = 0x02,
    /// Moving and stationary targets were detected simultaneously.
    Combined = 0x03,
}

/// Presence data decoded from an LD2410C frame.
///
/// All distances are expressed in centimeters.
/// Energy values range from 0 to 100.
#[derive(Debug, Default, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PresenceData {
    /// Current target state.
    pub target_state: Option<TargetState>,

    /// Moving-target distance in centimeters.
    pub moving_distance: u16,

    /// Moving-signal energy, from 0 to 100.
    pub moving_energy: u8,

    /// Stationary-target distance in centimeters.
    pub static_distance: u16,

    /// Stationary-signal energy, from 0 to 100.
    pub static_energy: u8,

    /// Overall detection distance calculated by the module, in centimeters.
    pub detection_distance: u16,
}

/// Asynchronous driver for the LD2410C human presence radar.
///
/// Uses an async UART receive type implementing [`Read`] to receive frames
/// without blocking the Embassy executor.
///
/// # Construction
///
/// Construct an instance with [`Ld2410::new`] using the receive channel from a
/// UART receive channel configured for **256,000 baud**.
pub struct Ld2410<R>
where
    R: Read,
{
    rx: R,
}

impl<R> Ld2410<R>
where
    R: Read,
{
    /// Creates a new LD2410C driver.
    ///
    /// # Parameters
    ///
    /// - `rx`: UART receive channel configured for 256,000 baud.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use embedded_io_async::Read;
    /// # use hazard3_embassy::Ld2410;
    /// # fn example<R: Read>(rx: R) {
    /// let mut radar = Ld2410::new(rx);
    /// # }
    /// ```
    pub fn new(rx: R) -> Self {
        Self { rx }
    }

    /// Reads and decodes the next valid presence frame.
    ///
    /// This method synchronizes automatically on the `F4 F3 F2 F1` header and
    /// silently retries corrupted frames. It returns an error only when the UART
    /// read fails.
    ///
    /// # Returns
    ///
    /// - `Ok(PresenceData)`: valid decoded frame.
    /// - `Err(Ld2410Error::UartError)`: UART read error.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use hazard3_embassy::{Ld2410, TargetState};
    /// # async fn example(mut radar: Ld2410) {
    /// match radar.read_presence().await {
    ///     Ok(data) => {
    ///         if data.target_state == Some(TargetState::Moving) {
    ///             // Moving presence detected
    ///         }
    ///     }
    ///     Err(_) => { /* UART error */ }
    /// }
    /// # }
    /// ```
    pub async fn read_presence(&mut self) -> Result<PresenceData, Ld2410Error> {
        let mut b = [0u8; 1];

        loop {
            // Synchronisation byte par byte sur le header F4 F3 F2 F1
            loop {
                self.rx.read_exact(&mut b).await.map_err(|_| Ld2410Error::UartError)?;
                if b[0] != 0xF4 { continue; }
                self.rx.read_exact(&mut b).await.map_err(|_| Ld2410Error::UartError)?;
                if b[0] != 0xF3 { continue; }
                self.rx.read_exact(&mut b).await.map_err(|_| Ld2410Error::UartError)?;
                if b[0] != 0xF2 { continue; }
                self.rx.read_exact(&mut b).await.map_err(|_| Ld2410Error::UartError)?;
                if b[0] == 0xF1 { break; }
            }

            // Lecture des 19 bytes de payload un par un
            let mut buf = [0u8; 19];
            for i in 0..19 {
                self.rx.read_exact(&mut b).await.map_err(|_| Ld2410Error::UartError)?;
                buf[i] = b[0];
            }

            // Validate the data marker (0xAA at payload offset 3)
            if buf[3] != 0xAA { continue; }

            // Validation du footer F8 F7 F6 F5 (offset 15..19)
            if &buf[15..19] != &[0xF8, 0xF7, 0xF6, 0xF5] { continue; }

            let state = match buf[4] {
                0x01 => Some(TargetState::Moving),
                0x02 => Some(TargetState::Static),
                0x03 => Some(TargetState::Combined),
                _    => None,
            };

            return Ok(PresenceData {
                target_state:       state,
                moving_distance:    u16::from_le_bytes([buf[5],  buf[6]]),
                moving_energy:      buf[7],
                static_distance:    u16::from_le_bytes([buf[8],  buf[9]]),
                static_energy:      buf[10],
                detection_distance: u16::from_le_bytes([buf[11], buf[12]]),
            });
        }
    }
}