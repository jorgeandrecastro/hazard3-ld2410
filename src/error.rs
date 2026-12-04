// Copyright (C) 2026 Jorge Andre Castro


//! Errors returned by the [`hazard3-embassy`](crate) driver.

/// Errors that can occur while communicating with the LD2410C.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ld2410Error {
    /// An UART read error occurred.
    UartError,

    /// The frame header was invalid; expected `0xF4 0xF3 0xF2 0xF1`.
    InvalidHeader,

    /// The frame footer was invalid; expected `0xF8 0xF7 0xF6 0xF5`.
    InvalidFooter,

    /// The received frame was incomplete or corrupted.
    IncompleteFrame,
}