//! Postcard-encoded snapshot envelope for the NES runtime.
//!
//! Splits the snapshot/restore plumbing out of `runtime.rs` so the
//! versioned envelope and the encode/decode machinery have one home.
//! `MachineCore::snapshot` and `MachineCore::restore` are thin
//! delegators that call into [`encode`] and [`decode`].

use crate::Nes;
use emu198x_common_nintendo_nes::NesSnapshot;
use emu198x_nintendo_nes_cartridge::snapshot_layout::{
    with_layout_before_mmc3_chips, with_layout_before_mmc5_ppu_settings,
    with_layout_before_namco_163_filter,
};
use emu198x_shell::{MachineCore, MachineError, MachineTime};
use serde::{Deserialize, Serialize};

use crate::Model;
use crate::runtime::NesRuntime;

/// Version 8 keeps the Power Pad. Version 7 added the Arkanoid controller,
/// version 6 the filter on the Namco 163's sound, version 5 which chip an MMC3
/// is, and version 4 the PPU settings MMC5 snoops.
const SNAPSHOT_VERSION: u16 = 8;

/// The oldest version that can be restored. Version 3 retains the CPU
/// open-bus latch; in older saves it is unrecoverable.
const OLDEST_SNAPSHOT_VERSION: u16 = 3;

/// Persistable NES runtime envelope. Wraps the machine's chip
/// snapshot (when present) with the surrounding runtime context
/// (time, cartridge mapper id, cartridge bytes for replay).
#[derive(Serialize)]
struct NesRuntimeSnapshotRefV1<'a> {
    version: u16,
    time: u64,
    cartridge_mapper: Option<u16>,
    cartridge_bytes: Option<&'a [u8]>,
    machine: Option<NesSnapshot>,
}

#[derive(Deserialize)]
struct NesRuntimeSnapshotV1 {
    version: u16,
    time: u64,
    cartridge_mapper: Option<u16>,
    cartridge_bytes: Option<Vec<u8>>,
    machine: Option<NesSnapshot>,
}

/// Encode a runtime as postcard bytes. Caller-side error type is
/// [`MachineError::InvalidSnapshot`] with the postcard reason.
pub(crate) fn encode(runtime: &NesRuntime) -> Result<Vec<u8>, MachineError> {
    postcard::to_allocvec(&NesRuntimeSnapshotRefV1 {
        version: SNAPSHOT_VERSION,
        time: runtime.time().get(),
        cartridge_mapper: runtime.cartridge_mapper(),
        cartridge_bytes: runtime.cartridge_bytes(),
        machine: runtime.machine().map(Nes::snapshot),
    })
    .map_err(|reason| MachineError::InvalidSnapshot {
        reason: format!("encode failed: {reason}"),
    })
}

