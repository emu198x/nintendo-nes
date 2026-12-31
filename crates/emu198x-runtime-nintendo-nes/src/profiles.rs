//! NES family profile catalogue.

use emu198x_nintendo_nes_cartridge::{Timing, nes2_header};
use emu198x_shell::{
    CapabilitySet, ClockDesc, ClockRate, Family, FirmwareRequirement, FirmwareSource, MachineId,
    MachineProfile, MediaKind, MediaSlot, ProfileId, Region, WritebackPolicy, known_capability,
};

/// The Famicom Disk System BIOS's firmware id.
pub const FDS_BIOS_FIRMWARE_ID: &str = "fds-bios";

/// The media slot a Famicom Disk System disk goes in.
pub const FDS_DISK_SLOT: &str = "disk-1";

/// Supported NES models in the fresh-workspace bootstrap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Model {
    /// Nintendo Entertainment System / Famicom NTSC baseline.
    #[default]
    NesNtsc,
    /// PAL NES, using the existing 2A07/2C07 machine timing.
    NesPal,
    /// The Dendy and similar Famicom clones for PAL televisions.
    NesDendy,
}

impl Model {
    pub const ALL: [Self; 3] = [Self::NesNtsc, Self::NesPal, Self::NesDendy];
    pub const VARIANT_IDS: [&'static str; 3] = [
        Self::NesNtsc.variant_id(),
        Self::NesPal.variant_id(),
        Self::NesDendy.variant_id(),
    ];

    #[must_use]
    pub const fn variant_id(self) -> &'static str {
        self.profile_id()
    }

    #[must_use]
    pub fn from_variant_id(id: &str) -> Option<Self> {
        match id {
            "nintendo-nes-ntsc" | "ntsc" => Some(Self::NesNtsc),
            "nintendo-nes-pal" | "pal" => Some(Self::NesPal),
            "nintendo-nes-dendy" | "dendy" => Some(Self::NesDendy),
            _ => None,
        }
    }

    /// The model a cartridge image's header asks for, if it asks for one.
    ///
    /// Only a NES 2.0 header does. An iNES header has a PAL bit, but the NESdev
    /// wiki's "INES" page says that few images set it, so it settles nothing.
    /// `None` as well for a game that runs on more than one console. A host
    /// uses its own default then, and should always prefer what its user chose.
    #[must_use]
    pub fn for_cartridge(image: &[u8]) -> Option<Self> {
        match nes2_header(image)?.timing {
            Timing::Ntsc => Some(Self::NesNtsc),
            Timing::Pal => Some(Self::NesPal),
            Timing::Dendy => Some(Self::NesDendy),
            Timing::MultiRegion => None,
        }
    }

    /// Existing host budget, in PPU dots.
    #[must_use]
    pub const fn frame_ticks(self) -> u64 {
        341 * (self.machine_region().pre_render_line() as u64 + 1)
    }

    #[must_use]
    pub const fn machine_region(self) -> emu198x_common_nintendo_nes::Region {
        match self {
            Self::NesNtsc => emu198x_common_nintendo_nes::Region::Ntsc,
            Self::NesPal => emu198x_common_nintendo_nes::Region::Pal,
            Self::NesDendy => emu198x_common_nintendo_nes::Region::Dendy,
        }
    }

    #[must_use]
    pub const fn region(self) -> Region {
        match self {
            Self::NesNtsc => Region::Ntsc,
            Self::NesPal | Self::NesDendy => Region::Pal,
        }
    }

    /// Dot rates recorded in the NES clock-topology decision.
    #[must_use]
    pub const fn ppu_dot_hz(self) -> u64 {
        match self {
            Self::NesNtsc => 5_369_318,
            Self::NesPal | Self::NesDendy => 5_320_342,
        }
    }

    /// Stable machine-local model identifier.
    #[must_use]
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::NesNtsc => "nintendo-nes-ntsc",
            Self::NesPal => "nintendo-nes-pal",
            Self::NesDendy => "nintendo-nes-dendy",
        }
    }

    /// Stable profile identifier.
    #[must_use]
    pub const fn profile_id(self) -> &'static str {
        self.model_id()
    }

    /// Firmware this model can use: the FDS BIOS, on the NTSC
    /// (Famicom) model only, since the Disk System never left Japan.
    #[must_use]
    pub fn firmware_sources(self) -> Vec<FirmwareSource> {
        match self {
            Self::NesNtsc => vec![FirmwareSource {
                id: FDS_BIOS_FIRMWARE_ID,
                candidates: &["disksys.rom", "fds-bios.rom"],
                optional: true,
                env_var: Some("EMU198X_FDS_BIOS"),
            }],
            Self::NesPal | Self::NesDendy => Vec::new(),
        }
    }

    /// User-facing display name.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::NesNtsc => "Nintendo NES (NTSC)",
            Self::NesPal => "Nintendo NES (PAL)",
            Self::NesDendy => "Dendy (PAL Famicom clone)",
        }
    }
}

