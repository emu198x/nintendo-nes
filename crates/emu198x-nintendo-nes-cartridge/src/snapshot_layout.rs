//! Positional postcard compatibility with older saves: those made before MMC5
//! kept the PPU settings it snoops, those made before the MMC3 kept which chip
//! it is, and those made before the Namco 163 filtered its sound.
//!
//! Postcard has no field names, so a field missing from an older save has to
//! be skipped rather than defaulted.

use std::cell::Cell;
use std::thread::LocalKey;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Whether a field is absent from the layout in use.
type Absent = LocalKey<Cell<bool>>;

thread_local! {
    static WITHOUT_PPU_SETTINGS: Cell<bool> = const { Cell::new(false) };
    static WITHOUT_MMC3_CHIP: Cell<bool> = const { Cell::new(false) };
    static WITHOUT_NAMCO_163_FILTER: Cell<bool> = const { Cell::new(false) };
}

struct Scope(&'static Absent, bool);

impl Scope {
    fn without(absent: &'static Absent) -> Self {
        Self(absent, absent.with(|flag| flag.replace(true)))
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        self.0.with(|flag| flag.set(self.1));
    }
}

/// Run `f` with the MMC5 layout from before it kept the PPU settings it
/// snoops. A mapper read this way has both off: pass the PPU's `$2000` and
/// `$2001` to [`PpuCartridge::notify_ppu_register_write`] to set them.
///
/// [`PpuCartridge::notify_ppu_register_write`]: crate::PpuCartridge::notify_ppu_register_write
pub fn with_layout_before_mmc5_ppu_settings<R>(f: impl FnOnce() -> R) -> R {
    let _scope = Scope::without(&WITHOUT_PPU_SETTINGS);
    f()
}

/// Run `f` with the MMC3 layout from before it kept which chip it is. A mapper
/// read this way is a [`Mmc3Chip::Sharp`](crate::Mmc3Chip::Sharp), which every
/// MMC3 was then.
pub fn with_layout_before_mmc3_chips<R>(f: impl FnOnce() -> R) -> R {
    let _scope = Scope::without(&WITHOUT_MMC3_CHIP);
    f()
}

/// Run `f` with the Namco 163 layout from before it filtered its sound. A
/// mapper read this way has a filter that has heard nothing.
pub fn with_layout_before_namco_163_filter<R>(f: impl FnOnce() -> R) -> R {
    let _scope = Scope::without(&WITHOUT_NAMCO_163_FILTER);
    f()
}

fn serialize_unless<T: Serialize, S: Serializer>(
    absent: &'static Absent,
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if absent.with(Cell::get) {
        serializer.serialize_unit()
    } else {
        value.serialize(serializer)
    }
}

fn deserialize_unless<'de, T: Deserialize<'de> + Default, D: Deserializer<'de>>(
    absent: &'static Absent,
    deserializer: D,
) -> Result<T, D::Error> {
    if absent.with(Cell::get) {
        <()>::deserialize(deserializer)?;
        Ok(T::default())
    } else {
        T::deserialize(deserializer)
    }
}

/// A snooped PPU setting: absent from the old MMC5 layout.
pub(crate) mod ppu_setting {
    use super::{Deserializer, Serializer, WITHOUT_PPU_SETTINGS};

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
    pub(crate) fn serialize<S: Serializer>(
        setting: &bool,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        super::serialize_unless(&WITHOUT_PPU_SETTINGS, setting, serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<bool, D::Error> {
        super::deserialize_unless(&WITHOUT_PPU_SETTINGS, deserializer)
    }
}

/// Which chip an MMC3 is: absent from the old MMC3 layout.
pub(crate) mod mmc3_variant {
    use super::{Deserializer, Serializer, WITHOUT_MMC3_CHIP};
    use crate::mappers::mmc3::Variant;

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
    pub(crate) fn serialize<S: Serializer>(
        variant: &Variant,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        super::serialize_unless(&WITHOUT_MMC3_CHIP, variant, serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Variant, D::Error> {
        super::deserialize_unless(&WITHOUT_MMC3_CHIP, deserializer)
    }
}

/// The filter on the Namco 163's output: absent from its old layout.
pub(crate) mod namco_163_filter {
    use super::{Deserializer, Serializer, WITHOUT_NAMCO_163_FILTER};
    use crate::mappers::low_pass::LowPass;

    pub(crate) fn serialize<S: Serializer>(
        filter: &LowPass,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        super::serialize_unless(&WITHOUT_NAMCO_163_FILTER, filter, serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<LowPass, D::Error> {
        super::deserialize_unless(&WITHOUT_NAMCO_163_FILTER, deserializer)
    }
}