/// Decode postcard bytes into a runtime. Validates the version and
/// restores the machine state, the cartridge bytes / mapper, and the
/// time stamp atomically.
pub(crate) fn decode(runtime: &mut NesRuntime, bytes: &[u8]) -> Result<(), MachineError> {
    // Inspect only the version prefix before attempting the changed payload.
    let (version, _): (u16, _) =
        postcard::take_from_bytes(bytes).map_err(|reason| MachineError::InvalidSnapshot {
            reason: format!("decode failed: {reason}"),
        })?;
    if !(OLDEST_SNAPSHOT_VERSION..=SNAPSHOT_VERSION).contains(&version) {
        return Err(MachineError::InvalidSnapshot {
            reason: format!(
                "unsupported NES snapshot version {version}; expected {OLDEST_SNAPSHOT_VERSION} to {SNAPSHOT_VERSION}"
            ),
        });
    }
    let before_ppu_settings = version < 4;
    // The Arkanoid controller and the Power Pad are the last things in a save,
    // and a zero for each says there is none.
    let absent: &[u8] = match version {
        ..7 => &[0, 0],
        7 => &[0],
        _ => &[],
    };
    let bytes = &[bytes, absent].concat();
    let decode = || postcard::from_bytes::<NesRuntimeSnapshotV1>(bytes);
    let before_6 = || with_layout_before_namco_163_filter(decode);
    let before_5 = || with_layout_before_mmc3_chips(before_6);
    let snapshot = match version {
        3 => with_layout_before_mmc5_ppu_settings(before_5),
        4 => before_5(),
        5 => before_6(),
        _ => decode(),
    };
    let snapshot = snapshot.map_err(|reason| MachineError::InvalidSnapshot {
        reason: format!("decode failed: {reason}"),
    })?;
    debug_assert_eq!(snapshot.version, version);

    let model = runtime.model();
    if let Some(state) = &snapshot.machine
        && state.region() != model.machine_region()
    {
        let saved = Model::ALL
            .into_iter()
            .find(|saved| saved.machine_region() == state.region())
            .map_or("another", Model::profile_id);
        return Err(MachineError::InvalidSnapshot {
            reason: format!(
                "it was saved on {saved}, and this is {}; choose that model to load it",
                model.profile_id()
            ),
        });
    }
    let mut machine = snapshot
        .machine
        .map(|state| Nes::from_snapshot(state, model.machine_region()))
        .transpose()
        .map_err(|reason| MachineError::InvalidSnapshot {
            reason: reason.into(),
        })?;
    if before_ppu_settings && let Some(machine) = &mut machine {
        // The PPU has the same settings, so a cartridge that snoops them can
        // be told again.
        let (ctrl, mask) = (machine.ppu().ctrl(), machine.ppu().mask());
        let mapper = machine.mapper_mut();
        mapper.notify_ppu_register_write(0x2000, ctrl);
        mapper.notify_ppu_register_write(0x2001, mask);
    }

    runtime.set_time(MachineTime::new(snapshot.time));
    runtime.set_cartridge_bytes(snapshot.cartridge_bytes);
    runtime.set_cartridge_mapper(snapshot.cartridge_mapper);
    runtime.set_machine(machine);
    runtime.refresh_rgba_framebuffer();
    Ok(())
}

#[cfg(test)]
mod fidelity_tests {
    use emu198x_common_nintendo_nes::{Nes, NesSnapshot};
    use emu198x_nintendo_nes_cartridge::{Mirroring, Nrom};
    #[test]
    fn unencodable_live_disk_never_falls_back_to_original_bytes() {
        use super::{NesRuntime, NesRuntimeSnapshotRefV1, SNAPSHOT_VERSION};
        use crate::{FDS_DISK_SLOT, FDS_MAPPER_NUMBER, Model};
        use emu198x_nintendo_nes_cartridge::Fds;
        use emu198x_shell::{
            FamilyRuntime, FirmwareSet, MachineCore, MachineError, MachineTime, ResetKind,
        };

        // A headered .fds cannot hold 256 sides. Postcard records the flag
        // separately from the tracks, so construct that inconsistent state.
        let mut original = b"FDS\x1A\x01".to_vec();
        original.resize(16 + 65_500, 0);
        let mapper = Fds::from_file(&[0; 8192], &original).expect("valid original disk");
        let machine = Nes::new(Box::new(mapper));
        let mut state = serde_json::to_value(machine.snapshot()).expect("snapshot value");
        state["mapper"]["Fds"]["tracks"] = serde_json::json!(vec![vec![0u8]; 256]);
        let state: NesSnapshot = serde_json::from_value(state).expect("crafted snapshot state");
        let saved = postcard::to_allocvec(&NesRuntimeSnapshotRefV1 {
            version: SNAPSHOT_VERSION,
            time: 123,
            cartridge_mapper: Some(FDS_MAPPER_NUMBER),
            cartridge_bytes: Some(&original),
            machine: Some(state),
        })
        .expect("encode the crafted state");

        let mut runtime = NesRuntime::blank(Model::NesNtsc);
        runtime
            .restore(&saved)
            .expect("restore preserves the live disk state");
        let before = runtime.snapshot().expect("live state");
        assert_eq!(runtime.time(), MachineTime::new(123));
        assert!(
            matches!(runtime.disk_image(), Err(MachineError::InvalidMedia { ref slot, ref reason }) if slot == FDS_DISK_SLOT && reason.contains("256"))
        );
        assert!(
            matches!(runtime.replacement(Model::NesNtsc, &FirmwareSet::new()), Err(MachineError::InvalidMedia { ref slot, ref reason }) if slot == FDS_DISK_SLOT && reason.contains("256"))
        );

        runtime.reset(ResetKind::Hard);
        assert_eq!(runtime.time(), MachineTime::new(123));
        assert_eq!(runtime.snapshot().expect("live state after reset"), before);
    }

