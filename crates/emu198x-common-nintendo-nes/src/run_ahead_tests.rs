//! The frame loops let the CPU run ahead of the PPU, the APU and the board.
//! These race that against stepping every dot, with random programs that keep
//! disturbing all of them.

use super::*;
use emu198x_nintendo_nes_cartridge::parse_ines;

/// Where the programs count their interrupts.
const NMIS: usize = 0x10;
const IRQS: usize = 0x11;
/// Set if a program ever runs off its end.
const CRASHED: usize = 0x12;

/// A kind of cartridge, and how its programs disturb it.
struct Cartridge {
    name: &'static str,
    mapper: u8,
    /// Whether it has four-screen memory.
    four_screen: bool,
    /// Register writes that start an interrupt, `(address, value)`, where a
    /// value of 256 or more is that much less than a random byte.
    start: &'static [(u16, u16)],
    /// Writes that acknowledge one, made in the interrupt handler.
    acknowledge: &'static [(u16, u8)],
    /// Registers that random values are written to.
    registers: &'static [u16],
}

const ANY: u16 = 256;

/// A small generator, so each seed always writes the same program.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn byte(&mut self) -> u8 {
        (self.next() >> 11) as u8
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.next() as usize % from.len()]
    }
}

fn store(code: &mut Vec<u8>, address: u16, value: u8) {
    let [low, high] = address.to_le_bytes();
    code.extend([0xA9, value, 0x8D, low, high]); // LDA #n; STA nn
}

/// Read an address into the next byte of work RAM.
fn load(code: &mut Vec<u8>, address: u16) {
    let [low, high] = address.to_le_bytes();
    code.extend([0xAD, low, high, 0x9D, 0x00, 0x03, 0xE8]); // LDA nn; STA $300,X; INX
}

/// A few instructions that do one thing to the machine.
fn append_block(code: &mut Vec<u8>, random: &mut Random, cartridge: &Cartridge) {
    let value = random.byte();
    match random.next() % 20 {
        0 => store(code, 0x2000, value | 0x80),
        1 => store(code, 0x2001, value | 0x18),
        2 => store(code, random.pick(&[0x2000, 0x2001, 0x2003, 0x2004]), value),
        3 => {
            store(code, 0x2005, value);
            store(code, 0x2005, random.byte());
        }
        4 | 5 => {
            store(code, 0x2006, value & 0x3F);
            store(code, 0x2006, random.byte());
            for _ in 0..random.next() % 5 {
                store(code, 0x2007, random.byte());
            }
        }
        6 => load(code, random.pick(&[0x2002, 0x2004, 0x2007, 0x3FFA])),
        7 => load(code, random.pick(&[0x4015, 0x4016, 0x4017, 0x4018, 0x5000])),
        8 => {
            // Wait for vertical blank, as most games do: BIT $2002; BPL.
            code.extend([0x2C, 0x02, 0x20, 0x10, 0xFB]);
        }
        9 => store(code, 0x4014, value % 8),
        10 | 11 => store(code, 0x4000 + u16::from(value) % 0x14, random.byte()),
        12 => store(code, 0x4015, value | 0x10),
        13 => store(code, 0x4017, random.pick(&[0x00, 0x00, 0x40, 0x80])),
        14 => {
            // A short sample, sometimes looped or interrupting.
            store(code, 0x4010, value);
            store(code, 0x4013, random.byte() % 4);
            store(code, 0x4015, 0x1F);
        }
        15 if !cartridge.registers.is_empty() => {
            store(code, random.pick(cartridge.registers), value);
        }
        15 | 16 => {
            for &(address, start) in cartridge.start {
                let value = if start < ANY {
                    start as u8
                } else {
                    0xFF - (u16::from(random.byte()) % (start - ANY + 1)) as u8
                };
                store(code, address, value);
            }
        }
        // Wait: LDY #n; DEY; BNE.
        17 | 18 => code.extend([0xA0, value, 0x88, 0xD0, 0xFD]),
        // Work in RAM and PRG: INC $400,Y; LDA $8000,Y; STA $6000,Y.
        _ => code.extend([
            0xA0, value, 0xFE, 0x00, 0x04, 0xB9, 0x00, 0x80, 0x99, 0x00, 0x60,
        ]),
    }
}

