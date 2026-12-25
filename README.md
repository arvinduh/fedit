# fedit

A modular Rust toolchain for Nintendo 3DS _Fire Emblem_ save files.

| Game                          | View                  | Edit |
| ----------------------------- | --------------------- | ---- |
| _Awakening_                   | Chapter, battle saves | Yes  |
| _Fates_ (all three routes)    | Chapter saves         | No   |
| _Echoes: Shadows of Valentia_ | Chapter saves         | No   |

`inspect`, `roster`, `unit` and `convoy` work out which game a save is from.
_Fates_ and _Echoes_ keep only the stat points a unit gained, not its base stats,
so `fedit` shows those points instead of the totals in the game.

## Usage

### Global Options

- `-v, --verbose`: Increase logging verbosity (`-v` = info, `-vv` = debug,
  `-vvv` = trace).
- `-q, --quiet`: Silence non-error output.

### Inspect Save Metadata

Inspect campaign gold, play time, avatar details, and CRC-32 integrity:

```bash
cargo run -p fedit-cli -- inspect Chapter0
cargo run -p fedit-cli -- inspect Global
```

### Inspect Character Roster

View all character slots in tabular form or as JSON:

```bash
cargo run -p fedit-cli -- roster Chapter0
cargo run -p fedit-cli -- roster Chapter0 --json
```

### Inspect & Mutate Character Stats

Target characters by case-insensitive name or by their index in the roster.
Units that the save still lists as deployed come after those in the camp:

```bash
# View unit stats
cargo run -p fedit-cli -- unit Chapter0 --name frederick
cargo run -p fedit-cli -- unit Chapter0 --index 0

# Mutate stats with bounds validation and upfront backup
cargo run -p fedit-cli -- unit Chapter0 --name frederick --hp 80 --strength 40 --backup
```

### Inspect & Modify Convoy Storage

View or update convoy inventory durability:

```bash
# Inspect convoy
cargo run -p fedit-cli -- convoy Chapter0
cargo run -p fedit-cli -- convoy Chapter0 --json

# Update item uses
cargo run -p fedit-cli -- convoy Chapter0 --slot 0 --uses 25 --backup
```

### Edit Save Slot Parameters

Modify gold, avatar name, difficulty, game mode, or play time:

```bash
cargo run -p fedit-cli -- edit Chapter0 \
  --gold 999999 \
  --avatar-name Morgan \
  --difficulty lunatic \
  --mode casual \
  --play-time 150:00:00 \
  --backup
```

Unlock a paralogue that the story has reached, or lock it again. `inspect` lists
which ones are unlocked:

```bash
cargo run -p fedit-cli -- edit Chapter0 --unlock-paralogue 5
cargo run -p fedit-cli -- edit Chapter0 --lock-paralogue 5
```

### Inspect & Change Supports

List support ranks, or change one. Rank S marries two characters:

```bash
# List every support, or those of one character
cargo run -p fedit-cli -- supports Chapter0
cargo run -p fedit-cli -- supports Chapter0 --name lissa --json

# Marry two characters, and unlock the paralogue of their child
cargo run -p fedit-cli -- supports Chapter0 \
  --name lissa --with vaike --rank s --fix --backup
```

Where a save keeps some supports is not known yet, mostly those of a female
Robin. They are left out of the list and can't be changed.

### Edit Safety

Every edit is checked before it is made, so a save in `fedit` is never worse than
the file it was opened from. An edit that breaks a rule is refused and changes
nothing.

- **Refused:** equipping an item the class can't use, equipping a skill that
  isn't learned or is already equipped, levels above the class limit, HP above
  the maximum, missing forged weapons, duplicate characters, second marriages,
  ending the marriage of a recruited child's parents, paralogues the story hasn't
  reached, IDs `fedit` doesn't know, values that are out of range, and any value
  that wouldn't read back as it was set.
- **Made with a warning:** stats above the class cap, classes a character doesn't
  normally have, units that would start a chapter below full HP, and paralogues
  left locked although the story has reached them.

