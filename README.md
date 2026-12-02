# GummyBear

_A sweet GameBoy emulator written in Rust._

![GummyBear running Pokémon Red](docs/screenshot.png)

## Features

* __`DMG` core support__ - `CPU`, `MMU`, `PPU`, `APU`, `Serial`.
* __Cartridge support__ - `ROM-only`, `MBC1`, `MBC3`, `MBC5` (including their variants).
* __Battery save__ - On supported MBCs save data is written to a `.sav` file next to the ROM.
* __Optional boot ROM__ - If the file is not provided, the emulator skips the boot sequence to predetermined power-up state. (Currently tested for the `DMG` only).
* __Display__ - Integer scaling (default 4x) and a couple color palettes.
* __Audio support__ - Adjustable volume and mute toggle.
* __Headless mode__ - Can load the ROM directly through CLI without opening the GUI window using the `--no-ui` argument.

## Controls

Controls for the joypad can customized on the GUI settings.

__Default keybindings:__

| Joypad | Keyboard  |
|:------:|:---------:|
|  `↑`   |    `↑`    |
|  `↓`   |    `↓`    |
|  `←`   |    `←`    |
|  `→`   |    `→`    |
|  `A`   |    `Z`    |
|  `B`   |    `X`    |
|`Select`|`Backspace`|
|`Start` |  `Enter`  |

## Command Line

```bash
gummybear [options]

Options:
    -r, --rom <FILE>    ROM file (.gb, .gbc)
    -b, --bios <FILE>   BIOS file (.bin)
    -s, --scale         Integer display scale, 1-8. Defaults to 4.
    -p, --palette       Color palette. Defaults to dmg-sameboy
    -m, --mute          Run muted.
    --no-ui             Headless mode, run without the GUI. Requires `--rom`.
```

_If run with the GUI, rom is not required. The options, if set, override the settings file._

## Building

Requires `Rust` toolchain and `SDL2` development libraries installed.

```bash
# Release build
cargo build --release
```

The resulting binary will be located in `target/release/gummybear` (`gummybear.exe` on Windows)

## Testing

GummyBear includes some testing suites to ensure hardware accuracy.

* `Blargg` tests, ROMs not included, see more [here](gummybear_core/tests/fixtures/blargg/README.md) on how to include them.

```bash
cargo test
```

## Roadmap

* Fix failing blargg tests, and add more test suites.
* Finish any unimplemented DMG functionality.
* Savestates, fast forward
* Working serial communication

## License

GummyBear is licensed under MIT License. See [LICENSE](LICENSE) for more information.