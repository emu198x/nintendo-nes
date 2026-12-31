//! The Arkanoid controller, read by the two public test programs for it.
//!
//! Neither reports a pass: each draws what it reads. So these turn the knob to
//! known places and look at the sprites the program drew there.
//!
//! ROMs resolve the same way as `blargg_ppu.rs` (NES_BLARGG_ROOT or
//! `assets/test-suites/nes-test-roms`). `#[ignore]` by default.

use emu198x_common_nintendo_nes::{ControllerPort, Nes, PADDLE_TRAVEL};
use emu198x_nintendo_nes_cartridge::parse_ines;
use std::path::PathBuf;

fn boot(relative: &str, port: ControllerPort) -> Nes {
    let root = std::env::var("NES_BLARGG_ROOT").map_or_else(
        |_| {
            PathBuf::from(std::env::var("HOME").expect("HOME"))
                .join("Projects/198x/assets/test-suites/nes-test-roms")
        },
        PathBuf::from,
    );
    let path = root.join(relative);
    let rom = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut nes = Nes::new(parse_ines(&rom).expect("cartridge").mapper);
    nes.plug_in_paddle(port);
    run(&mut nes, 30);
    nes
}

fn run(nes: &mut Nes, frames: u32) {
    for _ in 0..frames {
        nes.run_frame();
    }
}

/// The sprites the picture was drawn with: Y, tile, attributes and X.
fn sprites(nes: &Nes) -> Vec<[u8; 4]> {
    let (sprites, _) = nes.ppu.oam().as_chunks::<4>();
    sprites.to_vec()
}

/// PaddleTest reads port 1 and draws a block that changes tile while the
/// button is down.
///
/// Its knob reading is wrong, and by the NESdev wiki's account of the hardware
/// it should be. It looks at the button once a frame, which also takes a bit
/// of the finished measurement, before it reads the knob. So it always gets a
/// number with bits missing from the top.
#[test]
#[ignore = "FIXTURE: paddle ROM run — requires test-suites/nes-test-roms"]
fn paddletest_shows_the_button_and_loses_the_top_of_the_knob() {
    // Where the program keeps the knob's number.
    const KNOB: u16 = 0x0003;
    let mut nes = boot("PaddleTest3/PaddleTest.nes", ControllerPort::One);
    nes.set_paddle_knob(PADDLE_TRAVEL);
    for (pressed, tile) in [(false, 1), (true, 2), (false, 1)] {
        nes.set_paddle_button(pressed);
        run(&mut nes, 30);
        assert_eq!(sprites(&nes)[0][1], tile, "pressed: {pressed}");
        let shown = nes.peek(KNOB);
        assert!(
            (1..8).any(|lost| shown == 0xFC << lost),
            "full right, short of some bits: {shown:02X}"
        );
    }
}

/// Vaus Test finds the controller in port 2 when its button is pressed, then
/// marks the knob, and the ends of the range it has seen, along the floor.
#[test]
#[ignore = "FIXTURE: paddle ROM run — requires test-suites/nes-test-roms"]
fn vaus_test_finds_the_controller_and_follows_the_knob() {
    let marks = |nes: &Nes, tile: u8| -> Vec<u8> {
        sprites(nes)
            .iter()
            .filter(|s| s[0] == 127 && s[1] == tile)
            .map(|s| s[3])
            .collect()
    };
    let mut nes = boot("vaus-test/vaus-test.nes", ControllerPort::Two);
    assert!(marks(&nes, 5).is_empty(), "nothing until the button");
    nes.set_paddle_button(true);
    run(&mut nes, 5);
    nes.set_paddle_button(false);
    for (turn, knob) in [(0, 0x5C), (PADDLE_TRAVEL, 0xFC), (PADDLE_TRAVEL / 2, 0xAC)] {
        nes.set_paddle_knob(turn);
        run(&mut nes, 5);
        assert_eq!(marks(&nes, 5), [knob], "turn {turn}");
    }
    assert_eq!(marks(&nes, 4), [0x5C, 0xFC], "the range it saw");
}
