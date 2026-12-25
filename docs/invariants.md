# Fire Emblem: Awakening Domain Invariants

This document specifies the core invariant rules enforced across `fedit` domain
models, save file serialization, unit mutation, and game state transitions.

## 0. Edits

- **One way in:** `Save::apply`, `Save::apply_all` and
  `Save::apply_all_with_fixes` are the only ways to change a `Save`. Every
  possible change is a variant of `Edit`.
- **All or nothing:** Edits are made on a copy, which replaces the save only if
  no rule blocks it and it reads back exactly as it was set. A refused edit
  changes nothing.
- **Never worse than opened:** Problems the save had when it was opened are
  warnings. An edit that adds a blocking problem is refused.
- **Nothing silent:** An edit changes only what it names. Follow-up changes, such
  as unequipping a weapon, are offered as fixes, and each fix is an `Edit`.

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
  and returns after the battle.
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

## 4. Paralogues & Child Unit Lifecycle

- **Chapter 13 Gate:** Child paralogues (Paralogues 5 through 16) cannot be
  unlocked before Chapter 13 is cleared. Attempting to set them to `Unlocked`
  before Chapter 13 returns `Error::ChildParalogueGatedByChapter13`.
- **Parental S-Rank Prerequisite:** A child paralogue cannot be unlocked unless
  the child's canonical primary parent (mother, or Chrom for Lucina) has an
  active S-Rank marriage in the support table.
- **Roster Presence Invariant:** A completed child paralogue cannot be reverted
  to `Locked` or `Unlocked` if the corresponding child unit currently exists
  within the player's active roster (`Error::ChildInRosterParalogueConflict`).
  The child unit must be removed from the roster prior to resetting stage
  progression.

## 5. Support Affinity & Marriage Bounds

- **Monogamy Invariant:** A character may hold an S-Rank romantic support with
  at most one spouse simultaneously.
- **Support Pair Eligibility:** Only canonically compatible character pairs
  can establish support ranks. Incompatible pairs return
  `Error::IncompatibleSupportPair`.

## 6. Numerical Boundaries & Growth Caps

- **Hit Points:** Maximum HP stops at the class's cap, even if the unit has gained
  more points, and the HP +5 skill adds 5 to that. Current HP is between 1 and the
  maximum. A tonic adds up to 5 more during a battle.
- **Combat Stats:** Base combat attributes (Strength, Magic, Skill, Speed, Luck,
  Defense, Resistance) are bounded between 0 and 80.
- **Stat Growths:** Points gained from leveling are stored as a signed byte.
  Einherjar can have negative ones, but edits can't create them.
- **Play Time:** Stored as frames, 60 for each second.
- **Army Size:** The game's limit isn't known. Real saves hold up to 55 units, and
  the file has room for 255 in each group.
- **Weapon Ranks:** Weapon proficiency exp is bounded between 0 and 90, which is
  rank A.
- **Item Durability:** Uses byte is masked to 12 bits (`0..=4095`). Values
  exceeding 4095 return `Error::DurabilityOverflow`.
