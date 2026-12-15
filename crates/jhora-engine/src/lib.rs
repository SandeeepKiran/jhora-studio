//! The calculation engine of Jhora Studio.
//!
//! Rules (see `AGENTS.md` §2 and §4):
//! - The truth is the output of Jagannatha Hora 8.0 (JHora). Each rule here is written from JHora's
//!   measured behaviour, never from JHora's code.
//! - This crate has no UI code and no Tauri code.
//! - A value that the engine cannot calculate is an error, never a guess.

pub mod ashtakavarga;
pub mod chart;
pub mod dasa;
pub mod delta_t;
pub mod ephemeris;
pub mod format;
pub mod lunar;
pub mod more_dasas;
pub mod panchanga;
pub mod rasi_strength;
pub mod report;
pub mod screens;
pub mod special;
pub mod sun;
pub mod time_lords;
pub mod zodiac;

use std::fmt;

pub use jhd;

/// An error, in words that the app can show to the user.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    /// The Swiss Ephemeris could not give a value.
    Ephemeris(String),
    /// The birth data cannot be used.
    Input(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ephemeris(reason) => write!(f, "The planet positions could not be calculated: {reason}"),
            Self::Input(reason) => write!(f, "The birth data cannot be used: {reason}"),
        }
    }
}

impl std::error::Error for EngineError {}