    /// A cartridge can pick its console, so a save may be from the other one.
    #[test]
    fn a_save_from_the_other_console_says_which_to_choose() {
        use super::NesRuntime;
        use crate::Model;
        use emu198x_shell::{MachineCore, MediaImage, MediaKind, MediaSet};

        let mut image = b"NES\x1a\x01".to_vec();
        image.resize(16 + 16384, 0);
        let mut media = MediaSet::new();
        media.push(MediaImage::new("cartridge-1", MediaKind::Cartridge, &image));
        let [mut ntsc, mut pal] = [Model::NesNtsc, Model::NesPal].map(NesRuntime::blank);
        ntsc.load_media(&media).expect("cartridge");
        pal.load_media(&media).expect("cartridge");
        let before = pal.snapshot().expect("save");
        let error = pal.restore(&ntsc.snapshot().expect("save"));
        let message = error.expect_err("another console").to_string();
        assert!(message.contains("saved on nintendo-nes-ntsc"), "{message}");
        assert!(message.contains("this is nintendo-nes-pal"), "{message}");
        assert_eq!(pal.snapshot().expect("save"), before);
    }

    /// A version 3 save has no copy of the PPU settings MMC5 snoops. Restoring
    /// one must find them in the PPU, and give the machine a current save of
    /// the same moment gives.
    #[test]
    fn a_version_3_mmc5_save_restores_the_same_machine() {
        use super::{
            NesRuntime, NesRuntimeSnapshotRefV1, SNAPSHOT_VERSION,
            with_layout_before_mmc5_ppu_settings,
        };
        use crate::Model;
        use emu198x_nintendo_nes_cartridge::Mmc5;
        use emu198x_shell::MachineCore;

        for (ctrl, mask) in [(0x20, 0x1e), (0x20, 0x00), (0x00, 0x18), (0x00, 0x00)] {
            let mut live = Nes::new(Box::new(Mmc5::new(vec![0xea; 32 * 1024], vec![0; 8192])));
            // The PPU ignores these registers until its first pre-render line.
            live.run_frame();
            live.ppu.cpu_write(0x2000, ctrl, live.mapper.as_mut());
            live.ppu.cpu_write(0x2001, mask, live.mapper.as_mut());
            live.run_frame();
            assert_eq!((live.ppu.ctrl(), live.ppu.mask()), (ctrl, mask));

            let save = |version| {
                postcard::to_allocvec(&NesRuntimeSnapshotRefV1 {
                    version,
                    time: 456,
                    cartridge_mapper: Some(5),
                    cartridge_bytes: None,
                    machine: Some(live.snapshot()),
                })
                .expect("encode")
            };
            let new = save(SNAPSHOT_VERSION);
            let old = with_layout_before_mmc5_ppu_settings(|| save(3));
            assert_eq!(old.len() + 2, new.len(), "version 3 lacks both settings");

            let mut runtime = NesRuntime::blank(Model::NesNtsc);
            runtime.restore(&old).expect("restore the version 3 save");
            assert!(
                runtime.snapshot().expect("save again") == new,
                "ctrl {ctrl:02x} mask {mask:02x}"
            );
        }
    }

