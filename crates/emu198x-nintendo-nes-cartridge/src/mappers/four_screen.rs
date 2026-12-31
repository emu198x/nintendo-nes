//! Four-screen memory: a board that adds nametable RAM of its own.

use crate::mapper::{DiskDrive, Mapper, Mirroring, PpuCartridge, PrgWindow};
use crate::snapshot::{MapperSnapshot, mapper_from_snapshot};
use emu198x_ricoh_ppu_2c02::PatternFetch;

/// The nametable RAM on the cartridge.
pub(crate) const VRAM_SIZE: usize = 2048;

/// Another board with 2 KiB of nametable RAM beside it.
///
/// The console has RAM for two nametables, and most boards mirror them to
/// fill all four places. A four-screen cartridge brings RAM for the other
/// two, so the four are all different. *Gauntlet* and *Rad Racer II* add it
/// to an MMC3, whose own mirroring control then does nothing.
///
/// `$2000-$27FF` stays in the console's RAM and `$2800-$2FFF` is the
/// cartridge's. Everything else goes to the board inside.
pub struct FourScreen {
    board: Box<dyn Mapper>,
    vram: [u8; VRAM_SIZE],
}

impl FourScreen {
    /// Add nametable RAM to `board`.
    #[must_use]
    pub fn new(board: Box<dyn Mapper>) -> Self {
        Self {
            board,
            vram: [0; VRAM_SIZE],
        }
    }

    pub(crate) fn from_snapshot(board: MapperSnapshot, vram: [u8; VRAM_SIZE]) -> Self {
        Self {
            board: mapper_from_snapshot(board),
            vram,
        }
    }

    /// Where a nametable address falls in the cartridge's RAM, if it does.
    fn vram_index(addr: u16) -> Option<usize> {
        (addr & 0x0800 != 0).then_some(usize::from(addr & 0x07FF))
    }
}

impl PpuCartridge for FourScreen {
    fn chr_read(&mut self, addr: u16) -> u8 {
        self.board.chr_read(addr)
    }

    fn chr_read_rendering(&mut self, addr: u16, fetch: PatternFetch) -> u8 {
        self.board.chr_read_rendering(addr, fetch)
    }

    fn notify_ppu_register_write(&mut self, addr: u16, value: u8) {
        self.board.notify_ppu_register_write(addr, value);
    }

    fn chr_write(&mut self, addr: u16, value: u8) {
        self.board.chr_write(addr, value);
    }

    fn mirroring(&self) -> Mirroring {
        Mirroring::FourScreen
    }

    fn notify_a12_rendering(&mut self, a12_high: bool, ppu_cycle: u64) {
        self.board.notify_a12_rendering(a12_high, ppu_cycle);
    }

    fn notify_ppu_read(&mut self, addr: u16, rendering: bool) {
        self.board.notify_ppu_read(addr, rendering);
    }

    fn nametable_read(&mut self, addr: u16) -> Option<u8> {
        self.nametable_peek(addr)
    }

    fn nametable_write(&mut self, addr: u16, value: u8) -> bool {
        let Some(index) = Self::vram_index(addr) else {
            return false;
        };
        self.vram[index] = value;
        true
    }
}

impl Mapper for FourScreen {
    fn prg_windows(&self) -> Vec<PrgWindow> {
        self.board.prg_windows()
    }

    fn cpu_read(&self, addr: u16) -> u8 {
        self.board.cpu_read(addr)
    }

    fn cpu_read_side_effect(&mut self, addr: u16) -> u8 {
        self.board.cpu_read_side_effect(addr)
    }

    fn cpu_read_expansion(&mut self, addr: u16) -> Option<u8> {
        self.board.cpu_read_expansion(addr)
    }

    fn leaves_cpu_bus_open(&self, addr: u16) -> bool {
        self.board.leaves_cpu_bus_open(addr)
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        self.board.cpu_write(addr, value);
    }

    fn irq_pending(&self) -> bool {
        self.board.irq_pending()
    }

    fn quiet_cycles(&self) -> u32 {
        self.board.quiet_cycles()
    }

    fn is_clocked(&self) -> bool {
        self.board.is_clocked()
    }

    fn cpu_tick(&mut self) {
        self.board.cpu_tick();
    }

