//! MMC3 (Mapper 4, TxROM): 8 KiB PRG banking, 1 KiB CHR banking,
//! PRG RAM protection, dynamic mirroring, and scanline IRQs.
//!
//! The same mapper number covers the MMC6 and more than one make of MMC3,
//! which [`Mmc3Chip`] tells apart. Two other chips it covers are not here and
//! run as a Sharp MMC3: Acclaim's MC-ACC (NES 2.0 submapper 3) and the
//! scrambling T9552 (submapper 5).
//!
//! Facts from the NESdev wiki "MMC3", "MMC6" and "NES 2.0 submappers" pages
//! and the readme and sources of Shay Green's `mmc3_test_2`.

use serde::{Deserialize, Serialize};
use serde_big_array::BigArray;

use crate::mapper::{Mapper, Mirroring, PpuCartridge};
use crate::snapshot::MapperSnapshot;

/// Which of mapper 4's chips a cartridge has.
///
/// A chip's marking does not settle its interrupts: chips marked MMC3B are
/// found with either behaviour, and what separates them is who made them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Mmc3Chip {
    /// A Sharp MMC3, NES 2.0 submapper 0. It interrupts whenever a clock
    /// leaves the counter at 0, so a latch of 0 interrupts on every line.
    #[default]
    Sharp,
    /// An NEC MMC3, submapper 4: the "alternate" or "revision A" interrupts.
    /// It interrupts only when the counter goes from 1 to 0 or is reloaded
    /// with 0 through `$C001`, so a latch of 0 interrupts once.
    Nec,
    /// The MMC6 of the NES-HKROM board, submapper 1. It has 1 KiB of RAM of
    /// its own, in two halves that `$A001` guards separately, and Sharp's
    /// interrupts.
    Mmc6,
}

/// The chip, and the register only the MMC6 has.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct Variant {
    chip: Mmc3Chip,
    /// The MMC6's `$A001`. From bit 7: read and write enables for the upper
    /// 512 bytes, then for the lower.
    mmc6_ram_control: u8,
}

/// The MMC6's RAM.
const MMC6_RAM_SIZE: usize = 1024;

/// MMC3 (Mapper 4, TxROM): 8 KiB PRG banking, 1 KiB CHR banking,
/// PRG RAM protection, dynamic mirroring, and scanline IRQs.
///
/// MMC3 is used by a large part of the later NES library, including
/// *Super Mario Bros. 3*. The IRQ counter is clocked by debounced PPU
/// A12 rising edges reported through [`Mapper::notify_a12_rendering`].
#[derive(Clone, Serialize, Deserialize)]
pub struct Mmc3 {
    prg_rom: Vec<u8>,
    chr: Vec<u8>,
    chr_is_ram: bool,
    #[serde(with = "BigArray")]
    prg_ram: [u8; 8192],
    bank_select: u8,
    registers: [u8; 8],
    mirroring: Mirroring,
    prg_ram_enable: bool,
    prg_ram_write_protect: bool,
    irq_latch: u8,
    irq_counter: u8,
    irq_reload_flag: bool,
    irq_enabled: bool,
    irq_pending: bool,
    last_a12: bool,
    /// PPU master-clock value (4 units per dot) captured when A12
    /// last fell to 0. Zero means "A12 is currently high / not yet
    /// observed low". A rising edge only clocks the counter once A12
    /// has stayed low for at least [`A12_FILTER_CYCLES`].
    a12_low_cycle: u64,
    /// Absent from older saves, which are all Sharp's.
    #[serde(with = "crate::snapshot_layout::mmc3_variant")]
    variant: Variant,
}

/// Minimum time A12 must remain low before a rising edge is allowed
/// to clock the IRQ counter, in PPU master-clock units (4 per dot).
/// Set to 10 dots, matching Mesen's `A12Watcher` `minDelay = 10`.
/// This rejects the rapid A12 toggles produced by the per-sprite
/// garbage nametable fetches (A12 low only ~4 dots) while still
/// counting the one clean rise per scanline and the long
/// `$2006`-driven toggles the blargg `mmc3_test` suite uses.
const A12_FILTER_CYCLES: u64 = 40;

impl Mmc3 {
    /// Construct a Sharp MMC3 from parsed iNES payloads.
    ///
    /// Empty CHR data means CHR RAM, allocated as an 8 KiB window.
    #[must_use]
    pub fn new(prg_rom: Vec<u8>, chr_data: Vec<u8>) -> Self {
        Self::with_chip(prg_rom, chr_data, Mmc3Chip::Sharp)
    }

    /// Construct the board with a given chip, as [`Self::new`] otherwise.
    #[must_use]
    pub fn with_chip(prg_rom: Vec<u8>, chr_data: Vec<u8>, chip: Mmc3Chip) -> Self {
        let chr_is_ram = chr_data.is_empty();
        let chr = if chr_is_ram {
            vec![0u8; 8192]
        } else {
            chr_data
        };
        Self {
            prg_rom,
            chr,
            chr_is_ram,
            prg_ram: [0; 8192],
            bank_select: 0,
            registers: [0; 8],
            mirroring: Mirroring::Vertical,
            prg_ram_enable: true,
            prg_ram_write_protect: false,
            irq_latch: 0,
            irq_counter: 0,
            irq_reload_flag: false,
            irq_enabled: false,
            irq_pending: false,
            last_a12: false,
            a12_low_cycle: 0,
            variant: Variant {
                chip,
                mmc6_ram_control: 0,
            },
        }
    }

