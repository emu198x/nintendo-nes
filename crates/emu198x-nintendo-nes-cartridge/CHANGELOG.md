# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.2](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.54.1...emu198x-nintendo-nes-cartridge-v0.54.2) - 2026-12-31

### Added

- read the console a cartridge wants from its NES 2.0 header

## [0.54.1](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.54.0...emu198x-nintendo-nes-cartridge-v0.54.1) - 2026-12-31

### Fixed

- play Namco 163 channels one at a time, as the chip does
- give NEC MMC3 and MMC6 cartridges the behaviour of their own chips

## [0.54.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.53.8...emu198x-nintendo-nes-cartridge-v0.54.0) - 2026-12-29

### Fixed

- [**breaking**] Give four-screen cartridges their own nametable memory
- Let Konami interrupt counters run past 97 cycles in cycle mode

### Performance

- Run the NES with 35-60% less processor time

## [0.53.8](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.53.7...emu198x-nintendo-nes-cartridge-v0.53.8) - 2026-12-28

### Fixed

- load older saved states of MMC5 games

## [0.53.7](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.53.6...emu198x-nintendo-nes-cartridge-v0.53.7) - 2026-12-28

### Fixed

- deliver MMC5 scanline interrupts during rendering

## [0.53.6](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.53.5...emu198x-nintendo-nes-cartridge-v0.53.6) - 2026-12-28

### Fixed

- use the correct MMC5 CHR banks for sprites and backgrounds

## [0.53.5](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.53.4...emu198x-nintendo-nes-cartridge-v0.53.5) - 2026-12-24

### Added

- tell the debugger which PRG bank is switched in

## [0.53.4](https://github.com/emu198x/nintendo-nes/compare/emu198x-nintendo-nes-cartridge-v0.53.3...emu198x-nintendo-nes-cartridge-v0.53.4) - 2026-12-22

### Fixed

- *(nintendo-nes-cartridge)* refuse to export a disk that would read back wrong

### Changed

- First release under the `emu198x-nintendo-nes-cartridge` name. Until now the crate was
  `nintendo-nes-cartridge`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-nintendo-nes-ines-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Fix more clippy lints from Rust 1.95.0
- Split NES iNES file into per-mapper modules
- Improve NES MMC5 audio and IRQ accuracy
- Add first-pass NES MMC5 mapper support
- Add NES VRC2a and Action 53 mappers
- Expand NES mapper and runtime coverage
- support mapper 34 NINA variant
- add Camerica mapper support
- add BxROM mapper support
- add AxROM mapper support
- add MMC3 mapper support
- add CNROM mapper support
- add MMC1 mapper support
- add UxROM mapper support
- Add fresh NES headless runtime path
