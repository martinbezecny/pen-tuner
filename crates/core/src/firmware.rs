//! Builds a changed firmware file from Albi's original file.

use crate::{
    Error, Pen, Result, Settings, TapLock,
    settings::{MAX_LOCK_SECONDS, MAX_LOUDNESS},
    taplock,
};
use sha2::{Digest, Sha256};
use std::ops::Range;

const HEADER_SUM: usize = 0xB0;
const PRAM_CHECKSUM: Range<usize> = 0x116..0x118;
const CODE_BASE: u32 = 0x40_0000;
/// The pen erases and writes its own storage sector here.
const PEN_STORAGE: u32 = 0x43_F800;

const COLUMNS: usize = 16;
const NOTHING: u8 = 0xFF;
const REPEAT: u8 = 0x81;
const TURN_OFF: u8 = 0x20;
const PAIR_BLUETOOTH: u8 = 0xE6;
/// In this column (quiz), `PAIR_BLUETOOTH` means "leave the quiz".
const QUIZ_COLUMN: usize = 5;

const SET_REMINDER: usize = 2;
const SET_LOUDNESS: usize = 7;
const SET_LOUDNESS_MASK: usize = 8;
/// Longer than the automatic turn-off, so the reminder never occurs. Bit 15 must stay 0.
const REMINDER_NEVER: u16 = 0x7FFF;

const GOODBYE_SOUND: usize = 1;
const REMINDER_SOUND: usize = 15;

const QUIZ_CODES: Range<u16> = 0x1000..0x199A;
/// The original code uses this command for "no dot code": it does nothing.
const ICON_NOTHING: u16 = 0x12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub range: Range<usize>,
    pub what: &'static str,
}

#[derive(Debug, Clone)]
pub struct Image {
    pub bytes: Vec<u8>,
    pub changes: Vec<Change>,
}

pub fn check_original(pen: &Pen, bytes: &[u8]) -> Result<()> {
    let hash = sha256(bytes);
    if bytes.len() == pen.size && hash == pen.sha256 {
        Ok(())
    } else {
        Err(Error::UnknownFirmware(hash))
    }
}

pub fn build(pen: &Pen, original: &[u8], settings: &Settings) -> Result<Image> {
    check_original(pen, original)?;
    let mut p = Patch::new(original);

    let locked = settings.loudness_locked;
    if settings.plus_off || locked {
        p.button(pen, pen.buttons.plus, "plus button", |_, _| true);
    }
    if settings.minus_off || locked {
        p.button(pen, pen.buttons.minus, "minus button", |_, _| true);
    }
    if settings.repeat_off {
        p.button(pen, pen.buttons.repeat, "repeat button", |_, old| {
            old == REPEAT
        });
    }
    if settings.bluetooth_off {
        p.button(pen, pen.buttons.repeat, "Bluetooth pairing", |at, old| {
            old == PAIR_BLUETOOTH && at != COLUMNS + QUIZ_COLUMN
        });
    }
    if settings.music_off {
        p.button(pen, pen.buttons.power, "music button", |at, _| at < COLUMNS);
    }
    if settings.power_off_blocked {
        p.button(pen, pen.buttons.power, "turn-off button", |_, old| {
            old == TURN_OFF
        });
    }

    let set = pen.file.settings;
    if let Some(level) = settings.loudness {
        if level > MAX_LOUDNESS {
            return Err(Error::Range("loudness"));
        }
        p.write(set + SET_LOUDNESS, &[level], "start loudness");
    }
    if locked {
        let level = p.bytes[set + SET_LOUDNESS];
        let mask = 1u16 << level;
        p.write(
            set + SET_LOUDNESS_MASK,
            &mask.to_le_bytes(),
            "permitted loudness",
        );
    }
    if settings.reminder_off {
        p.write(
            set + SET_REMINDER,
            &REMINDER_NEVER.to_le_bytes(),
            "idle reminder",
        );
        p.no_sound(pen, REMINDER_SOUND, "idle reminder");
    }
    if settings.goodbye_off {
        p.no_sound(pen, GOODBYE_SOUND, "goodbye sound");
    }
    if settings.quizzes_off {
        p.quizzes_off(pen);
    }
    if let Some(lock) = settings.tap_lock {
        p.tap_lock(pen, lock)?;
    }
    p.finish(pen)
}

struct Patch<'a> {
    original: &'a [u8],
    bytes: Vec<u8>,
    changes: Vec<Change>,
}

impl<'a> Patch<'a> {
    fn new(original: &'a [u8]) -> Self {
        Self {
            original,
            bytes: original.to_vec(),
            changes: Vec::new(),
        }
    }

    fn write(&mut self, at: usize, new: &[u8], what: &'static str) {
        let range = at..at + new.len();
        self.bytes[range.clone()].copy_from_slice(new);
        self.changes.push(Change { range, what });
    }