    /// The chip on the board.
    #[must_use]
    pub fn chip(&self) -> Mmc3Chip {
        self.variant.chip
    }

    fn is_mmc6(&self) -> bool {
        self.variant.chip == Mmc3Chip::Mmc6
    }

    /// The MMC6's enables for the half of its RAM at `addr`: bit 1 to read,
    /// bit 0 to write.
    fn mmc6_ram_enables(&self, addr: u16) -> u8 {
        let upper = addr & 0x0200 != 0;
        self.variant.mmc6_ram_control >> (if upper { 6 } else { 4 }) & 3
    }

    fn prg_8k_count(&self) -> usize {
        (self.prg_rom.len() / 8192).max(1)
    }

    fn second_last_prg_bank(&self) -> usize {
        self.prg_8k_count().saturating_sub(2)
    }

    fn last_prg_bank(&self) -> usize {
        self.prg_8k_count() - 1
    }

    fn read_prg_8k(&self, bank: usize, offset: usize) -> u8 {
        let bank = bank % self.prg_8k_count();
        self.prg_rom[bank * 8192 + offset]
    }

    fn chr_1k_bank(&self, addr: u16) -> usize {
        let slot = (usize::from(addr) & 0x1FFF) >> 10;
        if self.bank_select & 0x80 != 0 {
            match slot {
                0 => usize::from(self.registers[2]),
                1 => usize::from(self.registers[3]),
                2 => usize::from(self.registers[4]),
                3 => usize::from(self.registers[5]),
                4 => usize::from(self.registers[0] & 0xFE),
                5 => usize::from(self.registers[0] | 1),
                6 => usize::from(self.registers[1] & 0xFE),
                7 => usize::from(self.registers[1] | 1),
                _ => unreachable!(),
            }
        } else {
            match slot {
                0 => usize::from(self.registers[0] & 0xFE),
                1 => usize::from(self.registers[0] | 1),
                2 => usize::from(self.registers[1] & 0xFE),
                3 => usize::from(self.registers[1] | 1),
                4 => usize::from(self.registers[2]),
                5 => usize::from(self.registers[3]),
                6 => usize::from(self.registers[4]),
                7 => usize::from(self.registers[5]),
                _ => unreachable!(),
            }
        }
    }

    fn chr_index(&self, addr: u16) -> usize {
        let offset = usize::from(addr) & 0x03FF;
        (self.chr_1k_bank(addr) * 1024 + offset) % self.chr.len()
    }

    fn update_a12(&mut self, a12_high: bool, ppu_cycle: u64) {
        if a12_high {
            // Rising edge: clock the counter only if A12 was observed
            // low for long enough (the hardware filter). `a12_low_cycle
            // == 0` means we never saw the matching fall, so ignore.
            if !self.last_a12
                && self.a12_low_cycle != 0
                && ppu_cycle.saturating_sub(self.a12_low_cycle) >= A12_FILTER_CYCLES
            {
                self.clock_irq_counter();
            }
            self.a12_low_cycle = 0;
        } else if self.a12_low_cycle == 0 {
            // Falling edge (or first low): remember when A12 went low.
            // Bias 0 → 1 so it never collides with the "unset" sentinel.
            self.a12_low_cycle = ppu_cycle.max(1);
        }
        self.last_a12 = a12_high;
    }

    fn clock_irq_counter(&mut self) {
        // An NEC chip does not interrupt when a counter that had already run
        // out is reloaded with 0.
        let may_interrupt =
            self.variant.chip != Mmc3Chip::Nec || self.irq_counter != 0 || self.irq_reload_flag;
        if self.irq_counter == 0 || self.irq_reload_flag {
            self.irq_counter = self.irq_latch;
            self.irq_reload_flag = false;
        } else {
            self.irq_counter -= 1;
        }

        if self.irq_counter == 0 && self.irq_enabled && may_interrupt {
            self.irq_pending = true;
        }
    }
}

impl PpuCartridge for Mmc3 {
    fn chr_read(&mut self, addr: u16) -> u8 {
        self.chr[self.chr_index(addr)]
    }

    fn chr_write(&mut self, addr: u16, value: u8) {
        if self.chr_is_ram {
            let index = self.chr_index(addr);
            self.chr[index] = value;
        }
    }

    fn mirroring(&self) -> Mirroring {
        self.mirroring
    }

    fn notify_a12_rendering(&mut self, a12_high: bool, ppu_cycle: u64) {
        self.update_a12(a12_high, ppu_cycle);
    }
}

