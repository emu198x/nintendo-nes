# nintendo-nes

The Nintendo NES family: the iNES cartridge and mapper layer, shared 2A03 and 2C02 wiring, the NTSC, PAL and Dendy consoles, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-nintendo-nes-cartridge`](crates/emu198x-nintendo-nes-cartridge) | [crates.io](https://crates.io/crates/emu198x-nintendo-nes-cartridge) |
| [`emu198x-common-nintendo-nes`](crates/emu198x-common-nintendo-nes) | [crates.io](https://crates.io/crates/emu198x-common-nintendo-nes) |
| [`emu198x-machine-nintendo-nes-ntsc`](crates/emu198x-machine-nintendo-nes-ntsc) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-nes-ntsc) |
| [`emu198x-machine-nintendo-nes-dendy`](crates/emu198x-machine-nintendo-nes-dendy) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-nes-dendy) |
| [`emu198x-machine-nintendo-nes-pal`](crates/emu198x-machine-nintendo-nes-pal) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-nes-pal) |
| [`emu198x-runtime-nintendo-nes`](crates/emu198x-runtime-nintendo-nes) | [crates.io](https://crates.io/crates/emu198x-runtime-nintendo-nes) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x NES binary, the catalogue and the browser fleet.

The runtime recognises the Famicom Disk System BIOS in MAME's `disksys` set by
checksum, so it finds it in the ROM directory as zips or loose files under any
name.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