fn program(cartridge: &Cartridge, seed: u32) -> Vec<u8> {
    let mut random = Random(0x9E37_79B9_u32.wrapping_mul(seed) | 1);
    let mut code = Vec::new();
    for _ in 0..random.next() % 70 + 8 {
        append_block(&mut code, &mut random, cartridge);
    }
    code.extend([0x4C, 0x00, 0xE4]); // JMP $E400
    code.extend([0xA9, 0x01, 0x85, CRASHED as u8, 0xD0, 0xFE]);

    // Every bank holds the same code, so that switching them is harmless.
    let mut bank = vec![0; 0x2000];
    for byte in &mut bank[..0x100] {
        *byte = random.byte();
    }
    bank[0x400..0x400 + code.len()].copy_from_slice(&code);
    // SEI; CLD; LDX #$FF; TXS; INX; CLI; then the program.
    let mut start = vec![0x78, 0xD8, 0xA2, 0xFF, 0x9A, 0xE8];
    store(&mut start, 0x4015, 0x0F);
    start.extend([0x58, 0x4C, 0x00, 0xE4]);
    bank[0x100..0x100 + start.len()].copy_from_slice(&start);
    // PHA; INC NMIS; PLA; RTI.
    bank[0x200..0x205].copy_from_slice(&[0x48, 0xE6, NMIS as u8, 0x68, 0x40]);
    // PHA; INC IRQS; acknowledge every source; PLA; RTI.
    let mut handler = vec![0x48, 0xE6, IRQS as u8, 0xAD, 0x15, 0x40];
    store(&mut handler, 0x4015, 0x0F);
    for &(address, value) in cartridge.acknowledge {
        store(&mut handler, address, value);
    }
    handler.extend([0x68, 0x40]);
    bank[0x300..0x300 + handler.len()].copy_from_slice(&handler);
    bank[0x1FFA..].copy_from_slice(&[0x00, 0xE2, 0x00, 0xE1, 0x00, 0xE3]);

    let mut rom = b"NES\x1A".to_vec();
    let flags = u8::from(cartridge.four_screen) << 3;
    rom.extend([8, 4, cartridge.mapper << 4 | flags, cartridge.mapper & 0xF0]);
    rom.resize(16, 0);
    for _ in 0..16 {
        rom.extend_from_slice(&bank);
    }
    rom.extend((0..0x8000).map(|_| random.byte() & random.byte()));
    rom
}

fn step_native_frame(nes: &mut Nes) -> (u64, bool) {
    let start = nes.master_clock;
    loop {
        let before = nes.ppu.scanline();
        nes.tick();
        if before == nes.ppu.pre_render_line() && nes.ppu.scanline() == 0 {
            nes.frame_count += 1;
            return (nes.master_clock - start, true);
        }
    }
}

fn step_frame(nes: &mut Nes) -> u64 {
    let start = nes.master_clock;
    let (mut seen_vblank, mut was_prerender) = (false, false);
    loop {
        nes.tick();
        let line = nes.ppu.scanline();
        seen_vblank |= line == nes.region.vblank_line();
        if seen_vblank && was_prerender && line == 0 {
            nes.frame_count += 1;
            return nes.master_clock - start;
        }
        was_prerender = line == nes.ppu.pre_render_line();
    }
}

