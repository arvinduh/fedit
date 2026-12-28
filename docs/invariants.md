# Fire Emblem: Awakening Domain Invariants

This document specifies the core invariant rules enforced across `fedit` domain
models, save file serialization, unit mutation, and game state transitions.

## 0. Edits

- **One way in:** `Save::edit` and `Save::edit_with_fixes` are the only ways to
  change a `Save`. They lend out a `Draft`, and its methods are the changes that
  can be made. A draft can't outlive the edit it was lent out for.
- **All or nothing:** A draft is a copy, which replaces the save only if no rule
  blocks it and it reads back exactly as it was set. A refused edit changes
  nothing.
- **Never worse than opened:** Problems the save had when it was opened are
  warnings. An edit that adds a blocking problem is refused.
- **Nothing silent:** An edit changes only what it names. Follow-up changes, such
  as unequipping a weapon, are offered as fixes. Each fix is an `Edit`, which is
  a change as a value, so it can be shown first and made with `Draft::make`.
- **Shared with the other games:** `docs/game-crates.md` lists what works the same
  way in the crates for Fates and Echoes.

## 1. Character & Biological Gender Invariants

- **Fixed Gender:** 63 out of 65 playable characters possess immutable
  biological gender (e.g. Chrom is strictly male; Lucina is strictly female).
- **Variable Gender:** Exactly two characters possess mutable gender: Robin
  (avatar) and Morgan (child).
- **Inverse Avatar Child Invariant:** Morgan's biological gender is strictly the
  opposite of Robin's biological gender.
- **Save File Identifiers (PID):**
  - Robin: `0` (Male), `1` (Female).
  - Morgan: `39` (Male), `40` (Female).
  - Avatar Logbook units and Einherjar: `2` (`Character::Logbook`). Any number
    of units can share it, and each has its own name and gender in its avatar
    record.
- **Asset And Flaw:** Stored in the avatar record as 1 to 8, in the order of the
  stats. They change the base stats and caps of every unit with such a record.

## 2. Story Anchors & Permadeath Safeguards

- **Story Anchors:** Chrom, Robin, and Lucina are designated story anchor units
  required for cutscene progression and game-over trigger checks.
- **Permadeath Protection:** Story anchor units can never be assigned
  `UnitStatus::Dead`. Attempting to kill an anchor unit returns
  `Error::AnchorUnitProtected`.
- **Fallen Units:** A unit has fallen if it is in the save's group of fallen
  units, whatever its HP. In Classic mode it is dead. In Casual mode it retreated
  and returns after the battle. So the mode can't be changed while units are in
  this group.
- **Battle Saves:** A save was made during a battle if it holds a battle map. One
  made between chapters can still list units as deployed, and those can be edited
  like the units in the camp.
- **Force Deployment:** Chrom and Robin are mandatory deployments in main story
  chapters.

## 3. Class Eligibility & Equipment Constraints

- **Gender-Exclusive Classes:**
  - Male-only: Barbarian, Berserker, Fighter, Warrior, Dread Fighter.
  - Female-only: Pegasus Knight, Falcon Knight, Dark Flier, Troubadour,
    Valkyrie, Dancer, Bride.
- **Gender-Paired Auto-Resolution:** Mutating a unit's biological gender
  automatically resolves reciprocal class pairs (e.g. Priest <-> Cleric,
  War Monk <-> War Cleric). If a class is exclusive and has no reciprocal
  equivalent, the reclassing is rejected.
- **Equipped Weapon Fits The Class:** A class change is refused while the unit
  has a weapon equipped that the new class can't use. Unequipping it is offered
  as a fix.
- **Single Equipped Weapon Invariant:** At most one weapon slot can have the
  equipped flag (`0x1000`) set at any time.

## 4. Paralogues & Child Units

- **Where It Is Stored:** The PAMG block has 29 bytes for each map, from byte 62.
  Map 0 is the Prologue, 1 to 25 are the chapters, 26 is the Endgame, and the
  paralogues follow. The second byte is 0 if the map is locked, 1 if it was
  completed, and 2 if it is unlocked.
- **When A Paralogue Unlocks:** Paralogues 1, 2, 3, 4 and 17 wait for chapters 3,
  5, 7, 9 and 18. Paralogues 5 to 16 wait for chapter 13 and for the marriage of
  the child's fixed parent. Unlocking one earlier is refused, and so is an edit
  that takes away what an unlocked one needs. Locking it is offered as a fix.
- **Left Locked:** A paralogue that the story has reached but that is locked gets a
  warning, with a fix that unlocks it.
- **Completed Paralogues:** The save also keeps a record of the battle, which
  `fedit` can't create. So a paralogue can't be changed to or from completed.
- **Paralogues 18 To 23:** They open with SpotPass data, which isn't in the save, so
  they can't be changed.
- **Recorded Parents:** A child's record names both parents, and copies Robin's
  asset and flaw if Robin is one of them. The two have to stay married.

## 5. Supports & Marriages

- **Where It Is Stored:** Each unit's record has one byte for each possible partner,
  in an order of its own. Both records of a pair hold the same points. The places
  that no save has settled are unknown, and those supports can't be changed.
- **Ranks:** The points a rank needs depend on the pair: 5, 10, 16 and 22 for most,
  as few as 3, 8, 13 and 18 for the fastest. Friends have no rank S.
- **One Spouse:** A character has rank S with one other character at most. A second
  one is refused until the first is lowered.
- **Pairs:** Only characters who can support each other in the game can have a rank,
  and both have to be in the army.
- **Family:** A child has no support of this kind with its parents or siblings.
- **Chrom:** Chrom marries in chapter 11 at the latest, and what else the save
  keeps about it is not decoded. So the marriage can't be changed after that.

## 6. Numerical Boundaries & Growth Caps

- **Hit Points:** Maximum HP stops at the class's cap, even if the unit has gained
  more points, and the HP +5 skill adds 5 to that. Current HP is between 1 and the
  maximum. A tonic adds up to 5 more during a battle.
- **Combat Stats:** Base combat attributes (Strength, Magic, Skill, Speed, Luck,
  Defense, Resistance) are bounded between 0 and 80.
- **Stat Growths:** Points gained from leveling are stored as a signed byte.
  Einherjar can have negative ones, but edits can't create them.
- **Level And Experience:** Levels start at 1 and stop at 20, or at 30 for classes
  that can't promote. Experience stops at 99.
- **Movement:** Boots add up to 91, so that even the fastest class stays below 100.
- **Gold And Renown:** Up to 999,999 each.
- **Play Time:** Stored as frames, 60 for each second, up to 999:59:59.
- **Values Past A Limit:** A save that has one still opens. An edit can't add one,
  and the closest allowed value is offered as a fix.
- **Army Size:** The game's limit isn't known. Real saves hold up to 55 units, and
  the file has room for 255 in each group.
- **Weapon Ranks:** Weapon proficiency exp is bounded between 0 and 90, which is
  rank A.
- **Item Durability:** Uses are stored in 12 bits, so more than 4095 return
  `ItemError::TooManyUses`.
