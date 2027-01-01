//! The Zapper, Four Score, Arkanoid controller and Power Pad selection through
//! the runtime: it applies to the loaded machine, survives resets and cartridge
//! changes, and rides in snapshots.

use emu198x_runtime_nintendo_nes::{ControllerPort, InputDevices, Model, NesRuntime};
use emu198x_shell::{
    FamilyRuntime, FirmwareSet, MachineCore, MediaImage, MediaKind, MediaSet, ResetKind,
};

/// 16 KiB of NOPs with the reset vector at `$8000`, and CHR RAM.
fn minimal_ines() -> Vec<u8> {
    let mut rom = vec![0u8; 16 + 16 * 1024];
    rom[..4].copy_from_slice(b"NES\x1A");
    rom[4] = 1;
    rom[16..].fill(0xEA);
    rom[16 + 0x3FFC] = 0x00;
    rom[16 + 0x3FFD] = 0x80;
    rom
}

fn load(runtime: &mut NesRuntime) {
    let rom = minimal_ines();
    let mut media = MediaSet::new();
    media.push(MediaImage::new("cartridge-1", MediaKind::Cartridge, &rom));
    runtime.load_media(&media).expect("cartridge loads");
}

fn machine_devices(runtime: &NesRuntime) -> InputDevices {
    runtime.machine().expect("machine").input_devices()
}

#[test]
fn the_choice_applies_before_and_after_loading_and_survives_a_reset() {
    let mut runtime = NesRuntime::blank(Model::NesNtsc);
    runtime.set_input_devices(InputDevices::FourScore);
    load(&mut runtime);
    assert_eq!(machine_devices(&runtime), InputDevices::FourScore);
    runtime.set_input_devices(InputDevices::Zapper);
    assert_eq!(machine_devices(&runtime), InputDevices::Zapper);
    runtime.reset(ResetKind::Hard);
    assert_eq!(machine_devices(&runtime), InputDevices::Zapper);
}

#[test]
fn a_snapshot_carries_the_devices() {
    let mut runtime = NesRuntime::blank(Model::NesNtsc);
    load(&mut runtime);
    runtime.set_input_devices(InputDevices::FourScore);
    let snapshot = runtime.snapshot().expect("snapshot");
    let mut restored = NesRuntime::blank(Model::NesNtsc);
    restored.restore(&snapshot).expect("restore");
    assert_eq!(restored.input_devices(), InputDevices::FourScore);
    assert_eq!(machine_devices(&restored), InputDevices::FourScore);
}

#[test]
fn a_paddle_survives_loading_resets_and_snapshots_until_something_else_is_chosen() {
    let port = Some(ControllerPort::Two);
    let in_machine = |runtime: &NesRuntime| runtime.machine().expect("machine").paddle_port();
    let mut runtime = NesRuntime::blank(Model::NesNtsc);
    runtime.set_input_devices(InputDevices::Zapper);
    runtime.plug_in_paddle(ControllerPort::Two);
    assert_eq!(runtime.input_devices(), InputDevices::Controllers);
    load(&mut runtime);
    assert_eq!(in_machine(&runtime), port);
    runtime.reset(ResetKind::Hard);
    assert_eq!(in_machine(&runtime), port);

    let machine = runtime.machine_mut().expect("machine");
    machine.set_paddle_knob(77);
    let snapshot = runtime.snapshot().expect("snapshot");
    let mut restored = NesRuntime::blank(Model::NesNtsc);
    restored.restore(&snapshot).expect("restore");
    assert_eq!(restored.paddle_port(), port);
    let knob = restored.machine().expect("machine").paddle_knob();
    assert_eq!(knob, Some(77));
    assert_eq!(restored.snapshot().expect("again"), snapshot);

    runtime.set_input_devices(InputDevices::Controllers);
    assert_eq!(runtime.paddle_port(), None);
    assert_eq!(in_machine(&runtime), None);
}

#[test]
fn a_power_pad_survives_loading_resets_and_snapshots_until_something_else_is_chosen() {
    let port = Some(ControllerPort::Two);
    let in_machine = |runtime: &NesRuntime| runtime.machine().expect("machine").power_pad_port();
    let mut runtime = NesRuntime::blank(Model::NesNtsc);
    runtime.plug_in_paddle(ControllerPort::One);
    runtime.plug_in_power_pad(ControllerPort::Two);
    assert_eq!(runtime.paddle_port(), None);
    load(&mut runtime);
    assert_eq!(in_machine(&runtime), port);
    runtime.reset(ResetKind::Hard);
    assert_eq!(in_machine(&runtime), port);

    let machine = runtime.machine_mut().expect("machine");
    machine.set_power_pad_button(9, true);
    let snapshot = runtime.snapshot().expect("snapshot");
    let mut restored = NesRuntime::blank(Model::NesNtsc);
    restored.restore(&snapshot).expect("restore");
    assert_eq!(restored.power_pad_port(), port);
    let buttons = restored.machine().expect("machine").power_pad_buttons();
    assert_eq!(buttons, Some(1 << 8));
    assert_eq!(restored.snapshot().expect("again"), snapshot);
    let pal = runtime
        .replacement(Model::NesPal, &FirmwareSet::new())
        .expect("another console");
    assert_eq!(in_machine(&pal), port);

    runtime.plug_in_paddle(ControllerPort::Two);
    assert_eq!(runtime.power_pad_port(), None);
    assert_eq!(in_machine(&runtime), None);
    runtime.plug_in_power_pad(ControllerPort::Two);
    runtime.set_input_devices(InputDevices::Controllers);
    assert_eq!(runtime.power_pad_port(), None);
    assert_eq!(in_machine(&runtime), None);
}

/// Version 7 saves end with the Arkanoid controller, and say nothing of a Power
/// Pad.
#[test]
fn a_version_7_save_loads_with_its_paddle_and_no_power_pad() {
    for paddle in [None, Some(ControllerPort::One)] {
        let mut runtime = NesRuntime::blank(Model::NesNtsc);
        load(&mut runtime);
        if let Some(port) = paddle {
            runtime.plug_in_paddle(port);
        }
        let new = runtime.snapshot().expect("snapshot");
        let (absent, old) = new.split_last().expect("a save");
        assert_eq!((new[0], *absent), (8, 0));
        let old = [&[7], &old[1..]].concat();

        let mut restored = NesRuntime::blank(Model::NesNtsc);
        restored.plug_in_power_pad(ControllerPort::Two);
        restored.restore(&old).expect("version 7 loads");
        assert_eq!(restored.paddle_port(), paddle);
        assert_eq!(restored.power_pad_port(), None);
        assert_eq!(restored.snapshot().expect("again"), new);
    }
}
