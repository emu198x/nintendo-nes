//! The Power Pad, sold in Europe as the Family Fun Fitness mat: twelve buttons
//! to stand on, in three rows of four. This is the NES version. The Famicom's
//! Family Trainer mat answers in another way and is not here.
//!
//! The buttons go to two 8-bit shift registers, like the one in a standard pad.
//! The strobe loads both and each read clocks both, so a read gives two bits:
//!
//! - bit 3: buttons 2, 1, 5, 9, 6, 10, 11, 7, in the order they are read;
//! - bit 4: buttons 4, 3, 12, 8, then four ones.
//!
//! A held button reads 1, and every read after the eighth gives two ones. Bit 0
//! is not connected, so a game cannot take the mat for a standard pad.
//!
//! Side B of the mat has the numbers printed on it, 1 to 4 along the row nearest
//! the screen. Turning the mat over to side A puts the same buttons the other
//! way round: 4 to 1, left to right. The console can't tell which side is up, so
//! that is for the host to deal with. Side A leaves 1, 4, 9 and 12 unmarked, but
//! they still work.
//!
//! Facts from the NESdev wiki, "Power Pad", and "Power Pad information",
//! version 1.2 (2000), which agree.

use crate::ControllerPort;
use serde::{Deserialize, Serialize};

/// The buttons on bits 3 and 4, in the order they are read. The last four on
/// bit 4 are wired to read as ones.
const WIRING: [&[u8]; 2] = [&[2, 1, 5, 9, 6, 10, 11, 7], &[4, 3, 12, 8]];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PowerPad {
    pub(crate) port: ControllerPort,
    /// Button 1 is bit 0.
    buttons: u16,
    /// What is left to read on bits 3 and 4, next bit lowest.
    shift: [u8; 2],
}

impl PowerPad {
    /// A mat with nobody on it, its shift registers already read out.
    pub(crate) fn new(port: ControllerPort) -> Self {
        Self {
            port,
            buttons: 0,
            shift: [0xFF; 2],
        }
    }

    /// Hold or release a button, 1 to 12. Any other number does nothing.
    pub(crate) fn set_button(&mut self, button: u8, pressed: bool) {
        if let 1..=12 = button {
            let bit = 1 << (button - 1);
            if pressed {
                self.buttons |= bit;
            } else {
                self.buttons &= !bit;
            }
        }
    }

    pub(crate) fn buttons(&self) -> u16 {
        self.buttons
    }

    /// Load the shift registers, as they do for as long as the strobe is high.
    pub(crate) fn latch(&mut self) {
        self.shift = WIRING.map(|order| {
            order.iter().enumerate().fold(0xFF, |bits, (at, button)| {
                let held = self.buttons >> (button - 1) & 1 != 0;
                if held { bits } else { bits & !(1 << at) }
            })
        });
    }

    /// Read the port: the next bit of each shift register.
    pub(crate) fn read(&mut self, strobe: bool) -> u8 {
        if strobe {
            self.latch();
        }
        let [low, high] = self.shift;
        if !strobe {
            self.shift = [low >> 1 | 0x80, high >> 1 | 0x80];
        }
        (high & 1) << 4 | (low & 1) << 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the reads that gave a 1 on each bit, of ten.
    fn ones(pad: &mut PowerPad) -> [Vec<u8>; 2] {
        pad.latch();
        let reads: Vec<u8> = (0..10).map(|_| pad.read(false)).collect();
        assert!(reads.iter().all(|read| read & !0x18 == 0), "{reads:02X?}");
        [0x08, 0x10].map(|bit| {
            (1..=10)
                .zip(&reads)
                .filter(|(_, read)| **read & bit != 0)
                .map(|(number, _)| number)
                .collect()
        })
    }

    #[test]
    fn each_button_has_its_own_read_and_bit() {
        let mut pad = PowerPad::new(ControllerPort::Two);
        let empty = [vec![9, 10], vec![5, 6, 7, 8, 9, 10]];
        assert_eq!(ones(&mut pad), empty);
        for (button, bit, read) in [
            (1, 0, 2),
            (2, 0, 1),
            (3, 1, 2),
            (4, 1, 1),
            (5, 0, 3),
            (6, 0, 5),
            (7, 0, 8),
            (8, 1, 4),
            (9, 0, 4),
            (10, 0, 6),
            (11, 0, 7),
            (12, 1, 3),
        ] {
            pad.set_button(button, true);
            let mut expected = empty.clone();
            expected[bit].insert(0, read);
            assert_eq!(ones(&mut pad), expected, "button {button}");
            pad.set_button(button, false);
        }
        assert_eq!(ones(&mut pad), empty, "all released");
    }

    #[test]
    fn buttons_hold_together_and_other_numbers_do_nothing() {
        let mut pad = PowerPad::new(ControllerPort::Two);
        for button in 0..=255 {
            pad.set_button(button, true);
        }
        assert_eq!(pad.buttons(), 0xFFF);
        let every = (1..=10).collect::<Vec<u8>>();
        assert_eq!(ones(&mut pad), [every.clone(), every]);
    }

    #[test]
    fn the_first_bits_follow_the_buttons_while_the_strobe_is_high() {
        let mut pad = PowerPad::new(ControllerPort::Two);
        assert_eq!(pad.read(true), 0);
        pad.set_button(2, true);
        assert_eq!([pad.read(true), pad.read(true)], [0x08; 2]);
        pad.set_button(2, false);
        pad.set_button(4, true);
        assert_eq!(pad.read(true), 0x10);
    }

    #[test]
    fn a_button_pressed_after_the_strobe_waits_for_the_next() {
        let mut pad = PowerPad::new(ControllerPort::Two);
        pad.latch();
        pad.set_button(1, true);
        assert_eq!([pad.read(false), pad.read(false)], [0; 2]);
        pad.latch();
        assert_eq!([pad.read(false), pad.read(false)], [0, 0x08]);
    }
}
