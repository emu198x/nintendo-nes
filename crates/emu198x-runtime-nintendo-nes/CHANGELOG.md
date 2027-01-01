# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.57.2](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.57.1...emu198x-runtime-nintendo-nes-v0.57.2) - 2027-01-01

### Added

- *(runtime)* press the Power Pad's buttons by number
- give the console a Power Pad

## [0.57.1](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.57.0...emu198x-runtime-nintendo-nes-v0.57.1) - 2026-12-31

### Fixed

- stop saved states and memory growing while a game plays

## [0.57.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.56.0...emu198x-runtime-nintendo-nes-v0.57.0) - 2026-12-31

### Added

- [**breaking**] add a Dendy console

## [0.56.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.55.4...emu198x-runtime-nintendo-nes-v0.56.0) - 2026-12-31

### Added

- [**breaking**] add the Dendy's timing to the shared board

## [0.55.4](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.55.3...emu198x-runtime-nintendo-nes-v0.55.4) - 2026-12-31

### Added

- read the console a cartridge wants from its NES 2.0 header

### Fixed

- *(runtime)* say which console a refused save came from

## [0.55.3](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.55.2...emu198x-runtime-nintendo-nes-v0.55.3) - 2026-12-31

### Added

- play Arkanoid with its own controller

### Fixed

- play Namco 163 channels one at a time, as the chip does
- give NEC MMC3 and MMC6 cartridges the behaviour of their own chips

## [0.55.2](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.55.1...emu198x-runtime-nintendo-nes-v0.55.2) - 2026-12-30

### Added

- *(runtime)* let hosts see which cartridge is in the console

## [0.55.1](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.55.0...emu198x-runtime-nintendo-nes-v0.55.1) - 2026-12-30

### Performance

- run the NES with a tenth less processor time

## [0.55.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.54.4...emu198x-runtime-nintendo-nes-v0.55.0) - 2026-12-29

### Dependencies

- [**breaking**] updated the following local packages: emu198x-nintendo-nes-cartridge, emu198x-common-nintendo-nes, emu198x-machine-nintendo-nes-ntsc, emu198x-machine-nintendo-nes-pal

## [0.54.4](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.54.3...emu198x-runtime-nintendo-nes-v0.54.4) - 2026-12-28

### Fixed

- load older saved states of MMC5 games

## [0.54.3](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.54.2...emu198x-runtime-nintendo-nes-v0.54.3) - 2026-12-28

### Dependencies

- updated the following local packages: emu198x-nintendo-nes-cartridge, emu198x-common-nintendo-nes, emu198x-machine-nintendo-nes-ntsc, emu198x-machine-nintendo-nes-pal

## [0.54.2](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.54.1...emu198x-runtime-nintendo-nes-v0.54.2) - 2026-12-28

### Dependencies

- updated the following local packages: emu198x-nintendo-nes-cartridge, emu198x-common-nintendo-nes, emu198x-machine-nintendo-nes-ntsc, emu198x-machine-nintendo-nes-pal

## [0.54.1](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.54.0...emu198x-runtime-nintendo-nes-v0.54.1) - 2026-12-24

### Added

- tell the debugger which PRG bank is switched in

## [0.54.0](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.53.4...emu198x-runtime-nintendo-nes-v0.54.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

## [0.53.4](https://github.com/emu198x/nintendo-nes/compare/emu198x-runtime-nintendo-nes-v0.53.3...emu198x-runtime-nintendo-nes-v0.53.4) - 2026-12-22

### Dependencies

- updated the following local packages: emu198x-nintendo-nes-cartridge, emu198x-common-nintendo-nes, emu198x-machine-nintendo-nes-ntsc, emu198x-machine-nintendo-nes-pal

### Changed

- First release under the `emu198x-runtime-nintendo-nes` name. Until now the crate was
  `runtime-nintendo-nes`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-nintendo-nes-v0.2.0) - 2026-06-04

### Added

- *(nes)* flesh out MCP server with 11 NES-specific tools
- sub-frame tick step for cycle-exact MCP debugging
- NES PPU-state debugging queries for the blargg/MCP surface

### Fixed

- NES NMI edge detection on an instruction's final cycle

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- cargo fmt --all across the workspace
- Open Emu198x for public release
- Seam 5 (NES + C64): boot invariant suite extensions
- Seam 2 (NES + C64): host input → controller / joystick routing
- Update Unclean/Reference asset paths to assets/
- directed-test passes across the runtime family
- Split NES runtime into queries / snapshot / input modules
- Add boot_invariants.rs for the four anchor families
- Add automated NES Blargg assertions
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
- add native apu channel controls
- normalize family profile layout and game boy contract
- Add fresh NES headless runtime path
