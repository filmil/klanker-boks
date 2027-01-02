[![Test](https://github.com/filmil/klanker-boks/actions/workflows/test.yml/badge.svg)](https://github.com/filmil/klanker-boks/actions/workflows/test.yml)

# КЛАНКЕР БОКС

КЛАНКЕР БОКС is a fighting game for two robots on the TIM-011, a school computer made in Yugoslavia in 1987.
Two cartoon robots box in a ring.
Each hit shakes parts loose: first the ornament on the head, then an arm, then the other arm.
The robot whose head flies off loses the round.

The robots are big line drawings, about 130 rows high on the 256 rows of the screen.
All text in the game is in Serbian Cyrillic.

## Playing

The releases hold `klanker.img`, a diskette that starts the game when the TIM-011 is switched on, and `klanker.com`, the game alone for CP/M.
The title shows the version of a release.
Other builds say "ПРОБНА ВЕРЗИЈА" there.

The title screen shows the keys of both players and three modes:

* `1`: a player against a computer robot.
* `2`: two players.
* `3`: two computer robots.

Escape leaves the game.

Next comes the robot builder.
Each player picks a head, hands, legs, a body, a color and a name.
Each player has a minute.
When the minute is up, the robot is what was chosen at that moment.

| Player 1 | Player 2 | Builder | Fight |
|----------|----------|---------|-------|
| `W` | `8` | the part above | jump |
| `X` | `2` | the part below | duck |
| `A` | `4` | the choice before | step back |
| `D` | `6` | the next choice | step forward |
| `S` | `5` | ready | block |
| `Q` | `7` | | punch |
| `E` | `9` | | flying kick |
| `Z` | `1` | | sweep |
| `C` | `3` | | kick |

Player 2 uses the keypad, or the digits above the letters.
The arrow keys work as the keypad 8, 2, 4 and 6.
The keyboard of the TIM-011 sends one key at a time, so each move is one key press.

A round lasts 60 seconds.
The robot that wins two rounds wins the fight.

## Building

```
bazel build //...
bazel test //...
```

The build is hermetic.
Bazel fetches every tool: SDCC for the game, Rust for the tools and tests, and a C toolchain for the Rust linker.
The host needs only Bazel.

* `bazel build //game:klanker` makes `klanker.com`.
* `bazel build //disk:klanker_img` makes `klanker.img`.
* `bazel build //gen:preview` draws every pose of the robots, for looking at them.

## Layout

| Directory | Contents |
|-----------|----------|
| `game` | The game: C for the rules and assembly for the drawing. |
| `gen` | The font, the texts and the robots, worked out at build time and written as C. |
| `harness` | Runs the game on the simulator's CPU without a ROM, for the tests. |
| `disk` | The diskette that starts the game, and a test that boots it. |
| `tools` | Small build tools. |
| `build` | The Bazel rule that builds a CP/M program with SDCC. |
| `docs` | How the game works. |

The tests run the game on the TIM-011 simulator of [tim011-rom](https://github.com/filmil/tim011-rom), with its boot and keyboard ROMs.

## Licenses

The game is under the Apache License 2.0; see `LICENSE`.
The build downloads a TIM-011 system diskette to make the game's diskette.
That diskette is not part of this repository and is not under its license; see `third_party/tim011_boot_floppy/LICENSE`.
SDCC's runtime library is linked under its runtime exception; see `third_party/sdcc/LICENSE`.
