//! The Arkanoid controller, which the community calls the Vaus: a knob and a
//! fire button. This is the NES version, which plugs into either controller
//! port. The Famicom versions answer on other bits and are not here.
//!
//! The button is bit 3 of its port's register, straight from the switch. The
//! knob is bit 4: a serial number, most significant bit first and inverted,
//! that grows as the knob turns right.
//!
//! A timer whose length follows the knob measures it, while a second one steps
//! a counter. The strobe's rising edge starts them, and the counter is held at
//! zero while the strobe is high. When the first timer runs out, the counter's
//! bits 8 to 1 go into a shift register whose serial input is bit 0. That takes
//! milliseconds, so a game that strobes and then reads gets the measurement
//! that the strobe before asked for.
//!
//! Facts from the NESdev wiki, "Arkanoid controller".

use serde::{Deserialize, Serialize};

/// Which controller port something is plugged into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControllerPort {
    /// The left port, read at `$4016`.
    One,
    /// The right port, read at `$4017`.
    Two,
}

/// The knob's travel from full left to full right, in counter steps.
pub const PADDLE_TRAVEL: u16 = 0x140;

/// The count at full left. Bits 8 to 1 then run from $5C to $FC, which is one
/// real controller's range with its centring control at its highest. The game
/// takes $62 as its left wall.
const FULL_LEFT: u16 = 0xB8;

/// CPU cycles between counter steps. A measurement takes up to 7 ms, which is
/// 12,500 cycles, at the highest counts, near 500.
const STEP_CYCLES: u64 = 25;

/// An Arkanoid controller. Times are CPU cycle counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Paddle {
    pub(crate) port: ControllerPort,
    /// Counter steps from full left.
    turn: u16,
    button: bool,
    /// When the measurement under way began.
    started: Option<u64>,
    /// When the strobe last fell, letting the counter go.
    released: u64,
    /// The counter as the last measurement left it.
    counter: u16,
    shift: u8,
}

impl Paddle {
    /// A controller with its knob in the middle, not yet measured.
    pub(crate) fn new(port: ControllerPort) -> Self {
        Self {
            port,
            turn: PADDLE_TRAVEL / 2,
            button: false,
            started: None,
            released: 0,
            counter: 0,
            shift: 0,
        }
    }

    pub(crate) fn set_turn(&mut self, turn: u16) {
        self.turn = turn.min(PADDLE_TRAVEL);
    }

    pub(crate) fn turn(&self) -> u16 {
        self.turn
    }

    pub(crate) fn set_button(&mut self, pressed: bool) {
        self.button = pressed;
    }

    /// The strobe rises. A measurement under way carries on, but its count
    /// starts again.
    pub(crate) fn strobe_rises(&mut self, now: u64) {
        self.finish(now);
        self.counter = 0;
        self.started.get_or_insert(now);
    }

    /// The strobe falls. A measurement cannot end while it is high.
    pub(crate) fn strobe_falls(&mut self, now: u64) {
        self.released = now;
    }

    /// Read the port: the button, and the next bit of the knob's number.
    pub(crate) fn read(&mut self, now: u64, strobe: bool) -> u8 {
        if !strobe {
            self.finish(now);
        }
        let bits = (u8::from(self.shift & 0x80 == 0) << 4) | (u8::from(self.button) << 3);
        let serial_in = match self.started {
            Some(_) if strobe => 0,
            Some(started) => self.count(started, now),
            None => self.counter,
        };
        self.shift = (self.shift << 1) | (serial_in & 1) as u8;
        bits
    }

    /// Latch the count if the measurement under way is over.
    fn finish(&mut self, now: u64) {
        let Some(started) = self.started else { return };
        let end = started + u64::from(FULL_LEFT + self.turn) * STEP_CYCLES;
        if now >= end {
            self.counter = self.count(started, end.max(self.released));
            self.shift = (self.counter >> 1) as u8;
            self.started = None;
        }
    }

    /// The counter at a time: its steps since the strobe let it go.
    fn count(&self, started: u64, at: u64) -> u16 {
        let steps = |at: u64| at.saturating_sub(started) / STEP_CYCLES;
        (steps(at).saturating_sub(steps(self.released)) & 0xFFF) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strobe as a game does, briefly.
    fn strobe(paddle: &mut Paddle, now: u64) {
        paddle.strobe_rises(now);
        paddle.strobe_falls(now + 6);
    }

    fn read(paddle: &mut Paddle, now: u64, bits: u32) -> u16 {
        (0..bits).fold(0, |value, _| {
            value << 1 | u16::from(paddle.read(now, false) & 0x10 == 0)
        })
    }

    #[test]
    fn the_knob_reads_back_as_nine_bits_and_repeats_the_last() {
        let mut paddle = Paddle::new(ControllerPort::Two);
        for turn in [0, 1, 159, PADDLE_TRAVEL] {
            paddle.set_turn(turn);
            strobe(&mut paddle, 1_000);
            let count = FULL_LEFT + turn;
            assert_eq!(read(&mut paddle, 20_000, 9), count);
            let last = if count & 1 == 0 { 0 } else { 0xFF };
            assert_eq!(read(&mut paddle, 20_000, 8), last);
        }
    }

    #[test]
    fn a_measurement_takes_longer_the_further_right_the_knob_is() {
        for (turn, ready) in [(0, 4_600), (PADDLE_TRAVEL, 12_600)] {
            let mut paddle = Paddle::new(ControllerPort::Two);
            paddle.set_turn(turn);
            strobe(&mut paddle, 0);
            assert_eq!(read(&mut paddle.clone(), ready - 1, 8), 0, "not yet");
            assert_eq!(read(&mut paddle.clone(), ready, 8), (FULL_LEFT + turn) >> 1);
        }
    }

    #[test]
    fn reading_after_the_next_strobe_still_gives_the_last_measurement() {
        let mut paddle = Paddle::new(ControllerPort::Two);
        strobe(&mut paddle, 0);
        strobe(&mut paddle, 29_780);
        paddle.set_turn(0);
        assert_eq!(
            read(&mut paddle, 29_800, 8),
            (FULL_LEFT + PADDLE_TRAVEL / 2) >> 1
        );
    }

    #[test]
    fn strobing_during_a_measurement_shortens_its_count() {
        let mut paddle = Paddle::new(ControllerPort::Two);
        strobe(&mut paddle, 0);
        strobe(&mut paddle, 2_500);
        let count = FULL_LEFT + PADDLE_TRAVEL / 2;
        assert_eq!(read(&mut paddle, 20_000, 9), count - 100);
    }

    #[test]
    fn a_measurement_waits_for_the_strobe_to_fall() {
        let mut paddle = Paddle::new(ControllerPort::Two);
        paddle.strobe_rises(0);
        assert_eq!(paddle.read(20_000, true) & 0x10, 0x10, "nothing measured");
        paddle.strobe_falls(20_000);
        assert_eq!(read(&mut paddle, 20_001, 9), 0, "and nothing counted");
        strobe(&mut paddle, 30_000);
        assert_ne!(read(&mut paddle, 50_000, 9), 0, "ready for another");
    }

    #[test]
    fn the_button_needs_no_strobe() {
        let mut paddle = Paddle::new(ControllerPort::One);
        paddle.set_button(true);
        assert_eq!(paddle.read(0, false) & 0x08, 0x08);
        assert_eq!(paddle.read(0, true) & 0x08, 0x08);
        paddle.set_button(false);
        assert_eq!(paddle.read(0, false) & 0x08, 0);
    }
}
