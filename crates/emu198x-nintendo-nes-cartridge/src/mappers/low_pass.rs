//! A low-pass filter for a board whose sound switches faster than the host's
//! sample rate can carry.
//!
//! The APU averages the CPU cycles in each output sample. That is little
//! hindrance to a tone just above half the sample rate, which then comes out
//! as a tone below it that the hardware never makes. This filter keeps what
//! can be heard and takes the rest away first.

use serde::{Deserialize, Serialize};

/// `tan(π × 20 kHz / 1.789773 MHz)`: the corner, against the NTSC CPU clock.
/// On a PAL console it is 18.6 kHz.
const CORNER: f64 = 0.035_120_474_970_702_53;

/// The Q of each second-order section of an eighth-order Butterworth filter,
/// `1 / (2 cos((2k + 1)π / 16))`.
const Q: [f64; 4] = [
    0.509_795_579_104_159_2,
    0.601_344_886_935_045_3,
    0.899_976_223_136_415_6,
    2.562_915_447_741_505_5,
];

/// One section's coefficients. The feed-forward ones are `b`, `2b` and `b`.
#[derive(Clone, Copy)]
struct Section {
    b: f64,
    a1: f64,
    a2: f64,
}

const SECTIONS: [Section; 4] = [section(Q[0]), section(Q[1]), section(Q[2]), section(Q[3])];

/// The bilinear transform of a second-order Butterworth section.
const fn section(q: f64) -> Section {
    let k = CORNER;
    let scale = 1.0 / (1.0 + k / q + k * k);
    Section {
        b: k * k * scale,
        a1: 2.0 * (k * k - 1.0) * scale,
        a2: (1.0 - k / q + k * k) * scale,
    }
}

/// An eighth-order Butterworth low-pass at 20 kHz, run once a CPU cycle.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct LowPass {
    delays: [[f64; 2]; 4],
    output: f64,
}

impl LowPass {
    /// Take one cycle's level.
    pub(crate) fn tick(&mut self, level: f64) {
        // Stop once silence has died away, rather than decay for ever through
        // numbers some processors are slow with.
        if level == 0.0 && self.delays.iter().flatten().all(|d| d.abs() < 1e-12) {
            *self = Self::default();
            return;
        }
        let mut x = level;
        for (Section { b, a1, a2 }, [d1, d2]) in SECTIONS.iter().zip(&mut self.delays) {
            let y = b * x + *d1;
            *d1 = 2.0 * b * x - a1 * y + *d2;
            *d2 = b * x - a2 * y;
            x = y;
        }
        self.output = x;
    }

    /// The filtered level.
    pub(crate) fn output(&self) -> f64 {
        self.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// The filter's gain at a frequency, once settled.
    fn gain(hz: f64) -> f64 {
        let mut filter = LowPass::default();
        let mut peak = 0.0_f64;
        for cycle in 0..40_000 {
            filter.tick((TAU * hz * f64::from(cycle) / 1_789_773.0).sin());
            if cycle >= 20_000 {
                peak = peak.max(filter.output().abs());
            }
        }
        peak
    }

    #[test]
    fn it_keeps_what_can_be_heard_and_removes_the_rest() {
        assert!((gain(440.0) - 1.0).abs() < 0.001);
        assert!((gain(14_915.0) - 1.0).abs() < 0.01, "eight channels' whine");
        assert!((gain(20_000.0) - 0.5_f64.sqrt()).abs() < 0.001);
        assert!(gain(29_830.0) < 0.05, "four channels' switching");
        assert!(gain(59_659.0) < 0.001);
    }
}