    /// Saves before version 5 do not say which chip an MMC3 is. All were
    /// Sharp's.
    #[test]
    fn older_mmc3_saves_restore_the_same_machine() {
        use super::{
            NesRuntime, NesRuntimeSnapshotRefV1, SNAPSHOT_VERSION, with_layout_before_mmc3_chips,
        };
        use crate::Model;
        use emu198x_nintendo_nes_cartridge::Mmc3;
        use emu198x_shell::MachineCore;

        let mut live = Nes::new(Box::new(Mmc3::new(vec![0xea; 32 * 1024], vec![0; 8192])));
        live.mapper.cpu_write(0x6000, 0x5a);
        live.run_frame();
        let save = |version| {
            postcard::to_allocvec(&NesRuntimeSnapshotRefV1 {
                version,
                time: 456,
                cartridge_mapper: Some(4),
                cartridge_bytes: None,
                machine: Some(live.snapshot()),
            })
            .expect("encode")
        };
        let new = save(SNAPSHOT_VERSION);
        for version in [3, 4] {
            let old = with_layout_before_mmc3_chips(|| save(version));
            assert_eq!(old.len() + 2, new.len(), "older versions lack the chip");
            let mut runtime = NesRuntime::blank(Model::NesNtsc);
            runtime.restore(&old).expect("restore the older save");
            assert!(
                runtime.snapshot().expect("save again") == new,
                "version {version}"
            );
        }
    }

    /// Saves before version 6 have no filter on the Namco 163's sound. One has
    /// not heard anything yet when the chip has not either.
    #[test]
    fn older_namco_163_saves_restore_the_same_machine() {
        use super::{
            NesRuntime, NesRuntimeSnapshotRefV1, SNAPSHOT_VERSION,
            with_layout_before_namco_163_filter,
        };
        use crate::Model;
        use emu198x_nintendo_nes_cartridge::Namco163;
        use emu198x_shell::MachineCore;

        let board = Namco163::new(vec![0xea; 32 * 1024], vec![0; 8192]);
        let mut live = Nes::new(Box::new(board));
        live.run_frame();
        let save = |version| {
            postcard::to_allocvec(&NesRuntimeSnapshotRefV1 {
                version,
                time: 456,
                cartridge_mapper: Some(19),
                cartridge_bytes: None,
                machine: Some(live.snapshot()),
            })
            .expect("encode")
        };
        let new = save(SNAPSHOT_VERSION);
        for version in [3, 4, 5] {
            let old = with_layout_before_namco_163_filter(|| save(version));
            assert_eq!(old.len() + 72, new.len(), "older versions lack the filter");
            let mut runtime = NesRuntime::blank(Model::NesNtsc);
            runtime.restore(&old).expect("restore the older save");
            assert!(
                runtime.snapshot().expect("save again") == new,
                "version {version}"
            );
        }
    }

    #[test]
    fn malformed_output_buffers_are_rejected_by_snapshot_decode() {
        let live = Nes::new(Box::new(Nrom::new(
            vec![0xea; 16_384],
            vec![],
            Mirroring::Horizontal,
        )));
        let original = serde_json::to_value(live.snapshot()).expect("state value");
        for codes in [vec![], vec![512u16; 256 * 240]] {
            let mut malformed = original.clone();
            malformed["signal_codes"] = serde_json::to_value(codes).expect("codes");
            let result = serde_json::from_value::<NesSnapshot>(malformed);
            assert!(
                result.is_err(),
                "invalid mirror must fail before a live machine can be constructed"
            );
        }
    }

    #[test]
    fn serialized_ppu_bus_decay_deadlines_resume_identically() {
        let mut live = Nes::new(Box::new(Nrom::new(
            vec![0xea; 16_384],
            vec![],
            Mirroring::Horizontal,
        )));
        // A bus refresh late enough that substituting the reset deadline
        // would falsely expire it. Only the PPU is relevant to this storage test.
        live.ppu.run(
            live.mapper.as_mut(),
            emu198x_ricoh_ppu_2c02::OPEN_BUS_DECAY_TICKS + 4,
        );
        live.ppu.cpu_write(0, 0x1f, live.mapper.as_mut());
        let bytes = postcard::to_allocvec(&live.snapshot()).expect("serialize");
        let snapshot: NesSnapshot = postcard::from_bytes(&bytes).expect("decode");
        let mut restored = Nes::from_snapshot(snapshot);
        let expected = live.ppu.cpu_read(0, live.mapper.as_mut());
        assert_eq!(expected, 0x1f, "a freshly written bus has not decayed");
        assert_eq!(
            restored.ppu.cpu_read(0, restored.mapper.as_mut()),
            expected,
            "saved per-bit refresh deadlines must survive serialization"
        );
    }
}
