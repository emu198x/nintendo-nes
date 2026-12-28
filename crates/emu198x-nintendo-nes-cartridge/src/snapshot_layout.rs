//! Positional postcard compatibility with saves made before MMC5 kept the
//! PPU settings it snoops.
//!
//! Postcard has no field names, so a field missing from an older save has to
//! be skipped rather than defaulted.

use std::cell::Cell;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

thread_local! {
    static WITHOUT_PPU_SETTINGS: Cell<bool> = const { Cell::new(false) };
}

struct Scope(bool);

impl Drop for Scope {
    fn drop(&mut self) {
        WITHOUT_PPU_SETTINGS.with(|flag| flag.set(self.0));
    }
}

/// Run `f` with the MMC5 layout from before it kept the PPU settings it
/// snoops. A mapper read this way has both off: pass the PPU's `$2000` and
/// `$2001` to [`PpuCartridge::notify_ppu_register_write`] to set them.
///
/// [`PpuCartridge::notify_ppu_register_write`]: crate::PpuCartridge::notify_ppu_register_write
pub fn with_layout_before_mmc5_ppu_settings<R>(f: impl FnOnce() -> R) -> R {
    let _scope = Scope(WITHOUT_PPU_SETTINGS.with(|flag| flag.replace(true)));
    f()
}

/// A snooped PPU setting: absent from the old layout.
pub(crate) mod ppu_setting {
    use super::{Cell, Deserialize, Deserializer, Serialize, Serializer, WITHOUT_PPU_SETTINGS};

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
    pub(crate) fn serialize<S: Serializer>(
        setting: &bool,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if WITHOUT_PPU_SETTINGS.with(Cell::get) {
            serializer.serialize_unit()
        } else {
            setting.serialize(serializer)
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<bool, D::Error> {
        if WITHOUT_PPU_SETTINGS.with(Cell::get) {
            <()>::deserialize(deserializer)?;
            Ok(false)
        } else {
            bool::deserialize(deserializer)
        }
    }
}
