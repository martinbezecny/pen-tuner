//! New pen code for "one recording at a time" (Sonix S9KE, 16-bit words).
//!
//! Two existing calls are redirected:
//!
//! - `idle_call` runs in each pass of the main loop when no sound plays. The new code stores
//!   the clock when the sound sequence is finished too. The stored value is then the time at
//!   which the pen was last silent.
//! - `tap_call` hands each tap in a book to the original tap function. The new code ignores
//!   the tap while a recording plays, and calls the original function in all other cases.
//!
//! A tap always works for the Stop icon, the start icon of a book, quizzes, and the repeat
//! loop, because a parent must always be able to end a sound.

use crate::{TapLock, pens::CodeMap};

const STOP: u8 = 0x80;
const OPEN_BOOK: u8 = 0x10;
/// Tap function result "handled": the caller only forgets the tap.
const HANDLED: u8 = 0x01;

const TICKS_PER_SECOND: u16 = 10;

pub struct Code {
    pub words: Vec<u16>,
    pub idle_entry: u32,
    pub tap_entry: u32,
}

pub fn assemble(map: &CodeMap, lock: TapLock) -> Code {
    let mut a = Asm::default();

    let idle_entry = map.new_code;
    let idle_end = a.label();
    a.call(map.sequence_flags);
    a.test_r0();
    a.jump(Cond::NotZero, idle_end);
    a.copy_word(map.clock, map.unused_word);
    a.bind(idle_end);
    a.ret();

    let tap_entry = map.new_code + a.words.len() as u32;
    let accept = a.label();
    a.compare_r0(STOP);
    a.jump(Cond::Zero, accept);
    a.compare_r0(OPEN_BOOK);
    a.jump(Cond::Zero, accept);

    // Bit 3 of word 8 of the book data: a quiz is active.
    a.point_ix0(map.book_pointer);
    a.emit(0xE140); // X1 = RAM[Ix0]
    a.emit(0xDD08); // Y1 = 8
    a.emit(0xEA29); // R0 = X1 + Y1
    a.emit(0xE282); // Ix0 = R0
    a.emit(0xE240); // R0 = RAM[Ix0]
    a.emit(0xD808); // X0 = 8
    a.emit(0xCA82); // R0 = X0 AND R0
    a.test_r0();
    a.jump(Cond::NotZero, accept);

    a.point_ix0(map.repeat_flag);
    a.emit(0xE040); // X0 = RAM[Ix0]
    a.emit(0xE904); // X1 = X0 - 1
    a.jump(Cond::Zero, accept);

    let busy = a.label();
    a.call(map.is_playing);
    a.test_r0();
    a.jump(Cond::NotZero, busy);
    a.call(map.sequence_flags);
    a.test_r0();
    a.jump(Cond::Zero, accept);
    a.bind(busy);

    if let TapLock::Seconds(seconds) = lock {
        a.point_ix0(map.clock);
        a.emit(0xE040); // X0 = RAM[Ix0]
        a.point_ix0(map.unused_word);
        a.emit(0xE440); // Y0 = RAM[Ix0]
        a.emit(0xE810); // X0 = X0 - Y0
        a.load_y0(seconds * TICKS_PER_SECOND);
        a.emit(0xE910); // X1 = X0 - Y0
        a.jump(Cond::NoBorrow, accept);
    }
    a.emit(0xDA00 | u16::from(HANDLED)); // R0 = 1
    a.ret();

    // The command code is still on the stack, so the original function finds it there.
    a.bind(accept);
    a.copy_word(map.clock, map.unused_word);
    a.far(0xFE00, map.tap_function);

    Code {
        words: a.finish(),
        idle_entry,
        tap_entry,
    }
}

/// The two words of a far call.
pub fn call_words(target: u32) -> [u16; 2] {
    [0xFD00 | (target >> 16) as u16, target as u16]
}

#[derive(Clone, Copy)]
enum Cond {
    Zero = 0x9000,
    NotZero = 0x9100,
    /// Unsigned "greater or equal" after a subtraction.
    NoBorrow = 0x9800,
}

#[derive(Clone, Copy)]
struct Label(usize);

#[derive(Default)]
struct Asm {
    words: Vec<u16>,
    labels: Vec<Option<usize>>,
    jumps: Vec<(usize, Label)>,
}

impl Asm {
    fn emit(&mut self, word: u16) {
        self.words.push(word);
    }

    fn label(&mut self) -> Label {
        self.labels.push(None);
        Label(self.labels.len() - 1)
    }

    fn bind(&mut self, label: Label) {
        self.labels[label.0] = Some(self.words.len());
    }

    fn jump(&mut self, cond: Cond, to: Label) {
        self.jumps.push((self.words.len(), to));
        self.emit(cond as u16);
    }

    fn far(&mut self, opcode: u16, target: u32) {
        self.emit(opcode | (target >> 16) as u16);
        self.emit(target as u16);
    }

    fn call(&mut self, target: u32) {
        self.words.extend(call_words(target));
    }

    fn ret(&mut self) {
        self.emit(0xFF42);
    }

