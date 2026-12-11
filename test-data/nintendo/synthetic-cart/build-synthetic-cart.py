#!/usr/bin/env python3
"""Build synthetic, fully-free Nintendo cartridges that prove a machine boots.

The NES declares no firmware in its profile: a cartridge is all it needs to
run. So "does it boot" can be answered with no commercial ROM — but only
with a cartridge the project is free to ship. This builds one.

Companion to `test-data/sega/synthetic-cart/` and to the synthetic C64
KERNAL, and generated for the same reason: the claim that matters most is
the one public CI can least often check, because booting normally needs
firmware nobody may redistribute.

## What the cartridge proves

The smallest program that cannot pass by accident. It sets the machine's
backdrop to a colour its power-on state does not hold, enables the
display, and spins. A test then asserts the whole screen is that colour.

That single assertion covers the reset vector being fetched from the right
address, instructions executing, memory-mapped registers decoding, the
video chip taking its writes, and a frame reaching the framebuffer. A
machine that hangs or never fetches shows its power-on colour instead.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

# ---------------------------------------------------------------------------
# NES
# ---------------------------------------------------------------------------

NES_PRG_BANKS = 1  # 16 KB, NROM-128: mapped at $C000 and mirrored to $8000
NES_CHR_BANKS = 1  # 8 KB of zeros — a blank pattern table renders colour 0
NES_PRG_SIZE = NES_PRG_BANKS * 16 * 1024
NES_PRG_ORIGIN = 0xC000

# Palette index the cartridge writes to $3F00. The PPU powers up with $09
# there, so this cannot be mistaken for an unrun machine.
NES_BACKDROP_INDEX = 0x30
NES_EXPECTED_ARGB = 0xFFFFFEFF


def nes_program() -> bytes:
    """6502: wait for the PPU, point PPUADDR at the backdrop, write a colour.

    The two `bit $2002` loops are not ceremony. A real PPU ignores writes to
    PPUCTRL, PPUMASK, PPUSCROLL and PPUADDR for about 30,000 cycles after
    reset, and this emulator models that. A cartridge that writes its
    palette immediately is silently ignored and paints the power-on colour —
    which is exactly what the first draft of this program did, and how the
    lock got noticed.
    """
    code = bytearray()
    code += bytes([0x78])  # sei
    code += bytes([0xD8])  # cld
    code += bytes([0xA2, 0xFF])  # ldx #$FF
    code += bytes([0x9A])  # txs
    # Two vblanks, the interval real cartridges wait before trusting the PPU.
    for _ in range(2):
        code += bytes([0x2C, 0x02, 0x20])  # bit $2002
        code += bytes([0x10, 0xFB])  # bpl -5
    # PPUADDR ($2006) takes the high byte then the low byte of $3F00.
    code += bytes([0xA9, 0x3F])  # lda #$3F
    code += bytes([0x8D, 0x06, 0x20])  # sta $2006
    code += bytes([0xA9, 0x00])  # lda #$00
    code += bytes([0x8D, 0x06, 0x20])  # sta $2006
    # PPUDATA ($2007) writes the palette entry.
    code += bytes([0xA9, NES_BACKDROP_INDEX])  # lda #index
    code += bytes([0x8D, 0x07, 0x20])  # sta $2007
    # PPUMASK ($2001): show background, including the leftmost column.
    code += bytes([0xA9, 0x0A])  # lda #$0A
    code += bytes([0x8D, 0x01, 0x20])  # sta $2001
    loop = NES_PRG_ORIGIN + len(code)
    code += bytes([0x4C, loop & 0xFF, loop >> 8])  # jmp loop
    return bytes(code)


def build_nes() -> bytes:
    header = bytearray(16)
    header[0:4] = b"NES\x1a"
    header[4] = NES_PRG_BANKS
    header[5] = NES_CHR_BANKS
    header[6] = 0x00  # mapper 0, horizontal mirroring

    prg = bytearray(b"\xFF" * NES_PRG_SIZE)
    code = nes_program()
    prg[0 : len(code)] = code
    # Vectors live at the top of the bank: NMI, RESET, IRQ.
    prg[0x3FFA:0x3FFC] = (NES_PRG_ORIGIN).to_bytes(2, "little")
    prg[0x3FFC:0x3FFE] = (NES_PRG_ORIGIN).to_bytes(2, "little")
    prg[0x3FFE:0x4000] = (NES_PRG_ORIGIN).to_bytes(2, "little")

    chr_rom = bytes(NES_CHR_BANKS * 8 * 1024)
    return bytes(header) + bytes(prg) + chr_rom


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=Path(__file__).parent)
    parser.add_argument(
        "--check",
        action="store_true",
        help="rebuild and compare instead of writing",
    )
    args = parser.parse_args()

    images = (("nes.nes", build_nes()),)
    drifted = []
    for name, image in images:
        path = args.out_dir / name
        if args.check:
            if (path.read_bytes() if path.exists() else b"") != image:
                drifted.append(name)
        else:
            path.write_bytes(image)
            print(f"wrote {path} ({len(image)} bytes)")

    if drifted:
        print(f"cartridges have drifted: {', '.join(drifted)}", file=sys.stderr)
        print("Run `python3 build-synthetic-cart.py` and commit.", file=sys.stderr)
        return 1
    if args.check:
        print(f"cartridges are current ({len(images)})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