    /// The pen skips an entry with this value.
    fn no_sound(&mut self, pen: &Pen, number: usize, what: &'static str) {
        let at = pen.file.system_sounds + number * 8;
        self.write(at, &[0xFF; 8], what);
    }

    /// Sets the selected entries of one button row to "nothing". `select` gets the position in
    /// the row (16 columns for a short press, then 16 for a long press) and the old command.
    fn button(
        &mut self,
        pen: &Pen,
        row: usize,
        what: &'static str,
        select: impl Fn(usize, u8) -> bool,
    ) {
        let start = pen.file.button_table + row * 2 * COLUMNS;
        for at in 0..2 * COLUMNS {
            let old = self.bytes[start + at];
            if old != NOTHING && select(at, old) {
                self.write(start + at, &[NOTHING], what);
            }
        }
    }

    fn quizzes_off(&mut self, pen: &Pen) {
        for dot_code in 0..=0xFFFFusize {
            let at = pen.file.icon_table + 2 * dot_code;
            let key = self.bytes[pen.file.icon_key + dot_code];
            let stored = [self.bytes[at], self.bytes[at + 1]];
            let command = u16::from_le_bytes(stored.map(|b| scramble(b, key)));
            if QUIZ_CODES.contains(&command) {
                let new = ICON_NOTHING.to_le_bytes().map(|b| scramble(b, key));
                self.write(at, &new, "quiz icons");
            }
        }
    }

    fn tap_lock(&mut self, pen: &Pen, lock: TapLock) -> Result<()> {
        if let TapLock::Seconds(s) = lock
            && !(1..=MAX_LOCK_SECONDS).contains(&s)
        {
            return Err(Error::Range("seconds until the next tap"));
        }
        let map = &pen.code;
        let code = taplock::assemble(map, lock);
        let end = map.new_code + code.words.len() as u32;
        if end > PEN_STORAGE {
            return Err(Error::Check("the new code reaches the storage of the pen"));
        }

        let start = file_offset(map.new_code);
        let space = start..file_offset(end);
        if !words(&self.bytes[space.clone()]).all(|w| w == 0 || w == 0xFFFF) {
            return Err(Error::UnexpectedContent(space.start));
        }
        self.write(start, &to_bytes(&code.words), "tap lock code");

        for (call, old, new) in [
            (map.idle_call, map.sequence_flags, code.idle_entry),
            (map.tap_call, map.tap_function, code.tap_entry),
        ] {
            let at = file_offset(call);
            if !words(&self.bytes[at..at + 4]).eq(taplock::call_words(old)) {
                return Err(Error::UnexpectedContent(at));
            }
            self.write(at, &to_bytes(&taplock::call_words(new)), "tap lock call");
        }
        Ok(())
    }

    fn finish(mut self, pen: &Pen) -> Result<Image> {
        let sum = header_sum(&self.bytes);
        self.write(HEADER_SUM, &sum.to_le_bytes(), "header sum");

        let mut planned = vec![false; self.bytes.len()];
        for change in &self.changes {
            planned[change.range.clone()].fill(true);
        }
        let differs = |i: usize| self.bytes[i] != self.original[i];
        if (0..self.bytes.len()).any(|i| differs(i) && !planned[i]) {
            return Err(Error::Check("a byte outside the plan changed"));
        }
        let pram = file_offset(pen.code.pram_start)..file_offset(pen.code.pram_end);
        if pram.chain(PRAM_CHECKSUM).any(differs) {
            return Err(Error::Check("the protected start code changed"));
        }
        Ok(Image {
            bytes: self.bytes,
            changes: self.changes,
        })
    }
}

/// The rule for each byte of the icon table. It is its own inverse, apart from the values that
/// the firmware stores unchanged.
fn scramble(byte: u8, key: u8) -> u8 {
    match byte ^ key {
        0 | 0xFF => byte,
        _ if byte == 0 || byte == 0xFF => byte,
        mixed => mixed,
    }
}

pub fn header_sum(bytes: &[u8]) -> u32 {
    let sum = |part: &[u8]| part.iter().map(|b| u32::from(*b)).sum::<u32>();
    sum(&bytes[..HEADER_SUM]) + sum(&bytes[HEADER_SUM + 4..])
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn file_offset(address: u32) -> usize {
    (address - CODE_BASE) as usize * 2
}

fn words(bytes: &[u8]) -> impl Iterator<Item = u16> {
    bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
}

fn to_bytes(words: &[u16]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_bytes_survive_a_round_trip() {
        for key in 0..=0xFF {
            for value in ICON_NOTHING.to_le_bytes() {
                assert_eq!(scramble(scramble(value, key), key), value, "key {key:#x}");
            }
        }
    }
}