/// Returns the initial NES family catalogue.
#[must_use]
pub fn profiles() -> Vec<MachineProfile> {
    Model::ALL.into_iter().map(profile_for).collect()
}

/// Returns the profile metadata for one NES model.
#[must_use]
pub fn profile_for(model: Model) -> MachineProfile {
    MachineProfile {
            machine_id: MachineId::from(model.model_id()),
            profile_id: ProfileId::from(model.profile_id()),
            display_name: model.display_name().into(),
            family: Family::Nes,
            region: model.region(),
            release_year: match model { Model::NesNtsc => 1985, Model::NesPal => 1986, Model::NesDendy => 1992 },
            summary: "NES NTSC/PAL/Dendy runtime with headless cartridge boot, NROM/MMC1/UxROM/CNROM/MMC3/MMC5/AxROM/Color Dreams/VRC2a/Action 53/BxROM/NINA-001/Sunsoft-4/Camerica mapper support, Famicom Disk System disks on the NTSC model, region-specific CPU/PPU/APU execution, RGBA frame output, mono audio, snapshots, and controller input.".into(),
            clock: ClockDesc::new("ppu-dot", ClockRate::from_hz(model.ppu_dot_hz())),
            firmware: match model {
                Model::NesNtsc => vec![FirmwareRequirement::new(
                    FDS_BIOS_FIRMWARE_ID,
                    "Famicom Disk System BIOS (8 KB) — optional, needed for disks",
                    true,
                )],
                Model::NesPal | Model::NesDendy => vec![],
            },
            media_slots: media_slots(model),
            capabilities: CapabilitySet::with_all([
                known_capability(emu198x_shell::capability::ids::AUDIO_OUTPUT),
                known_capability("variant-switch"),
                known_capability("controller-input"),
                known_capability("scripted-input"),
                known_capability("snapshot-export"),
                known_capability("snapshot-import"),
            ]),
    }
}

fn media_slots(model: Model) -> Vec<MediaSlot> {
    let mut slots = vec![MediaSlot::new(
        "cartridge-1",
        "Cartridge Slot",
        MediaKind::Cartridge,
        false,
        WritebackPolicy::InMemoryOnly,
    )];
    if model == Model::NesNtsc {
        slots.push(MediaSlot::new(
            FDS_DISK_SLOT,
            "Famicom Disk System",
            MediaKind::Disk,
            false,
            WritebackPolicy::InMemoryOnly,
        ));
    }
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_ids_are_unique() {
        let profiles = profiles();
        let mut ids: Vec<&str> = profiles
            .iter()
            .map(|profile| profile.profile_id.as_str())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), profiles.len());
    }

    #[test]
    fn nes_profile_declares_cartridge_bootstrap_scope() {
        let profile = profile_for(Model::NesNtsc);
        assert_eq!(profile.family, Family::Nes);
        assert_eq!(profile.region, Region::Ntsc);
        assert_eq!(profile.firmware.len(), 1);
        assert!(
            profile.firmware[0].optional,
            "cartridges boot without the BIOS"
        );
        assert_eq!(profile.media_slots.len(), 2);
        assert_eq!(profile.media_slots[0].id.as_ref(), "cartridge-1");
        assert_eq!(profile.media_slots[0].kind, MediaKind::Cartridge);
        assert_eq!(profile.media_slots[1].id.as_ref(), FDS_DISK_SLOT);
        assert_eq!(profile.media_slots[1].kind, MediaKind::Disk);
        let pal = profile_for(Model::NesPal);
        assert!(pal.firmware.is_empty());
        assert_eq!(pal.media_slots.len(), 1);
    }

    /// A cartridge image with these header bytes 7 to 15.
    fn image(tail: [u8; 9]) -> Vec<u8> {
        let mut data = b"NES\x1a\x01\x00\x00".to_vec();
        data.extend(tail);
        data.resize(16 + 16384, 0);
        data
    }

    #[test]
    fn a_nes2_header_chooses_the_model() {
        for (timing, model) in [
            (0, Some(Model::NesNtsc)),
            (1, Some(Model::NesPal)),
            (2, None),
            (3, Some(Model::NesDendy)),
        ] {
            let image = image([0x08, 0, 0, 0, 0, timing, 0, 0, 0]);
            assert_eq!(Model::for_cartridge(&image), model, "timing {timing}");
        }
    }

    #[test]
    fn other_images_leave_the_model_to_the_host() {
        // iNES with its PAL bit set, and text over an old header.
        assert_eq!(
            Model::for_cartridge(&image([0, 0, 1, 0, 0, 0, 0, 0, 0])),
            None
        );
        assert_eq!(Model::for_cartridge(&image(*b"DiskDude!")), None);
        assert_eq!(Model::for_cartridge(b"FDS\x1a"), None);
    }
}
