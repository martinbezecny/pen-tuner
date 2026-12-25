//! What the parent can choose. `Settings::default()` is the pen as Albi made it.

use serde::{Deserialize, Serialize};

pub const MAX_LOUDNESS: u8 = 15;
/// The pen counts tenths of a second in 16 bits.
pub const MAX_LOCK_SECONDS: u16 = 6000;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub plus_off: bool,
    pub minus_off: bool,
    pub repeat_off: bool,
    /// Short press of the power button (MP3 music).
    pub music_off: bool,
    /// Long press of the power button. Automatic turn-off stays.
    pub power_off_blocked: bool,
    /// Long press of the repeat button (pen 2.0 only).
    pub bluetooth_off: bool,
    pub tap_lock: Option<TapLock>,
    pub quizzes_off: bool,
    /// Loudness after the pen turns on, 0 to 15. `None` keeps Albi's value.
    pub loudness: Option<u8>,
    /// Only the start loudness is permitted. Plus and minus then do nothing.
    pub loudness_locked: bool,
    pub goodbye_off: bool,
    pub reminder_off: bool,
}

/// Ignore a tap on another picture while a recording plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TapLock {
    #[serde(rename = "until-end")]
    UntilEnd,
    #[serde(rename = "seconds")]
    Seconds(u16),
}

impl Settings {
    /// A template for a settings file.
    pub fn example() -> Self {
        Self {
            plus_off: true,
            minus_off: true,
            music_off: true,
            tap_lock: Some(TapLock::Seconds(10)),
            ..Self::default()
        }
    }
}
