//! Pen definitions. All addresses are data in `pens/*.toml`.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pen {
    pub id: String,
    pub generation: String,
    pub connector: String,
    pub version: String,
    pub url: String,
    pub size: usize,
    pub sha256: String,
    /// Loudness after the pen turns on, as Albi made it.
    pub start_loudness: u8,
    pub file: FileMap,
    pub buttons: ButtonRows,
    pub code: CodeMap,
}

/// Byte offsets in the firmware file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileMap {
    pub icon_key: usize,
    pub icon_table: usize,
    pub button_table: usize,
    pub settings: usize,
    pub system_sounds: usize,
}

/// Row of each button in the button table. The order differs between pens.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonRows {
    pub power: usize,
    pub plus: usize,
    pub minus: usize,
    pub repeat: usize,
}

/// Word addresses of code and memory.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeMap {
    pub pram_start: u32,
    pub pram_end: u32,
    pub new_code: u32,
    pub tap_call: u32,
    pub tap_function: u32,
    pub idle_call: u32,
    pub sequence_flags: u32,
    pub is_playing: u32,
    pub book_pointer: u16,
    pub repeat_flag: u16,
    pub clock: u16,
    pub unused_word: u16,
}

pub fn all() -> Vec<Pen> {
    [
        include_str!("../pens/pen-2.0.toml"),
        include_str!("../pens/pen-1.0.toml"),
    ]
    .iter()
    .map(|text| toml::from_str(text).expect("the built-in pen definitions are valid"))
    .collect()
}

pub fn by_id(id: &str) -> Option<Pen> {
    all().into_iter().find(|pen| pen.id == id)
}
