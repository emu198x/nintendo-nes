//! The published dumps of the Famicom Disk System firmware, by chip, size and
//! SHA-1.
//!
//! The names and checksums are those of MAME's ROM set `disksys`.
//! `emu198x-shell` finds a chip by them whatever its file is called, on its own
//! or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{FDS_BIOS_FIRMWARE_ID, Model};

/// The Famicom Disk System BIOS, newer revision first.
const DISK_SYSTEM: &[KnownFirmware] = &[
    KnownFirmware::new(
        FDS_BIOS_FIRMWARE_ID,
        &[DumpPart::whole(
            "rp2c33a-01a.bin",
            0x2000,
            "57fe1bdee955bb48d357e463ccbf129496930b62",
        )],
    ),
    KnownFirmware::new(
        FDS_BIOS_FIRMWARE_ID,
        &[DumpPart::whole(
            "rp2c33-01.bin",
            0x2000,
            "af5af53f66982e749643fdf8b2acbb7d4d3ed229",
        )],
    ),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::NesNtsc => DISK_SYSTEM,
        Model::NesPal | Model::NesDendy => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x2000, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
