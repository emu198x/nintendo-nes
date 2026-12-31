# Dendy board

The Dendy was a Famicom clone for PAL televisions. This is its fixed board over
`emu198x-common-nintendo-nes`, for any clone with a UA6527P CPU and a UA6538
PPU: a PAL console's clock and 312 lines, with an NTSC console's three dots to a
CPU cycle, sound timing and 20 lines between the NMI and the pre-render line.

The timing comes from the NESdev wiki's "Cycle reference chart". It hasn't been
compared with a real console.
