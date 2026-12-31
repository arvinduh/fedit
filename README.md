# fedit

A modular Rust toolchain for Nintendo 3DS _Fire Emblem_ save files.

| Game                          | View                  | Edit                                         |
| ----------------------------- | --------------------- | -------------------------------------------- |
| _Awakening_                   | Chapter, battle saves | Yes                                          |
| _Fates_ (all three routes)    | Chapter saves         | [Most values](#edit-fates-and-echoes-saves)  |
| _Echoes: Shadows of Valentia_ | Chapter saves         | [First values](#edit-fates-and-echoes-saves) |

Every command works out which game a save is from.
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
Units that the save still lists as deployed come after those in the camp, and
fallen units come last:

```bash
# View unit stats
cargo run -p fedit-cli -- unit Chapter0 --name frederick
cargo run -p fedit-cli -- unit Chapter0 --index 0

# Mutate level, EXP and stats with bounds validation and a backup
cargo run -p fedit-cli -- unit Chapter0 --name frederick --level 5 --exp 0
cargo run -p fedit-cli -- unit Chapter0 --name frederick --hp 80 --strength 40 --backup
```

### Inspect & Modify Convoy Storage

View the convoy, or update inventory durability in _Awakening_:

```bash
# Inspect convoy
cargo run -p fedit-cli -- convoy Chapter0
cargo run -p fedit-cli -- convoy Chapter0 --json

# Update item uses
cargo run -p fedit-cli -- convoy Chapter0 --slot 0 --uses 25 --backup
```

### Edit Save Slot Parameters

Modify gold, avatar name, difficulty, game mode, or play time in _Awakening_:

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

List support ranks, or change one. Rank S marries two characters, which _Echoes_
doesn't have:

```bash
# List every support, or those of one character
cargo run -p fedit-cli -- supports Chapter0
cargo run -p fedit-cli -- supports Chapter0 --name lissa --json

# Marry two characters, and unlock the paralogue of their child
cargo run -p fedit-cli -- supports Chapter0 \
  --name lissa --with vaike --rank s --fix --backup

# Give Hinata rank A+ with Subaki, which only Fates has
cargo run -p fedit-cli -- supports Chapter0 \
  --name hinata --with subaki --rank a+
```

Rank A+ needs rank A first, and belongs to the character given with `--name`. The
other one can have it with someone else.

Where a save keeps some supports is not known yet, mostly those of a female
Robin in _Awakening_ and those between two children in _Fates_. They are left out
of the list and can't be changed.

### Edit _Fates_ and _Echoes_ Saves

These edits work so far. Other options are refused:

| Option                        | _Fates_                              | _Echoes_                               |
| ----------------------------- | ------------------------------------ | -------------------------------------- |
| `edit --gold`                 | Up to 999,999                        | Up to 999, once the armies share money |
| `edit --silver`               | No                                   | Up to 9,999, as above                  |
| `edit --avatar-name`          | Up to 12 characters                  | No                                     |
| `edit --difficulty`           | Normal, Hard, Lunatic                | Normal, Hard                           |
| `edit --mode`                 | Classic, Casual, Phoenix             | Classic, Casual                        |
| `edit --play-time`            | Up to 999:59:59                      | Up to 999:59:59                        |
| `edit --unlock-paralogue`     | Those the story has reached          | No                                     |
| `edit --lock-paralogue`       | Any that isn't completed             | No                                     |
| `supports --rank`             | Up to S or A+, as the pair allows    | Up to A                                |
| `unit --level`                | Up to the class limit                | Up to 20                               |
| `unit --exp`                  | Up to 99                             | Up to 99                               |
| `unit --gained`               | Up to 80 points in a stat            | Up to 52 points in a stat              |
| `unit --battles, --victories` | Up to 65,535, the most that fits     | Up to 65,535, the most that fits       |
| `unit --boots`                | Up to 2 more movement                | No, use `--gained movement=2`          |
| `unit --class`                | Any that suits the gender            | Same, but none from downloads          |
| `unit --promote`              | From a base to an advanced one       | To the next one, except overclasses    |
| `unit --weapon-exp`           | 1 to 251 with each kind              | No                                     |
| `unit --learn, --forget`      | Skills that can be taught            | No                                     |
| `unit --equip-skills`         | Skills the unit learned              | No                                     |
| `unit --equip, --unequip`     | A weapon the class can use           | No                                     |
| `unit --slot --forge`         | Up to +7                             | Up to 1, 3 or 5 stars for most weapons |
| `unit --slot --uses`          | Up to those of a new item            | No                                     |
| `unit --slot --weapon-name`   | 15 letters, on a forged weapon       | No                                     |
| `unit --give, --take`         | Up to 5 items                        | One item that the unit can use         |
| `convoy --add`                | Up to 99 of a kind, 500 in all       | Up to 100 for each army                |
| `convoy --remove`             | Some or all of an entry              | One slot                               |
| `convoy --entry`              | `--forge`, `--uses`, `--weapon-name` | `--forge`                              |

```bash
cargo run -p fedit-cli -- edit Chapter0 --difficulty normal --mode phoenix
cargo run -p fedit-cli -- unit Chapter0 --name felicia --level 12 --exp 50
cargo run -p fedit-cli -- unit Chapter0 --index 3 --equip-skills "HP +5, Luna"

# Change a class but keep the level, or promote and start over at level 1
cargo run -p fedit-cli -- unit Chapter0 --name silas --class mercenary
cargo run -p fedit-cli -- unit Chapter0 --name silas --promote "Great Knight"

# Change what an Echoes unit is and holds, because a mage can't use a bow
cargo run -p fedit-cli -- unit Chapter0 --name kliff \
  --class archer --take 0 --give "Steel Bow +2"

# Set the points gained in a stat, which works in all three games
cargo run -p fedit-cli -- unit Chapter0 --index 3 \
  --gained speed=12 --gained luck=8

# Give a unit rank S with swords, and teach it a skill
cargo run -p fedit-cli -- unit Chapter0 --index 3 \
  --weapon-exp sword=251 --learn Astra

# Forge and name the weapon in the first slot, which `unit` lists as 0
cargo run -p fedit-cli -- unit Chapter0 --index 3 \
  --slot 0 --forge 2 --weapon-name Fang

# Equip the weapon in the third slot, which moves it to the first
cargo run -p fedit-cli -- unit Chapter0 --index 3 --equip 2

# Give a unit two new items, and take away the one in the first slot
cargo run -p fedit-cli -- unit Chapter0 --index 3 \
  --take 0 --give "Silver Sword +3" --give Vulnerary

# Change the convoy, whose entries `convoy` lists
cargo run -p fedit-cli -- convoy Chapter0 --add Elixir --count 5
cargo run -p fedit-cli -- convoy Chapter0 --remove 12
cargo run -p fedit-cli -- convoy Chapter0 --entry 4 --forge 3

# The same in Echoes, where each army has a convoy
cargo run -p fedit-cli -- convoy Chapter0 --army celica --add Soup

# Swap what a unit holds in Echoes, where there is only slot 0
cargo run -p fedit-cli -- unit Chapter0 --name gray \
  --take 0 --give "Brave Sword +3"
```

In _Fates_ a class brings its own HP, so the current HP changes with it. A weapon
that the new class can't use has to be unequipped, which `--fix` does. `fedit`
doesn't know which rank a weapon needs or what a class's stat caps are, so it
warns when an edit could go past them.

In _Echoes_ the HP stays the same in every class, and what the unit holds has to
suit the new one. The desktop app moves a weapon that doesn't to the army's
convoy. When a unit promotes, the game raises stats that are below the new class's
own. `fedit` doesn't know those, so it leaves the stats alone and says so.
Overclasses can't be given out, because the game shows a unit that gets one this
way as having an unknown class.

Weapon experience starts at 1 for rank E. Rank D starts at 21, C at 51, B at 96,
A at 161 and S at 251.

New items have all their uses. Those that belong to the story, such as Raijinto
or Falchion, can't be given out or removed. Items that only enemies use can't be
given out either, nor those that aren't part of the base game of _Echoes_.
When the last _Fates_ item with a custom name goes, so does the name.

A unit in _Echoes_ equips the item it holds, and starts to learn its combat arts.
The arts it learned before stay, and so does its progress with others.

If several units share a name, `fedit` asks for `--index` before it edits one.
None of these edits has been tried in a game yet.

### Edit Safety

Every edit is checked before it is made, so a save in `fedit` is never worse than
the file it was opened from. An edit that breaks a rule is refused and changes
nothing.

In _Awakening_:

- **Refused:** equipping an item the class can't use, equipping a skill that
  isn't learned or is already equipped, levels above the class limit, HP above
  the maximum, missing forged weapons, duplicate characters, second marriages,
  ending the marriage of a recruited child's parents, paralogues the story hasn't
  reached, IDs `fedit` doesn't know, values over a limit, and any value that
  wouldn't read back as it was set.
- **Made with a warning:** stats above the class cap, classes a character doesn't
  normally have, units that would start a chapter below full HP, and paralogues
  left locked although the story has reached them.

In _Fates_ and _Echoes_, any value over a limit is refused, and so is Phoenix mode
above Normal difficulty, leaving Classic mode in _Fates_ after units have fallen,
equipping a skill twice or one that isn't learned, teaching a skill that only
enemies have or that belongs to one character, a class for the other gender or for
enemies, equipping an item that the class can't use, giving items to units that
aren't with the army, giving out items `fedit` doesn't know, and naming a weapon
that isn't forged. So are second marriages, ending the marriage of a recruited child's
parents, rank A+ without rank A, paralogues the story hasn't reached, and changing
a paralogue to or from completed. In _Echoes_, a support rank also has to wait for
its act and for both characters, and the mode can only change while every unit is
at camp. A unit there can't be given a weapon that its class can't use, or that
belongs to Alm or Celica alone. These are made with a warning: a class that a character doesn't normally
have, more points in a stat, equipping another weapon, more victories than
battles, more than six custom names, paralogues left locked although the story has
reached them, and in _Echoes_ leaving Classic mode after units have fallen, and
giving out the few items with a combat art that `fedit` doesn't know.

A new name for the avatar in _Fates_ also goes wherever My Castle shows the
avatar. The castle and its army keep their own names, such as "Ft. Corrin".

The options of one command count as one edit: either all of them are made or none
is. Add `--fix` to `edit`, `unit`, `supports` or `convoy` to make and print the
suggested fixes along with the edit. Nothing is fixed without it, and no option
skips the rules. Problems the save already had when it was opened don't stop
other edits.

The whole save is checked once more before it is written, and the original is
backed up. `fedit restore` brings it back.

### Disabled Edits

`fedit` refuses edits to _Awakening_ saves that it cannot store correctly yet:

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

### Launch the Desktop App

The desktop app opens the saves of all three games, and offers the edits that
`fedit` can make in each. Build its interface once, and again after changing it,
then start the app:

```bash
npm ci --prefix crates/fedit-gui/ui
npm run build --prefix crates/fedit-gui/ui
cargo run -p fedit-gui
```

Open the folder that holds `Chapter0`, `Global` and the other save files.
Nothing is written until you press Save, which backs up each file before changing
it. `fedit restore` brings a file back.

### Add the Game's Pictures

`fedit` ships without the game's art. Without it, the app shows each unit's
initial and plain icons for items. To add your own pictures, choose their folder
under Save, "The game's pictures", or put them in `./assets/` or the system data
directory (`%LOCALAPPDATA%\fedit\assets` on Windows,
`~/.local/share/fedit/assets` on Linux,
`~/Library/Application Support/fedit/assets` on macOS). Each one can be a `.gif` or
a `.png`:

- `sprites/{class}_{character}`: A character's map sprite in a class (e.g.
  `great_lord_chrom.gif`), or `sprites/{class}_{m|f}` for anyone in it.
- `portraits/{character}`: The large picture on a unit's page (e.g. `chrom.png`).
- `faces/{character}`: The small picture in lists.
- `items/{item}`: An item's icon (e.g. `falchion.png`), or `items/{kind}` for
  every item of a kind (e.g. `sword.png`).
- `skills/{skill}`: A skill's icon (e.g. `aether.png`, `hp_plus_5.png`).

These are for _Awakening_. The same folders for the other games go in `fates/` and
`echoes/` (e.g. `fates/portraits/takumi.png`). Where a unit has no map sprite, as
in all of _Echoes_, its small picture stands in.

## Workspace Architecture

- `crates/fedit-compress`: Zero-I/O Nintendo 0x28 Huffman codec, PMOC container,
  CRC-32.
- `crates/fedit-save`: Block index shared by the 3DS games, rebuilding a save from
  its blocks, game detection, bounds-checked byte reading, and the steps every
  edit goes through: make it on a copy, check the copy, then replace the save.
- `crates/fedit-core`: Shared types, asset resolution, and save directory
  abstractions.
- `crates/fedit-awakening`: FE13 chapter and battle saves (`Save`) and the
  `Global` file (`GlobalSave`), with enums for named values, and the edits that
  are safe so far (`Draft`).
- `crates/fedit-fates`: The same for FE14 chapter saves.
- `crates/fedit-echoes`: The same for FE15 chapter saves.
- `crates/fedit-cli`: Subcommand CLI host and atomic file persistence.
- `crates/fedit-app`: What the desktop app does, without its window: the open
  folder, changes with undo, and what each screen shows.
- `crates/fedit-gui`: The desktop app's window and screens, built on Tauri v2 and
  Svelte 5.
- `docs/game-crates.md`: Names and behavior that the three games' crates share.
- `docs/invariants.md`: _Awakening_'s invariants, data constraints, and domain
  rules.

### Use the Crates

Each game's crate opens a save, changes it and packs it again. All changes happen
inside `edit`, which lends out a draft of the save:

```rust
use fedit_fates::Character;
use fedit_fates::Item;
use fedit_fates::Save;

let mut save = Save::from_bytes(&std::fs::read("Chapter0")?)?;
let leo = save.find(Character::Leo)?;
save.edit(|draft| {
  draft.set_gold(5000);
  let mut leo = draft.unit(leo)?;
  leo.set_level(20);
  leo.set_exp(0);
  leo.give(Item::Vulnerary)?;
  Ok(())
})?;
std::fs::write("Chapter0-edited", save.to_bytes()?)?;
```

The rules run when the block ends. If one of them blocks the result, the save
stays as it was, and the error lists every problem with its suggested fixes.
`edit_with_fixes` makes those fixes too. A fix is an `Edit`, a change as a value,
so a program can show it to the player first and make it with `Draft::make`.

The crates for _Awakening_ and _Echoes_ work the same way, with the same names.
[What every game's crate has in common](docs/game-crates.md) lists the rules they
follow, and what still differs.
