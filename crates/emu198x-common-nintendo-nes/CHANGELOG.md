# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.55.2](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.55.1...emu198x-common-nintendo-nes-v0.55.2) - 2027-01-01

### Added

- give the console a Power Pad

## [0.55.1](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.55.0...emu198x-common-nintendo-nes-v0.55.1) - 2026-12-31

### Fixed

- stop saved states and memory growing while a game plays

## [0.55.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.54.2...emu198x-common-nintendo-nes-v0.55.0) - 2026-12-31

### Added

- [**breaking**] add the Dendy's timing to the shared board

## [0.54.2](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.54.1...emu198x-common-nintendo-nes-v0.54.2) - 2026-12-31

### Fixed

- *(runtime)* say which console a refused save came from

## [0.54.1](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.54.0...emu198x-common-nintendo-nes-v0.54.1) - 2026-12-31

### Added

- play Arkanoid with its own controller

### Fixed

- play Namco 163 channels one at a time, as the chip does
- give NEC MMC3 and MMC6 cartridges the behaviour of their own chips

## [0.54.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.53.8...emu198x-common-nintendo-nes-v0.54.0) - 2026-12-29

### Performance

- Run the NES with 35-60% less processor time

### Dependencies

- [**breaking**] moved to emu198x-nintendo-nes-cartridge 0.54.0

## [0.53.8](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.53.7...emu198x-common-nintendo-nes-v0.53.8) - 2026-12-28

### Dependencies

- updated the following local packages: emu198x-nintendo-nes-cartridge

## [0.53.7](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.53.6...emu198x-common-nintendo-nes-v0.53.7) - 2026-12-28

### Fixed

- deliver MMC5 scanline interrupts during rendering

## [0.53.6](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.53.5...emu198x-common-nintendo-nes-v0.53.6) - 2026-12-28

### Fixed

- use the correct MMC5 CHR banks for sprites and backgrounds

## [0.53.5](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.53.4...emu198x-common-nintendo-nes-v0.53.5) - 2026-12-24

### Dependencies

- updated the following local packages: emu198x-nintendo-nes-cartridge

## [0.53.4](https://github.com/emu198x/nintendo-nes/compare/emu198x-common-nintendo-nes-v0.53.3...emu198x-common-nintendo-nes-v0.53.4) - 2026-12-22

### Fixed

- *(nintendo-nes-cartridge)* refuse to export a disk that would read back wrong

### Changed

- First release under the `emu198x-common-nintendo-nes` name. Until now the crate was
  `common-nintendo-nes`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/common-nintendo-nes-v0.2.0) - 2026-06-04

### Added

- *(nes)* document PPU overscan, expose 256 × 224 TV-visible helper
- *(nes)* implement CPU bus open bus + unmap \$4020-\$5FFF
- *(nes,apu)* Apu::soft_reset + raise sweep tick cap to 150M
- *(nes)* soft reset + sweep $81-protocol handling
- grade blargg's on-screen-result PPU tests

### Fixed

- *(6502+nes)* cold-boot SP = \$00, sweep cooldowns post-reset
- mask unimplemented sprite-attribute bits on OAM write
- route OAM DMA writes through OAMADDR
- repair the nestest full-run harness setup

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- *(nes)* reclassify test_ppu_read_buffer.nes as VISUAL after walking its boot
- *(nes)* probe harness for blargg_nes_cpu_test5 advancing CRC
- *(nes)* classify volumes.nes as visual
- *(nes)* bump per-ROM tick budget to 200M
- *(nes)* raise settle threshold to 10M ticks
- *(nes)* widen sweep to 11 more blargg suites (155 ROMs total)
- *(nes)* classify silent-on-pass DMC tests as visual
- docs(nes) + test(nes): official.nes investigation + sweep classifier
- *(nes)* document the MAX_TICKS dead-end
- *(nes)* nametable text grader (Passed / Failed)
- *(nes)* clippy clean (collapse if-let, use contains)
- *(nes)* classify visual demos as Verdict::Visual
- *(nes)* multi-protocol sweep grader ($F8 / $F0 settle)
- *(nes)* Phase 4 — CPU cycle phase split + PPU NMI realignment
- *(nes)* Phase 3 — machine drives PPU via run(target)
- *(nes)* Phase 2 — internal_master_clock at 4× resolution
- NES test-rom sweep across untouched directories
- cargo fmt the nestest fixture_dir closure
- cargo fmt --all across the workspace
- Open Emu198x for public release
- Seam 3 (NES + C64): serde-skip audit lock + real PAL APU fidelity fix
- Seam 2 (NES + C64): host input → controller / joystick routing
- NES blargg: drop sprite_hit + sprite_overflow tests from harness
- NES Seam 1: blargg PPU harness landed (baseline 6/28 passing)
- Improve NES MMC5 audio and IRQ accuracy
- Expand NES mapper and runtime coverage
- add native apu channel controls
- Update test fixtures for 7-cycle 6502 reset + expose reset_phase
- Add fresh NES headless runtime path