    fn point_ix0(&mut self, address: u16) {
        self.emit(0xC600 | (address >> 8));
        self.emit(0xD600 | (address & 0xFF));
    }

    fn load_y0(&mut self, value: u16) {
        self.emit(0xDC00 | (value & 0xFF));
        self.emit(0xC400 | (value >> 8));
    }

    fn compare_r0(&mut self, value: u8) {
        self.emit(0xDC00 | u16::from(value)); // Y0 = value
        self.emit(0xE950); // X1 = R0 - Y0
    }

    fn test_r0(&mut self) {
        self.emit(0xC9CA); // X1 = R0 OR R0
    }

    fn copy_word(&mut self, from: u16, to: u16) {
        self.point_ix0(from);
        self.emit(0xE040); // X0 = RAM[Ix0]
        self.point_ix0(to);
        self.emit(0xE000); // RAM[Ix0] = X0
    }

    fn finish(mut self) -> Vec<u16> {
        for (at, label) in &self.jumps {
            let target = self.labels[label.0].expect("each label is bound");
            let distance = target - at - 1;
            assert!(distance < 0x100, "jump is too long");
            self.words[*at] |= distance as u16;
        }
        self.words
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pens;
    use std::collections::HashMap;

    /// Runs the new code with the documented effect of each instruction it uses.
    struct Pen {
        map: CodeMap,
        code: Code,
        ram: HashMap<u16, u16>,
        playing: bool,
        sequence: u16,
    }

    const BOOK: u16 = 0x2000;

    #[derive(Debug, PartialEq)]
    enum Outcome {
        Returned(u16),
        OriginalTapFunction,
    }

    impl Pen {
        fn new(id: &str, lock: TapLock) -> Self {
            let map = pens::by_id(id).unwrap().code;
            let code = assemble(&map, lock);
            let ram = HashMap::from([(map.book_pointer, BOOK), (map.unused_word, 9)]);
            Self {
                map,
                code,
                ram,
                playing: false,
                sequence: 0,
            }
        }

        fn at(&mut self, clock: u16) -> &mut Self {
            self.ram.insert(self.map.clock, clock);
            self
        }

        fn read(&self, address: u16) -> u16 {
            self.ram.get(&address).copied().unwrap_or(0)
        }

        /// One pass of the main loop. The original code makes this call only without playback.
        fn main_loop(&mut self) {
            if !self.playing {
                let flags = self.sequence;
                assert_eq!(self.run(self.code.idle_entry, 0), Outcome::Returned(flags));
            }
        }

        fn tap(&mut self, command: u16) -> Outcome {
            self.run(self.code.tap_entry, command)
        }

        fn run(&mut self, entry: u32, command: u16) -> Outcome {
            let (mut x0, mut x1, mut y0, mut y1, mut ix0) = (0xDEADu16, 0xDEAD, 0xDEAD, 0, 0);
            let mut r0 = command;
            let (mut zero, mut no_borrow) = (false, false);
            let mut pc = (entry - self.map.new_code) as usize;
            for _ in 0..200 {
                let word = self.code.words[pc];
                pc += 1;
                let low = word & 0xFF;
                match word & 0xFF00 {
                    0xFD00 | 0xFE00 => {
                        let target = u32::from(low) << 16 | u32::from(self.code.words[pc]);
                        pc += 1;
                        if target == self.map.tap_function {
                            assert_eq!(word >> 8, 0xFE, "the stack must not change");
                            return Outcome::OriginalTapFunction;
                        }
                        assert_eq!(word >> 8, 0xFD);
                        r0 = match target {
                            t if t == self.map.is_playing => u16::from(self.playing),
                            t if t == self.map.sequence_flags => self.sequence,
                            t => panic!("unknown call {t:#x}"),
                        };
                        // The called functions do not keep these registers.
                        (x0, x1, y1, ix0) = (0xBAD0, 0xBAD1, 0xBAD2, 0xBAD3);
                    }
                    0xC600 => ix0 = low << 8 | (ix0 & 0xFF),
                    0xD600 => ix0 = (ix0 & 0xFF00) | low,
                    0xD800 => x0 = low,
                    0xDA00 => r0 = low,
                    0xDC00 => y0 = low,
                    0xC400 => y0 = low << 8 | (y0 & 0xFF),
                    0xDD00 => y1 = low,
                    0x9000 if zero => pc += low as usize,
                    0x9100 if !zero => pc += low as usize,
                    0x9800 if no_borrow => pc += low as usize,
                    0x9000 | 0x9100 | 0x9800 => {}
                    _ => match word {
                        0xFF42 => return Outcome::Returned(r0),
                        0xE040 => x0 = self.read(ix0),
                        0xE140 => x1 = self.read(ix0),
                        0xE240 => r0 = self.read(ix0),
                        0xE440 => y0 = self.read(ix0),
                        0xE000 => {
                            assert_eq!(ix0, self.map.unused_word, "wrote to another word");
                            self.ram.insert(ix0, x0);
                        }
                        0xEA29 => r0 = x1.wrapping_add(y1),
                        0xE282 => ix0 = r0,
                        0xCA82 => r0 &= x0,
                        0xE810 => x0 = x0.wrapping_sub(y0),
                        0xC9CA => {
                            x1 = r0;
                            zero = r0 == 0;
                        }
                        0xE904 => {
                            zero = x0 == 1;
                            x1 = x0.wrapping_sub(1);
                        }
                        0xE910 => {
                            (zero, no_borrow) = (x0 == y0, x0 >= y0);
                            x1 = x0.wrapping_sub(y0);
                        }
                        0xE950 => {
                            (zero, no_borrow) = (r0 == y0, r0 >= y0);
                            x1 = r0.wrapping_sub(y0);
                        }
                        other => panic!("unknown instruction {other:#06x}"),
                    },
                }
            }
            panic!("the new code does not end");
        }
    }

    const IGNORED: Outcome = Outcome::Returned(1);
    const ACCEPTED: Outcome = Outcome::OriginalTapFunction;
    const PICTURE: u16 = 0;

    fn both(lock: TapLock, check: impl Fn(Pen)) {
        for id in ["pen-2.0", "pen-1.0"] {
            check(Pen::new(id, lock));
        }
    }

    #[test]
    fn silent_pen_accepts_each_tap() {
        both(TapLock::Seconds(10), |mut pen| {
            pen.at(500).main_loop();
            for command in [PICTURE, 0x10, 0x31, 0x80, 0x1000, 0xFFFF] {
                assert_eq!(pen.tap(command), ACCEPTED);
            }
        });
    }

    #[test]
    fn tap_works_again_after_the_set_time() {
        both(TapLock::Seconds(10), |mut pen| {
            pen.at(500).main_loop();
            assert_eq!(pen.tap(PICTURE), ACCEPTED);
            pen.playing = true;
            for clock in [500, 501, 599] {
                assert_eq!(pen.at(clock).tap(PICTURE), IGNORED, "clock {clock}");
            }
            assert_eq!(pen.at(600).tap(PICTURE), ACCEPTED);
            // The accepted tap starts a new recording and a new wait.
            assert_eq!(pen.at(601).tap(PICTURE), IGNORED);
            assert_eq!(pen.at(700).tap(PICTURE), ACCEPTED);
        });
    }

    #[test]
    fn sound_from_a_button_also_starts_the_wait() {
        both(TapLock::Seconds(10), |mut pen| {
            pen.at(100).main_loop();
            pen.at(9000).main_loop();
            pen.playing = true;
            assert_eq!(pen.at(9050).tap(PICTURE), IGNORED);
            assert_eq!(pen.at(9100).tap(PICTURE), ACCEPTED);
        });
    }

    #[test]
    fn gap_between_two_sounds_of_one_picture_is_still_locked() {
        both(TapLock::Seconds(10), |mut pen| {
            pen.at(100).main_loop();
            pen.sequence = 1;
            pen.at(140).main_loop();
            assert_eq!(pen.at(140).tap(PICTURE), IGNORED);
            assert_eq!(pen.at(200).tap(PICTURE), ACCEPTED);
        });
    }

    #[test]
    fn clock_overflow_does_not_matter() {
        both(TapLock::Seconds(10), |mut pen| {
            pen.at(65_500).main_loop();
            pen.playing = true;
            assert_eq!(pen.at(65_535).tap(PICTURE), IGNORED);
            assert_eq!(pen.at(63).tap(PICTURE), IGNORED);
            assert_eq!(pen.at(64).tap(PICTURE), ACCEPTED);
        });
    }

    #[test]
    fn until_end_has_no_time_limit() {
        both(TapLock::UntilEnd, |mut pen| {
            pen.at(0).main_loop();
            pen.playing = true;
            for clock in (0..=65_535).step_by(777) {
                assert_eq!(pen.at(clock).tap(PICTURE), IGNORED);
            }
            pen.playing = false;
            assert_eq!(pen.tap(PICTURE), ACCEPTED);
        });
    }

    #[test]
    fn stop_and_book_start_always_work() {
        for lock in [TapLock::Seconds(10), TapLock::UntilEnd] {
            both(lock, |mut pen| {
                pen.at(0).main_loop();
                pen.playing = true;
                assert_eq!(pen.at(1).tap(0x80), ACCEPTED);
                assert_eq!(pen.at(1).tap(0x10), ACCEPTED);
                // Loudness icons and quiz icons do not interrupt a recording.
                assert_eq!(pen.at(2).tap(0x30), IGNORED);
                assert_eq!(pen.at(2).tap(0x1000), IGNORED);
            });
        }
    }

    #[test]
    fn quiz_and_repeat_loop_stay_as_they_are() {
        both(TapLock::UntilEnd, |mut pen| {
            pen.playing = true;
            pen.ram.insert(BOOK + 8, 0x0008);
            assert_eq!(pen.tap(PICTURE), ACCEPTED);
            pen.ram.insert(BOOK + 8, 0xFFF7);
            assert_eq!(pen.tap(PICTURE), IGNORED);
            pen.ram.insert(pen.map.repeat_flag, 1);
            assert_eq!(pen.tap(PICTURE), ACCEPTED);
        });
    }
}