fn race(cartridge: &Cartridge) {
    let (mut nmis, mut irqs) = (0, 0);
    for seed in 1..=8 {
        let what = format!("{} program {seed}", cartridge.name);
        let rom = program(cartridge, seed);
        let region = match seed {
            3 | 6 => Region::Pal,
            7 | 8 => Region::Dendy,
            _ => Region::Ntsc,
        };
        let machine =
            || Nes::new_with_region(parse_ines(&rom).expect("a cartridge").mapper, region);
        let (mut ahead, mut stepped) = (machine(), machine());
        let mut random = Random(seed + 1);
        let mut counted = [0; 2];
        for frame in 0..7 {
            let buttons = random.byte();
            // A debugger can leave a frame part-way through.
            let part = random.next() % 400;
            for nes in [&mut ahead, &mut stepped] {
                nes.set_controller1(buttons);
                for _ in 0..part {
                    nes.tick();
                }
            }
            if frame % 3 == 2 {
                assert_eq!(ahead.run_frame(), step_frame(&mut stepped), "{what}");
            } else {
                assert_eq!(
                    ahead.run_native_frame(),
                    step_native_frame(&mut stepped),
                    "{what}, frame {frame}: length"
                );
            }
            assert!(
                postcard::to_allocvec(&ahead.snapshot()).expect("encode")
                    == postcard::to_allocvec(&stepped.snapshot()).expect("encode"),
                "{what}, frame {frame}: the machines differ"
            );
            assert_eq!(
                (ahead.cpu.nmi, ahead.cpu.irq),
                (stepped.cpu.nmi, stepped.cpu.irq)
            );
            assert!(
                ahead.take_audio_buffer() == stepped.take_audio_buffer(),
                "{what}, frame {frame}: the sound differs"
            );
            assert_eq!(ahead.ram[CRASHED], 0, "{what} crashed");
            let now = [ahead.ram[NMIS], ahead.ram[IRQS]];
            nmis += u32::from(now[0].wrapping_sub(counted[0]));
            irqs += u32::from(now[1].wrapping_sub(counted[1]));
            counted = now;
        }
    }
    println!("{}: {nmis} NMIs, {irqs} IRQs", cartridge.name);
    assert!(nmis > 10, "{}: only {nmis} NMIs", cartridge.name);
    let least = if cartridge.start.is_empty() { 5 } else { 40 };
    assert!(irqs > least, "{}: only {irqs} IRQs", cartridge.name);
}

macro_rules! races {
    ($($test:ident: $name:literal, $mapper:literal, $four_screen:literal, $start:expr, $acknowledge:expr,
        $registers:expr;)*) => {$(
        #[test]
        fn $test() {
            race(&Cartridge {
                name: $name,
                mapper: $mapper,
                four_screen: $four_screen,
                start: &$start,
                acknowledge: &$acknowledge,
                registers: &$registers,
            });
        }
    )*};
}

races! {
    nrom_matches: "NROM", 0, false, [], [], [];
    mmc1_matches: "MMC1", 1, false, [], [], [0x8000, 0xA000, 0xC000, 0xE000];
    axrom_matches: "AxROM", 7, false, [], [], [0x8000];
    mmc2_matches: "MMC2", 9, false, [], [], [0xB000, 0xC000, 0xD000, 0xE000, 0xF000];
    mmc3_matches: "MMC3", 4, false,
        [(0xC000, 6), (0xC001, 0), (0xE001, 0)], [(0xE000, 0), (0xE001, 0)],
        [0x8001, 0xA000, 0xC000, 0xC001];
    four_screen_matches: "Four-screen MMC3", 4, true,
        [(0xC000, 6), (0xC001, 0), (0xE001, 0)], [(0xE000, 0), (0xE001, 0)],
        [0x8001, 0xA000, 0xC000, 0xC001];
    mmc5_matches: "MMC5", 5, false,
        [(0x5203, 100), (0x5204, 0x80)], [(0x5203, 180)], [0x5105, 0x5120, 0x5128, 0x5203];
    vrc4_matches: "VRC4", 23, false,
        [(0xF001, ANY + 15), (0xF002, ANY + 60)], [(0xF003, 0)], [0x9000, 0xB000, 0xF000];
    vrc6_matches: "VRC6", 24, false,
        [(0xF000, ANY + 30), (0xF001, 3)], [(0xF002, 0)],
        [0x9000, 0x9001, 0x9002, 0xB000, 0xD000, 0xF001];
    vrc7_matches: "VRC7", 85, false,
        [(0xE010, ANY + 40), (0xF000, 3)], [(0xF010, 0)], [0x9010, 0x9030, 0xA000, 0xF000];
    fme7_matches: "FME-7", 69, false,
        [(0x8000, 15), (0xA000, 1), (0x8000, 13), (0xA000, 0x81)],
        [(0x8000, 13), (0xA000, 0x81)], [0x8000, 0xC000, 0xE000];
    namco_163_matches: "Namco 163", 19, false,
        [(0x5000, ANY + 255), (0x5800, ANY + 3)], [(0x5800, 0xF0)],
        [0x4800, 0x8000, 0xC000, 0xE000, 0xF800];
}
