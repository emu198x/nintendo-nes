//! Cartridge expansion audio reaches the console's mix: a 6502 program
//! running on the machine programs each chip, and the machine's audio
//! buffer carries the result. The chips' own pitch, volume and timing are
//! tested in `emu198x-nintendo-nes-cartridge`; this checks the wiring from the
//! cartridge pin to the output.

use emu198x_common_nintendo_nes::Nes;
use emu198x_nintendo_nes_cartridge::{Fme7, Mapper, Namco163, Vrc6, Vrc7};

/// A 32 KiB PRG image whose last 8 KiB, at `$E000`, holds a program that
/// performs `writes` in order, pausing after each so a slow chip (the
/// VRC7's synthesiser) sees every one, then loops forever.
fn prg_with_writes(writes: &[(u16, u8)]) -> Vec<u8> {
    let mut code = Vec::new();
    for &(addr, value) in writes {
        code.extend([0xA9, value]); // LDA #value
        code.extend([0x8D, addr as u8, (addr >> 8) as u8]); // STA addr
        code.extend([0xA2, 0x20]); // LDX #$20
        code.extend([0xCA, 0xD0, 0xFD]); // DEX / BNE -3
    }
    let loop_at = 0xE000 + code.len() as u16;
    code.extend([0x4C, loop_at as u8, (loop_at >> 8) as u8]); // JMP self
    let mut prg = vec![0u8; 32 * 1024];
    let base = 24 * 1024;
    prg[base..base + code.len()].copy_from_slice(&code);
    prg[0x7FFC] = 0x00;
    prg[0x7FFD] = 0xE0;
    prg
}

/// The audio buffer's peak-to-peak swing after a few frames.
fn swing(mapper: Box<dyn Mapper>) -> f32 {
    let mut nes = Nes::new(mapper);
    for _ in 0..6 {
        nes.run_frame();
    }
    let audio = nes.take_audio_buffer();
    let tail = &audio[audio.len() / 2..];
    let max = tail.iter().copied().fold(f32::MIN, f32::max);
    let min = tail.iter().copied().fold(f32::MAX, f32::min);
    max - min
}

fn assert_sounds(name: &str, silent: Box<dyn Mapper>, playing: Box<dyn Mapper>) {
    let quiet = swing(silent);
    let loud = swing(playing);
    assert!(
        loud > quiet + 0.01,
        "{name}: playing swing {loud} should clear the silent swing {quiet}"
    );
}

#[test]
fn vrc6_pulse_reaches_the_mix() {
    let writes = [(0x9000, 0x7F), (0x9001, 0xFF), (0x9002, 0x81)];
    assert_sounds(
        "VRC6",
        Box::new(Vrc6::new(prg_with_writes(&[]), vec![0; 8192], false)),
        Box::new(Vrc6::new(prg_with_writes(&writes), vec![0; 8192], false)),
    );
}

#[test]
fn sunsoft_5b_tone_reaches_the_mix() {
    let writes = [
        (0xC000, 0),
        (0xE000, 0x80),
        (0xC000, 7),
        (0xE000, 0x3E),
        (0xC000, 8),
        (0xE000, 15),
    ];
    assert_sounds(
        "5B",
        Box::new(Fme7::new(prg_with_writes(&[]), vec![0; 8192])),
        Box::new(Fme7::new(prg_with_writes(&writes), vec![0; 8192])),
    );
}

#[test]
fn namco_163_wave_reaches_the_mix() {
    let mut writes = vec![(0xF800, 0x80)];
    writes.extend([0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0].map(|b| (0x4800, b)));
    writes.push((0xF800, 0x80 | 0x78));
    writes.extend([0x00, 0x00, 0x00, 0x00, 0xF1, 0x00, 0x00, 0x0F].map(|b| (0x4800, b)));
    assert_sounds(
        "N163",
        Box::new(Namco163::new(prg_with_writes(&[]), vec![0; 8192])),
        Box::new(Namco163::new(prg_with_writes(&writes), vec![0; 8192])),
    );
}

#[test]
fn vrc7_note_reaches_the_mix() {
    let writes = [
        (0x9010, 0x30),
        (0x9030, 0x10),
        (0x9010, 0x10),
        (0x9030, 0xAC),
        (0x9010, 0x20),
        (0x9030, 0x18),
    ];
    assert_sounds(
        "VRC7",
        Box::new(Vrc7::new(prg_with_writes(&[]), vec![0; 8192])),
        Box::new(Vrc7::new(prg_with_writes(&writes), vec![0; 8192])),
    );
}

/// Program the Namco 163 with `channels` enabled, one holding a steady level
/// and the rest silent, and find how strong a tone is in the console's sound.
/// All there is to hear is the chip switching between them.
fn namco_163_switching(channels: u8, hz: f64) -> f64 {
    let mut writes = vec![(0xF800, 0x80), (0x4800, 0xFF)];
    for channel in 8 - channels..8 {
        writes.push((0xF800, 0x80 | (0x40 + channel * 8)));
        // A wave of four samples at $00, all 15, that never moves on.
        writes.extend([0, 0, 0, 0, 0xFC, 0, 0].map(|b| (0x4800, b)));
        let volume = if channel == 7 {
            (channels - 1) << 4 | 15
        } else {
            0
        };
        writes.push((0x4800, volume));
    }
    let board = Namco163::new(prg_with_writes(&writes), vec![0; 8192]);
    let mut nes = Nes::new(Box::new(board));
    for _ in 0..20 {
        nes.run_frame();
    }
    nes.take_audio_buffer();
    for _ in 0..30 {
        nes.run_frame();
    }
    let audio = nes.take_audio_buffer();
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &sample) in audio.iter().enumerate() {
        let window = 1.0 - (std::f64::consts::TAU * i as f64 / audio.len() as f64).cos();
        let angle = std::f64::consts::TAU * hz * i as f64 / 48_000.0;
        re += f64::from(sample) * window * angle.cos();
        im += f64::from(sample) * window * angle.sin();
    }
    2.0 * re.hypot(im) / audio.len() as f64
}

/// Eight channels repeat every 120 cycles, which is a 14.9 kHz whine. Four
/// repeat at 29.8 kHz, which no one hears: it must not come out as the 18.2 kHz
/// it folds down to at 48 kHz.
#[test]
fn only_audible_namco_163_switching_is_heard() {
    let cpu = 1_789_773.0;
    let whine = namco_163_switching(8, cpu / 120.0);
    assert!(whine > 0.02, "eight channels whine: {whine}");
    let folded = namco_163_switching(4, 48_000.0 - cpu / 60.0);
    assert!(folded < 0.002, "four channels do not: {folded}");
}
