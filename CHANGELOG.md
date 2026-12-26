# Changelog

## Unreleased

**The project is now called Rustboro** (it was PokeRustboro). The ROM names and the build commands are unchanged.

**Battles fixed**

- Wild battles froze at the start or began with empty Pokémon data. Callbacks had one copy per module and never
  compared equal, some loop counters lost their final value, and some writes went to a temporary copy.
- The lost loop counters are also fixed in trainer names, switching Pokémon, contests, roulette and the Pokédex.

**Stack overflow fixed**

- The game could freeze when a Pokémon came out, seen in the Battle Factory. The stack had 2,012 bytes and overwrote
  the sound mixer below it, so the next cry ran broken code. Four buffers moved to EWRAM; the stack now has 4,636
  bytes, about 2,100 of which were used at most in the scenes measured. The build fails if less than 4 KB is left.

**Trainer Hill fixed**

- Its floors were garbage. The C code copies a header and the floors behind it in one go, but in Rust the two tables
  were no longer next to each other. They are one table now.

**Tests that play the game**

- `tests/emulator/` starts a new game on mGBA and plays saves, all 354 moves, the Battle Frontier, contests, the
  Berry Blender and roulette. GitHub runs it on every push.

**Less `unsafe`**

- 1 function is `unsafe` (18,040 before) and 19 `unsafe` blocks are left. The function makes the pointer type the
  rest of the game uses from a raw address.
- About 1,790 `unsafe impl` and `unsafe extern` lines remain. Most of them say that a plain data type may be
  shared or zeroed.
- Addresses kept as numbers are checked against the console's memory map before they are used.
- BIOS calls, the wireless library's helpers and most of the sound mixer's memory accesses are safe code now.
  The mixer's output in RAM was compared frame by frame with the previous version and is identical.

**Safer globals**

- Struct and array globals (`gMain`, `gSprites`, `gPlayerParty`, `gPaletteFade`, the battle state, ...) are
  `Global<T>` cells, read and written through the `gl!` macro: `gl!(gMain.newKeys)`,
  `gl!(gSprites[i].x2 += 1)`, `gl!(&raw gMain.state)`. The macro only accepts `.field` and `[local]` paths, so
  no reference into a global outlives one load or store. `static mut`: 724 → 4.
- 909 more functions are safe Rust (unsafe functions 18,947 → 18,040).
- Behaviour unchanged: the intro, Birch's speech, the truck ride, save/load and 31 Pokémon/bag screens match
  the previous build frame for frame.
- Host unit tests build on macOS (link sections only apply to the GBA target).

## v0.5.0 (2026-10-02)

The game code now follows Rust's rules instead of C's, and the C-style port from v0.3.0 is kept next to it.

**Two versions in one repository**

| | `rust/`, Rust rules (main) | `rust-c-style/`, C style |
|---|---|---|
| Build | `make modern` | `make c-style` |
| ROM | `pokeemerald_modern.gba` | `pokeemerald_c_style.gba` |
| `extern "C"` | 0.3% of items (start-up code, BIOS calls, interrupt handlers) | nearly everything |
| Scripts, maps, songs | Rust statics | assembled `data/` objects |

**Main port (`rust/`)**

- Modules reach each other with `use`; functions have the Rust calling convention. Items using C's calling
  convention: 58% → 0.3%.
- Event and battle scripts, maps, songs and multiboot images are Rust statics (`rust/src/asmdata`), generated
  from the assembled data; every build checks all 48,317 addresses and every byte against the assembler's
  output. No assembled object is linked any more.
- `for` loops, variables declared where first set, task and sprite data slots with the C's names
  (`data[tState]`), globals with their real types (`(*gSaveBlock1Ptr).tvShows[i]`).
- Single-value globals are safe `Global<T>` cells; the task scheduler has safe accessors; 2,626 functions are
  safe Rust. About 35 small modules (money, coins, bag, Pokémon data, tasks, clock, flags and vars) are
  idiomatic, safe Rust.

**Both versions**

- Fixed: eggs were drawn mirrored on the summary screen.
- New automated check: 31 screens of Pokémon data (party, every summary page, PC, bag) compared with the C build
  from a generated save.

## v0.3.0 (2026-09-28)

- The game code is regenerated in a readable style: C structs are real Rust types with GCC's layout (checked at
  compile time), fields are reached by name, arrays index like C (`CArray`), constants keep their names.
- About 790k lines of Rust became 420k.
- Detailed README: setup on Linux, macOS and Windows (WSL), building, playing, tests, troubleshooting.

## v0.2.0 (2026-09-28)

- The sound mixer is Rust (it was the last hand-written assembly file of the game). All game code is Rust.

## v0.1.0 (2026-09-27)

- All 310 C files of pokeemerald ported to `no_std` Rust; no C is compiled into the ROM. The sound mixer is
  still assembly.
