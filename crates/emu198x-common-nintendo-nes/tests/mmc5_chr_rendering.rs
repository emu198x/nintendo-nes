use emu198x_common_nintendo_nes::Nes;
use emu198x_nintendo_nes_cartridge::Mmc5;

#[test]
fn mmc5_renders_background_and_sprite_from_different_chr_banks() {
    let mut chr = vec![0; 8 * 1024];
    // At the same tile address, bank 1 supplies colour 1 and bank 2
    // supplies colour 2. Give the sprite both tiles of its 8x16 pattern.
    for tile in [0, 16] {
        chr[1024 + tile..1024 + tile + 8].fill(0xff);
        chr[2048 + tile + 8..2048 + tile + 16].fill(0xff);
    }
    let mut nes = idle_mmc5(chr);
    nes.run_frame();

    nes.poke(0x5101, 3);
    nes.poke(0x5120, 1);
    nes.poke(0x5128, 2);
    let ppu = &mut nes.ppu;
    let mapper = nes.mapper.as_mut();
    ppu.cpu_write(0x2006, 0x3f, mapper);
    ppu.cpu_write(0x2006, 0x00, mapper);
    for value in [0x0f, 0x11, 0x22] {
        ppu.cpu_write(0x2007, value, mapper);
    }
    ppu.cpu_write(0x2006, 0x3f, mapper);
    ppu.cpu_write(0x2006, 0x11, mapper);
    ppu.cpu_write(0x2007, 0x13, mapper);
    ppu.cpu_write(0x2007, 0x24, mapper);
    ppu.cpu_write(0x2003, 0, mapper);
    for value in [39, 0, 0, 48].into_iter().chain([0xf0; 252]) {
        ppu.cpu_write(0x2004, value, mapper);
    }
    ppu.cpu_write(0x2006, 0, mapper);
    ppu.cpu_write(0x2006, 0, mapper);
    ppu.cpu_write(0x2000, 0x20, mapper);
    ppu.cpu_write(0x2001, 0x1e, mapper);

    for (register, bank) in [(0x5128, 2), (0x5120, 1)] {
        nes.poke(register, bank);
        nes.run_frame();
        let colours = nes.ppu.signal_codes();
        assert_eq!(colours[42 * 256 + 100], 0x22, "background");
        assert_eq!(colours[42 * 256 + 48], 0x13, "sprite over background");
    }
}

#[test]
fn mmc5_scanline_irq_survives_sprite_fetch_windows() {
    let mut nes = idle_mmc5(vec![0; 8 * 1024]);
    nes.run_frame();

    nes.poke(0x5203, 46);
    nes.poke(0x5204, 0x80);
    nes.ppu.cpu_write(0x2001, 0x18, nes.mapper.as_mut());
    // Start the measured frame with rendering enabled for its pre-render line.
    nes.run_frame();
    for _ in 0..46 * 341 {
        nes.tick();
        assert!(
            !nes.mapper.irq_pending(),
            "early IRQ on line {}",
            nes.ppu.scanline()
        );
    }
    assert_eq!(nes.ppu.scanline(), 46);

    for _ in 0..8 {
        nes.tick();
    }
    assert!(nes.mapper.irq_pending(), "missing IRQ on line 46");
    assert_eq!(nes.mapper.cpu_read_side_effect(0x5204) & 0xc0, 0xc0);
    assert!(!nes.mapper.irq_pending());
}

fn idle_mmc5(chr: Vec<u8>) -> Nes {
    let mut prg = vec![0xea; 32 * 1024];
    let vector = prg.len() - 4;
    prg[vector..vector + 2].copy_from_slice(&0xe000u16.to_le_bytes());
    let stop = prg.len() - 8192;
    prg[stop..stop + 3].copy_from_slice(&[0x4c, 0x00, 0xe0]); // JMP $E000
    Nes::new(Box::new(Mmc5::new(prg, chr)))
}