impl Mapper for Mmc3 {
    fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            // A half that is not enabled reads as 0 if the other half is. If
            // neither is, `leaves_cpu_bus_open` answers.
            0x6000..=0x7FFF if self.is_mmc6() => {
                if addr >= 0x7000 && self.mmc6_ram_enables(addr) & 2 != 0 {
                    self.prg_ram[usize::from(addr) % MMC6_RAM_SIZE]
                } else {
                    0
                }
            }
            0x6000..=0x7FFF if self.prg_ram_enable => self.prg_ram[usize::from(addr - 0x6000)],
            0x8000..=0x9FFF => {
                let offset = usize::from(addr - 0x8000);
                if self.bank_select & 0x40 == 0 {
                    self.read_prg_8k(usize::from(self.registers[6] & 0x3F), offset)
                } else {
                    self.read_prg_8k(self.second_last_prg_bank(), offset)
                }
            }
            0xA000..=0xBFFF => {
                let offset = usize::from(addr - 0xA000);
                self.read_prg_8k(usize::from(self.registers[7] & 0x3F), offset)
            }
            0xC000..=0xDFFF => {
                let offset = usize::from(addr - 0xC000);
                if self.bank_select & 0x40 == 0 {
                    self.read_prg_8k(self.second_last_prg_bank(), offset)
                } else {
                    self.read_prg_8k(usize::from(self.registers[6] & 0x3F), offset)
                }
            }
            0xE000..=0xFFFF => {
                let offset = usize::from(addr - 0xE000);
                self.read_prg_8k(self.last_prg_bank(), offset)
            }
            _ => 0,
        }
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        match addr {
            // The write enable does nothing without the read enable.
            0x6000..=0x7FFF if self.is_mmc6() => {
                if addr >= 0x7000 && self.mmc6_ram_enables(addr) == 3 {
                    self.prg_ram[usize::from(addr) % MMC6_RAM_SIZE] = value;
                }
            }
            0x6000..=0x7FFF if self.prg_ram_enable && !self.prg_ram_write_protect => {
                self.prg_ram[usize::from(addr - 0x6000)] = value;
            }
            0x8000..=0x9FFF if addr & 1 == 0 => {
                self.bank_select = value;
                // The MMC6 holds $A001 at 0 while bit 5 turns its RAM off.
                if value & 0x20 == 0 {
                    self.variant.mmc6_ram_control = 0;
                }
            }
            0x8000..=0x9FFF => {
                let register = usize::from(self.bank_select & 0x07);
                self.registers[register] = value;
            }
            0xA000..=0xBFFF if addr & 1 == 0 => {
                self.mirroring = if value & 1 == 0 {
                    Mirroring::Vertical
                } else {
                    Mirroring::Horizontal
                };
            }
            0xA000..=0xBFFF if self.is_mmc6() => {
                if self.bank_select & 0x20 != 0 {
                    self.variant.mmc6_ram_control = value;
                }
            }
            0xA000..=0xBFFF => {
                self.prg_ram_write_protect = value & 0x40 != 0;
                self.prg_ram_enable = value & 0x80 != 0;
            }
            0xC000..=0xDFFF if addr & 1 == 0 => self.irq_latch = value,
            0xC000..=0xDFFF => self.irq_reload_flag = true,
            0xE000..=0xFFFF if addr & 1 == 0 => {
                self.irq_enabled = false;
                self.irq_pending = false;
            }
            0xE000..=0xFFFF => self.irq_enabled = true,
            _ => {}
        }
    }

    /// The MMC6 has nothing at `$6000-$6FFF`, and lets go of the rest when
    /// neither half of its RAM is enabled for reading.
    fn leaves_cpu_bus_open(&self, addr: u16) -> bool {
        self.is_mmc6()
            && (addr < 0x7000 || addr < 0x8000 && self.variant.mmc6_ram_control & 0xA0 == 0)
    }

    fn irq_pending(&self) -> bool {
        self.irq_pending
    }

    /// The counter interrupts when it reaches zero, and A12's filter keeps its
    /// clocks at least [`A12_FILTER_CYCLES`] apart.
    fn quiet_cycles(&self) -> u32 {
        /// Master units in a CPU cycle on PAL, the longer.
        const CPU_UNITS: u32 = 16;
        if self.irq_pending || !self.irq_enabled {
            return u32::MAX;
        }
        let clocks_before = if self.irq_counter == 0 || self.irq_reload_flag {
            self.irq_latch
        } else {
            self.irq_counter - 1
        };
        u32::from(clocks_before) * A12_FILTER_CYCLES as u32 / CPU_UNITS
    }

    fn is_clocked(&self) -> bool {
        false
    }

    fn save_ram(&self) -> &[u8] {
        if self.is_mmc6() {
            &self.prg_ram[..MMC6_RAM_SIZE]
        } else {
            &self.prg_ram
        }
    }

    fn restore_save_ram(&mut self, bytes: &[u8]) {
        let n = bytes.len().min(self.save_ram().len());
        self.prg_ram[..n].copy_from_slice(&bytes[..n]);
    }

    fn snapshot(&self) -> MapperSnapshot {
        MapperSnapshot::Mmc3(self.clone())
    }
}