    fn expansion_audio_sample(&self) -> f32 {
        self.board.expansion_audio_sample()
    }

    fn nametable_peek(&self, addr: u16) -> Option<u8> {
        Self::vram_index(addr).map(|index| self.vram[index])
    }

    fn disk_drive(&self) -> Option<&dyn DiskDrive> {
        self.board.disk_drive()
    }

    fn disk_drive_mut(&mut self) -> Option<&mut dyn DiskDrive> {
        self.board.disk_drive_mut()
    }

    fn snapshot(&self) -> MapperSnapshot {
        MapperSnapshot::FourScreen {
            board: Box::new(self.board.snapshot()),
            vram: self.vram,
        }
    }

    fn save_ram(&self) -> &[u8] {
        self.board.save_ram()
    }

    fn restore_save_ram(&mut self, bytes: &[u8]) {
        self.board.restore_save_ram(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_ines;
    use emu198x_ricoh_ppu_2c02::Ppu;

    /// An image with one PRG and one CHR bank, filled so banks differ.
    fn image(mapper: u8, flags: u8) -> Vec<u8> {
        let mut rom = b"NES\x1A\x02\x01".to_vec();
        rom.extend([mapper << 4 | flags, mapper & 0xF0]);
        rom.resize(16, 0);
        rom.extend((0..0x8000).map(|i: u32| (i >> 13) as u8));
        rom.extend((0..0x2000).map(|i: u32| (i >> 10) as u8));
        rom
    }

    fn access(ppu: &mut Ppu, board: &mut dyn Mapper, addr: u16) {
        ppu.cpu_read(0x2002, board);
        ppu.cpu_write(0x2006, (addr >> 8) as u8, board);
        ppu.cpu_write(0x2006, addr as u8, board);
    }

    #[test]
    fn all_four_nametables_are_different() {
        for mapper in [0, 2, 3, 4, 11, 66, 71] {
            let mut board = parse_ines(&image(mapper, 0x08))
                .expect("a cartridge")
                .mapper;
            let mut ppu = Ppu::new();
            // The MMC3's mirroring register must make no difference.
            if mapper == 4 {
                board.cpu_write(0xA000, 1);
            }
            for table in 0..4_u8 {
                access(
                    &mut ppu,
                    board.as_mut(),
                    0x2000 + u16::from(table) * 0x400 + 5,
                );
                ppu.cpu_write(0x2007, 0x40 + table, board.as_mut());
            }
            let mut board = mapper_from_snapshot(board.snapshot());
            for table in 0..4_u8 {
                access(
                    &mut ppu,
                    board.as_mut(),
                    0x2000 + u16::from(table) * 0x400 + 5,
                );
                ppu.cpu_read(0x2007, board.as_mut());
                assert_eq!(
                    ppu.cpu_read(0x2007, board.as_mut()),
                    0x40 + table,
                    "mapper {mapper}, nametable {table}"
                );
            }
        }
    }

    #[test]
    fn the_board_inside_still_works() {
        let mut board = parse_ines(&image(4, 0x08)).expect("a cartridge").mapper;
        for (addr, value) in [(0x8000, 6), (0x8001, 2), (0x8000, 2), (0x8001, 5)] {
            board.cpu_write(addr, value);
        }
        assert_eq!(board.cpu_read(0x8000), 2);
        assert_eq!(board.chr_read(0x1000), 5);
        board.cpu_write(0x6000, 0x5A);
        assert_eq!(board.save_ram()[0], 0x5A);
        // Two clocks of the interrupt counter, from a latch of 1.
        for (addr, value) in [(0xC000, 1), (0xC001, 0), (0xE001, 0)] {
            board.cpu_write(addr, value);
        }
        for clock in 1..=2 {
            assert!(!board.irq_pending());
            board.notify_a12_rendering(false, clock * 1_000);
            board.notify_a12_rendering(true, clock * 1_000 + 500);
        }
        assert!(board.irq_pending());
    }

    #[test]
    fn only_a_four_screen_header_adds_memory() {
        for flags in [0x00, 0x01] {
            let mut board = parse_ines(&image(4, flags)).expect("a cartridge").mapper;
            assert_eq!(board.nametable_read(0x2800), None);
            assert!(!board.nametable_write(0x2800, 1));
        }
    }
}
