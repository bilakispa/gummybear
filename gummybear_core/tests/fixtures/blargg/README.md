# Blargg Test ROMs
These ROMs are not committed to this repository due to unclear licensing.

## Setup
Download the test ROMs from:

    https://gbdev.gg8.se/files/roms/blargg-gb-tests/

Extract the contents into this directory, preserving the directory structure as-is.

Do not rename files or directories, the tests use the paths directly.

## How tests work
Each test runs a ROM and checks the output on screen for `Passed` or `Failed`. The ROM prints its result in the VRAM tile map, and the test decodes it.

- If the ROM says `Passed`, the test passes.
- If the ROM says `Failed`, the test fails.
- If the ROM file is missing, the test panics with a message pointing here.

## Note
There are CGB-only tests (`interrupt_time`, `cgb_sound`) that are marked as ignored until CGB emulation is implemented.