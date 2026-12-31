//! The Dendy's timing, against the NESdev wiki's "Cycle reference chart".
//!
//! | | NTSC | PAL | Dendy |
//! |---|---|---|---|
//! | scanlines per frame | 262 | 312 | 312 |
//! | dots per CPU cycle | 3 | 3.2 | 3 |
//! | CPU cycles per frame | 29 780.5 | 33 247.5 | 35 464 |
//! | scanlines from the NMI to the pre-render line | 20 | 70 | 20 |
//! | APU tables | NTSC | PAL | NTSC |
//!
//! The ROM tests are blargg's APU tests, which count in CPU cycles. A Dendy
//! must pass the NTSC set and fail the PAL set.
//!
//! ```sh
//! cargo test --release -p emu198x-common-nintendo-nes --test dendy -- --include-ignored
//! ```

use std::path::Path;

use emu198x_common_nintendo_nes::{Nes, Region};
use emu198x_nintendo_nes_cartridge::parse_ines;

const FRAME_DOTS: u64 = 341 * 312;

/// A console showing our own test picture, so with rendering on.
fn dendy() -> Nes {
    let rom = include_bytes!("../../../test-data/synthetic-cartridges/nintendo-nes-logo.nes");
    let mut nes = Nes::new_with_region(
        parse_ines(rom).expect("our cartridge").mapper,
        Region::Dendy,
    );
    for _ in 0..30 {
        nes.run_frame();
    }
    assert!(
        nes.framebuffer().iter().any(|p| *p != nes.framebuffer()[0]),
        "a picture, so rendering is on"
    );
    nes
}

fn run_to(nes: &mut Nes, scanline: u16) {
    while !(nes.ppu.scanline() == scanline && nes.ppu.dot() == 1) {
        nes.tick();
    }
}

#[test]
fn every_frame_has_the_same_length() {
    let mut nes = dendy();
    run_to(&mut nes, 0);
    for _ in 0..6 {
        let (dots, cycles) = (nes.master_clock(), nes.cpu_cycle_count());
        nes.tick();
        run_to(&mut nes, 0);
        assert_eq!(nes.master_clock() - dots, FRAME_DOTS);
        assert_eq!(nes.cpu_cycle_count() - cycles, 35_464);
    }
}

#[test]
fn vertical_blank_starts_20_lines_before_the_picture() {
    let mut nes = dendy();
    // Past the NTSC and PAL line with no flag, and up on line 291.
    for (line, up) in [(242, false), (290, false), (292, true), (310, true)] {
        run_to(&mut nes, line);
        assert_eq!(nes.ppu.status() & 0x80 != 0, up, "line {line}");
    }
    assert_eq!(nes.ppu.pre_render_line() - nes.ppu.vblank_line(), 20);
}

/// The chips leave two of the Dendy's settings out of their snapshots, so the
/// console has to give them back.
#[test]
fn a_restored_console_is_still_a_dendy() {
    let mut live = dendy();
    let snapshot = live.snapshot();
    let mut other = Nes::new_with_region(
        parse_ines(include_bytes!(
            "../../../test-data/synthetic-cartridges/nintendo-nes-logo.nes"
        ))
        .expect("our cartridge")
        .mapper,
        Region::Dendy,
    );
    other.restore_snapshot(snapshot.clone());
    for mut restored in [Nes::from_snapshot(snapshot), other] {
        assert_eq!(restored.region(), Region::Dendy);
        assert_eq!(restored.ppu.vblank_line(), 291);
        assert_eq!(restored.apu.cpu_clock(), 1_773_448);
        let mut live = Nes::from_snapshot(live.snapshot());
        live.take_audio_buffer();
        restored.take_audio_buffer();
        for _ in 0..3 {
            assert_eq!(live.run_frame(), restored.run_frame());
            assert_eq!(live.framebuffer(), restored.framebuffer());
            assert_eq!(live.take_audio_buffer(), restored.take_audio_buffer());
        }
    }
    // A second of play is a second of sound: 48,000 samples in 50.007 frames.
    live.take_audio_buffer();
    for _ in 0..50 {
        live.run_frame();
    }
    let samples = live.take_audio_buffer().len();
    assert!(samples.abs_diff(47_993) <= 2, "{samples} samples");
}

/// Run every ROM in `folder` on a Dendy, and return the results they settle
/// on at `address`. 1 is a pass.
fn results(folder: &Path, address: u16) -> Vec<(String, u8)> {
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .expect("test ROMs")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "nes"))
        .collect();
    paths.sort();
    std::thread::scope(|scope| {
        let runs: Vec<_> = paths
            .iter()
            .map(|path| scope.spawn(move || (path.display().to_string(), result(path, address))))
            .collect();
        runs.into_iter()
            .map(|run| run.join().expect("run"))
            .collect()
    })
}

fn result(path: &Path, address: u16) -> u8 {
    let rom = parse_ines(&std::fs::read(path).expect("test ROM")).expect("iNES");
    let mut nes = Nes::new_with_region(rom.mapper, Region::Dendy);
    let (mut last, mut steady) = (0, 0);
    while nes.master_clock() < 60_000_000 {
        nes.tick();
        let value = nes.peek(address);
        steady = if value == last { steady + 1 } else { 0 };
        last = value;
        if value != 0 && steady >= 10_000_000 {
            return value;
        }
    }
    panic!("{} never settled", path.display());
}

#[test]
#[ignore = "FIXTURE: ROM run — requires test-suites/nes-test-roms"]
fn the_sound_chip_keeps_ntsc_time() {
    let root = std::env::home_dir()
        .expect("home")
        .join("Projects/198x/assets/test-suites/nes-test-roms");
    if !root.is_dir() {
        emu198x_test_skip::skip!("nes-test-roms corpus not staged (test-suites/nes-test-roms)");
    }
    let ntsc = results(&root.join("blargg_apu_2005.07.30"), 0xF0);
    assert_eq!(ntsc.len(), 11);
    assert!(ntsc.iter().all(|(_, result)| *result == 1), "{ntsc:?}");
    // Three of the ten PAL tests pass on any console.
    let pal = results(&root.join("pal_apu_tests"), 0xF8);
    assert_eq!(pal.len(), 10);
    let passes = pal.iter().filter(|(_, result)| *result == 1).count();
    assert_eq!(passes, 3, "{pal:?}");
}