The options of one command count as one edit: either all of them are made or none
is. Add `--fix` to `edit`, `unit`, `supports` or `convoy` to make and print the
suggested fixes along with the edit. Nothing is fixed without it, and no option skips the
rules. Problems the save already had when it was opened don't stop other edits.

The whole save is checked once more before it is written, and the original is
backed up. `fedit restore` brings it back.

### Disabled Edits

`fedit` refuses edits that it cannot store correctly yet:

- Chapter and Lunatic+
- Completing a paralogue, and those that open with SpotPass data
- Game mode while units have fallen, and game mode or paralogues during a battle
- Chrom's marriage after chapter 11
- Avatar gender
- Killing, retreating or reviving a unit
- Adding, removing or replacing units
- Moving units on the battle map, and editing units that are on it

### Decompress & Repack Containers

Extract raw payload and preview sidecars, or repack modified payloads. These
commands work on raw bytes, so `repack` does not check the save:

```bash
# Unpack PMOC container to raw payload
cargo run -p fedit-cli -- unpack Chapter0 -o payload.bin -p preview.bin --json

# Repack payload into PMOC container
cargo run -p fedit-cli -- repack payload.bin -p preview.bin -o repacked.sav
```

### Launch Desktop Graphical Interface

Launch the Tauri desktop UI to visually inspect and edit campaign saves:

```bash
# Launch empty interface (use Open Folder / Open File in toolbar)
cargo run -p fedit-gui
```

### Visual Assets & Custom Sprites

The desktop application resolves visual assets from either a portable local
`./assets/` folder (adjacent to the executable or repository root) or the system
data directory (`%LOCALAPPDATA%\fedit\assets` on Windows,
`~/.local/share/fedit/assets` on Linux,
`~/Library/Application Support/fedit/assets` on macOS):

- `assets/portraits/{slug}.png`: Character portrait avatars (e.g. `chrom.png`).
- `assets/skills/{slug}.png`: Skill badges (e.g. `aether.png`, `hp_plus_5.png`).
- `assets/items/{slug}.png`: Weapon and item icons (e.g. `falchion.png`,
  `sword.png`).
- `assets/sprites/{slug}_{m|f}.png`: Class map sprites (e.g. `lord_m.png`),
  recolored dynamically with the character's or Avatar's custom hair RGB.

If assets are not present on disk, the interface gracefully falls back to
clean vector initials badges and category glyphs.

## Workspace Architecture

- `crates/fedit-compress`: Zero-I/O Nintendo 0x28 Huffman codec, PMOC container,
  CRC-32.
- `crates/fedit-save`: Block index shared by the 3DS games, game detection,
  bounds-checked byte reading, and the steps every edit goes through: make it
  on a copy, check the copy, then replace the save.
- `crates/fedit-core`: Shared types, asset resolution, and save directory
  abstractions.
- `crates/fedit-awakening`: FE13 domain models (`SaveSlot`, `GlobalSave`,
  `Preview`, `Unit`, `Convoy`, `Paralogue`, `AvatarCustomization`).
- `crates/fedit-fates`: FE14 chapter saves (`ChapterSave`, `Campaign`, `Unit`,
  `ConvoyItem`), with enums for `Character`, `Class`, `Item`, `Skill` and
  `Chapter`, and the edits that are safe so far (`Edit`, `UnitEdit`).
- `crates/fedit-echoes`: FE15 chapter saves (`ChapterSave`, `Campaign`, units,
  both convoys) with enums for named values, and the edits that are safe so far
  (`Edit`, `UnitEdit`).
- `crates/fedit-cli`: Subcommand CLI host and atomic file persistence.
- `crates/fedit-gui`: Desktop graphical interface built on Tauri v2 and Svelte 5
  with Material 3 Expressive motion and typography.
- `docs/invariants.md`: System-wide invariants, data constraints, and domain
  rules.
