//! Draining the console's sound into a kept buffer gives the same samples as
//! taking it, whatever is playing and wherever in a frame it is done.

use emu198x_common_nintendo_nes::{Nes, Region};
use emu198x_nintendo_nes_cartridge::{Mapper, Mirroring, Nrom, Vrc6};

/// 32 KiB of PRG that performs `writes`, then loops at `$E000` onwards.
fn prg_with_writes(writes: &[(u16, u8)]) -> Vec<u8> {
    // Something for the DMC to play, at $C000.
    let mut prg: Vec<u8> = (0..32 * 1024).map(|i| ((i * 37) >> 3) as u8).collect();
    let mut code = Vec::new();
    for &(addr, value) in writes {
        // LDA #value : STA addr
        code.extend([0xA9, value, 0x8D, addr as u8, (addr >> 8) as u8]);
    }
    let loop_at = 0xE000 + code.len() as u16;
    code.extend([0x4C, loop_at as u8, (loop_at >> 8) as u8]); // JMP self
    prg[0x6000..0x6000 + code.len()].copy_from_slice(&code);
    prg[0x7FFC..0x7FFE].copy_from_slice(&[0x00, 0xE0]);
    prg
}

/// A looping DMC sample, whose bytes arrive by DMA, over a pulse.
fn dmc() -> Box<dyn Mapper> {
    let writes = [
        (0x4000, 0xBF),
        (0x4002, 0xFD),
        (0x4010, 0x4F),
        (0x4012, 0x00),
        (0x4013, 0xFF),
        (0x4015, 0x11),
        (0x4003, 0x00),
    ];
    Box::new(Nrom::new(
        prg_with_writes(&writes),
        vec![0; 8192],
        Mirroring::Vertical,
    ))
}

/// Expansion sound: a VRC6 pulse.
fn vrc6() -> Box<dyn Mapper> {
    let writes = [(0x9000, 0x7F), (0x9001, 0xFF), (0x9002, 0x81)];
    Box::new(Vrc6::new(prg_with_writes(&writes), vec![0; 8192], false))
}

#[test]
fn draining_gives_the_samples_that_taking_does() {
    for region in [Region::Ntsc, Region::Pal, Region::Dendy] {
        for (name, cartridge) in [("DMC", dmc as fn() -> _), ("VRC6", vrc6)] {
            let mut taken = Nes::new_with_region(cartridge(), region);
            let mut drained = Nes::new_with_region(cartridge(), region);
            // What was there before must go.
            let mut out = vec![9.0; 3];
            let mut loudest: f32 = 0.0;
            // No time at all, less than a sample, and parts of a frame.
            for ticks in [0, 20, 0, 5_000, 89_342, 31, 0, 200_000].repeat(4) {
                for _ in 0..ticks {
                    taken.tick();
                    drained.tick();
                }
                drained.drain_audio_buffer_into(&mut out);
                assert_eq!(out, taken.take_audio_buffer(), "{region:?} {name}");
                loudest = out.iter().fold(loudest, |most, now| most.max(now.abs()));
            }
            assert!(loudest > 0.01, "{region:?} {name} is silent");
        }
    }
}
