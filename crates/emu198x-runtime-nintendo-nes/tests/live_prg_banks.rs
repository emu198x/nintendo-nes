//! Symbols and source lines follow the PRG bank at `$8000`.

use emu198x_runtime_nintendo_nes::{Model, NesRuntime};
use emu198x_shell::{
    HeadlessSession, MachineCore, MediaImage, MediaKind, MediaSet, ScriptObservation, ScriptStep,
    debug_info::DebugSymbols,
};

const BANK: usize = 16 * 1024;

/// As Asm198x writes them for a ca65 program: `show0` on line 1 and `show5` on
/// line 2 share `$8000`, in banks 0 and 5, and `reset` is in the fixed bank.
const SYMBOLS: &str = concat!(
    r#"{"t":"header","format":"debug198x","format_version":"0.1","tool":"test","tool_version":"0","cpu":"6502","dialect":"ca65","sources":["banks.s"]}"#,
    "\n",
    r#"{"t":"section","id":0,"name":"BANK0","space":{"slot":2,"page":0}}"#,
    "\n",
    r#"{"t":"section","id":1,"name":"BANK5","space":{"slot":2,"page":5}}"#,
    "\n",
    r#"{"t":"section","id":2,"name":"CODE","base":49152}"#,
    "\n",
    r#"{"t":"symbol","name":"show0","kind":"label","section":0,"offset":0}"#,
    "\n",
    r#"{"t":"symbol","name":"show5","kind":"label","section":1,"offset":0}"#,
    "\n",
    r#"{"t":"symbol","name":"reset","kind":"label","section":2,"offset":8}"#,
    "\n",
    r#"{"t":"line","file":"banks.s","line":1,"section":0,"offset":0,"length":1}"#,
    "\n",
    r#"{"t":"line","file":"banks.s","line":2,"section":1,"offset":0,"length":1}"#,
    "\n",
);

/// A 128 KiB UxROM cartridge that calls `$8000` in bank 0, then in bank 5.
fn cartridge() -> Vec<u8> {
    let program = [
        0, 1, 2, 3, 4, 5, 6, 7, // bank numbers, written over themselves
        0xa0, 0, // reset: LDY #0
        0x20, 0x1b, 0xc0, // JSR switch
        0x20, 0x00, 0x80, // JSR $8000
        0xa0, 5, // LDY #5
        0x20, 0x1b, 0xc0, // JSR switch
        0x20, 0x00, 0x80, // JSR $8000
        0x4c, 0x18, 0xc0, // JMP to itself
        0xb9, 0x00, 0xc0, // switch: LDA $C000,Y
        0x99, 0x00, 0xc0, // STA $C000,Y
        0x60, // RTS
    ];
    let mut prg = vec![0x60; 8 * BANK]; // RTS everywhere else
    prg[7 * BANK..][..program.len()].copy_from_slice(&program);
    prg[8 * BANK - 4..][..2].copy_from_slice(&0xc008u16.to_le_bytes());
    let mut image = b"NES\x1a".to_vec();
    image.extend([8, 0, 0x20]); // 8 PRG banks, CHR RAM, mapper 2
    image.resize(16, 0);
    image.extend(prg);
    image
}

fn runtime() -> NesRuntime {
    let mut runtime = NesRuntime::blank(Model::NesNtsc);
    let rom = cartridge();
    let mut media = MediaSet::new();
    media.push(MediaImage::new("cartridge-1", MediaKind::Cartridge, &rom));
    runtime.load_media(&media).expect("loads");
    runtime
}

#[test]
fn a_program_switching_banks_stops_on_the_line_asked_for() {
    for (line, live, paged_out) in [(1, "show0", "show5"), (2, "show5", "show0")] {
        let mut session = HeadlessSession::new(runtime(), 89_342);
        session.set_debug_symbols(Some(
            DebugSymbols::from_ndjson(SYMBOLS, "banks.debug198x").expect("loads"),
        ));
        let run = ScriptStep::RunUntilLine {
            file: "banks.s".into(),
            line,
            max_steps: Some(100),
        }
        .execute_collect(&mut session)
        .expect("runs");
        let Some(ScriptObservation::RunUntilLine {
            reached,
            pc,
            stopped_at,
            ..
        }) = run
        else {
            panic!("{run:?}");
        };
        assert!(reached);
        assert_eq!(pc, 0x8000);
        assert_eq!(stopped_at.map(|at| at.line), Some(line));
        let mut find = |name: &str| match (ScriptStep::DebugSymbol { name: name.into() })
            .execute_collect(&mut session)
        {
            Ok(Some(ScriptObservation::DebugSymbol { addr, .. })) => addr,
            other => panic!("{other:?}"),
        };
        assert_eq!(find(live), Some(0x8000));
        assert_eq!(find(paged_out), None);
        assert_eq!(find("reset"), Some(0xc008));
    }
}

#[test]
fn a_machine_without_a_cartridge_reports_no_banks() {
    assert_eq!(NesRuntime::blank(Model::NesNtsc).memory_windows(), []);
}
