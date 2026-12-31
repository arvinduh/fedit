# What Every Game's Crate Has In Common

`fedit-awakening`, `fedit-fates` and `fedit-echoes` each model the saves of one
game. The games store different things, so the crates share no save type. What
they do have in common has the same name, shape and behavior in all three, so
that code for one game reads like code for another.

`crates/fedit-core/tests/same_everywhere.rs` runs the same code against all
three. Add to it when a crate gains something that another one already has.

## Opening And Writing

- **From memory only:** A `Save` holds every byte of the file once, either in a
  type that gives it a meaning or in a block that is kept as it was. Writing it
  uses nothing but that. The opened file isn't kept.
- **Read in full or refused:** `Save::from_bytes` builds the save again right
  away, and refuses it with `Error::Unaccounted` if any byte would change.
- **Odd values still open:** A save with a value past a limit opens, so that it can
  be repaired. Only what has no meaning, or would be misread, is refused.

## Names

- **Crate root:** The types that most code needs can be imported from the root:
  `Save`, `Draft`, `UnitDraft`, `ConvoyDraft`, `Edit`, `UnitEdit`, `ConvoyEdit`,
  `UnitId`, `Group`, `Unit`, `Applied`, `Rejected`, `Problem`, `Fix`, `Rule`,
  `Error`, `Character`, `Class`, `Item`, `HeldItem`, `Difficulty`, `StatKind`,
  `PlayTime`, `Mode`, `Support` and `SupportRank`, and also `Skill`, `WeaponKind`,
  `ParalogueState`, `ParalogueNeed` and `AvatarCustomization` where the game has
  them.
- **Reading mirrors writing:** `save.gold()` goes with `draft.set_gold(..)`, and
  `unit.level()` with `unit.set_level(..)`. A draft can also be read like what it
  changes, and shows the changes so far.
- **Verbs:** `set_*` replaces a value. `learn` and `forget` change one skill, and
  `equip_skills` replaces the whole list. `equip` takes the slot of the weapon, or
  `None` to unequip.
  `give` and `take` move an item to and from a unit, `add` and `remove` to and
  from storage, and `forge` changes a weapon. A unit in Echoes has one slot, and
  what it holds is equipped, so there is no `equip`.
- **One name for one thing:** `Item` is a kind of item, and `HeldItem` is one that
  somebody has. `equipped_skills` always returns five slots, where `None` is an
  empty one. `position` is `None` for a unit that isn't on the map.

## Finding Units

- `save.units()` lists the player's units with their `UnitId`, `save.group(..)`
  those in one place, and `save.unit(id)` returns one.
- `save.find(Character::..)` returns the one unit that is this character. It fails
  if there is none or if there are several, so an edit never picks one by chance.
- A `UnitId` is a `Group` and a place in it, so it says where the unit is.

## Editing

- **One way in:** `save.edit(|draft| ..)` is the only way to change a save. The
  draft is a copy. It replaces the save if no rule blocks it and it reads back as
  it was set, and is dropped otherwise.
- **Setters refuse only what has no place:** A slot that doesn't exist is an error
  right away. A setter that always has a place returns nothing.
- **Limits are rules:** A value past a limit is refused when the edit ends, with the
  closest value that is allowed as a fix. `edit_with_fixes` makes it.
- **Fixes are values:** An `Edit` mirrors the draft's methods one to one, and
  `draft.make(&edit)` calls them. It exists so that a fix can be shown before it is
  made. Code that knows what it wants calls the methods.
- **Never worse than opened:** Problems from before are warnings, and stop nothing.
  A problem of an item, such as a forge level past the limit, stays the same one
  when the item is moved. A copy of the item would be a new problem.
- **Two copies stay the same:** The file select header repeats some of the
  campaign. The campaign's copy is the one that is read, and an edit sets both.

## The Avatar

Awakening and Fates have one. Echoes doesn't.

- **All choices at once:** `save.avatar()` returns an `AvatarCustomization`, and
  `draft.set_avatar(&choices)` writes what differs from it wherever the save has
  it. That includes the header, the children and, in Fates, My Castle.
- **Good and bad stats:** They are the `asset` and `flaw` in Awakening, and the
  `boon` and `bane` in Fates. Changing them gives the warning `Rule::StatCap` in
  Fates.
- **What the game doesn't have:** A build, face, hair style, voice or birthday that
  can't be chosen is an error from the setter in Awakening. In Fates it is
  `Rule::AvatarChoice` or `Rule::Birthday`, with a fix.
- **Whose avatar:** Those of other players can be in a save too. `save.avatar()`
  is the player's own.

## Classes

- **Changing one:** `set_class` keeps the level and the points gained, like a seal
  that changes the class. In Fates and Echoes, `promote` starts over at level 1.
- **Which ones:** A class for the other gender, or one that only enemies have, is
  refused with `Rule::ClassAllowed`. One the character doesn't normally have only
  gives the warning `Rule::ClassUsual`.
- **What it can use:** An equipped item that the new class can't use is refused
  with `Rule::EquippedItem`, and the fix unequips it. Only the kind of weapon
  counts. The rules don't look at weapon ranks. Units in Echoes always equip what
  they hold, so there it has to be taken in the same edit.

## Stats

- **Points gained:** `set_growth` sets the points a unit gained in one stat. The
  game adds the base stats of the character and the class to them. Fates and
  Echoes don't store the totals, so `fedit` can't show them yet.
- **Caps:** Points that no unit can have are refused with `Rule::StatLimit`. In
  Fates and Echoes, a cap also depends on stats `fedit` doesn't know, so raising
  points gives the warning `Rule::StatCap`.
- **Current HP:** In Fates and Echoes, `set_growth` changes the current HP by the
  same amount.
- **Movement:** In Awakening and Fates, `set_boots` sets the extra movement from
  Boots, and more than a unit can have is refused with `Rule::BootsLimit`. In
  Echoes, movement is one of the stats that `set_growth` changes.

## Items

- **An `Item` is a new one:** `give` and `add` take a `HeldItem`, or an `Item`,
  which stands for a new one with all its uses.
- **Moving one:** What `take` and `remove` return can be given to someone else, as
  it was. The rules only look at the result, so an item can be moved within one
  `edit` even if it has to stay in the save.
- **Not everything can be given out:** In Fates and Echoes, `Item::restriction`
  says why not. An item with one, or one with no known name, can only be moved or
  removed, and an item of the story only moved.

## Supports

- **A pair has one rank:** `save.support(a, b)` returns it, and
  `draft.set_support(a, b, rank)` changes it everywhere the save has it.
  `supports_of` lists those of one character.
- **What a pair can reach:** `a.highest_support_with(b)` says so. A rank above that
  has no place in the save, so the setter refuses it.
- **Places that aren't known:** In Awakening and Fates, which number belongs to
  which pair was worked out from saves. No save has settled some of them, and those
  supports can't be read or changed. Echoes names both characters in each record.

## Marriages And Paralogues

Awakening and Fates have these. Echoes has neither.

- **Marriage is rank S:** `save.spouse_of(character)` returns who they are married
  to.
- **Who has to stay married:** A second marriage is refused with
  `Rule::OneSpouse`, and a child whose parents aren't married with
  `Rule::ParentsMarried`.
- **Paralogues go by their number:** `save.paralogue(number)` returns a
  `ParalogueState`, and `paralogue_need` says what the story still needs for it.
  One it doesn't need anything for but that is locked gives the warning
  `Rule::ParalogueOpen`, and one unlocked too early is refused with
  `Rule::ParalogueReached`. None can be changed to or from completed.
- **Children:** `child.paralogue()` returns the number of the one they join in, and
  `child.primary_parent()` the parent who is always the same.

## What Still Differs

- Awakening lists some edits that are always refused, because `fedit` can't store
  them yet: `Edit::{Chapter, AddUnit, RemoveUnit, Battle}` and
  `UnitEdit::{Status, Available}`. The other two crates leave such edits out.
- A number with no known name is a variant in Awakening, such as
  `Item::Unknown(300)`. In the other two it is an ID, such as `ItemId(300)`, whose
  `known()` returns the named value if there is one.
- Units that fell in Classic mode are in a group of their own in Awakening and
  Fates, and the mode can't change while there are any. Which units those are in
  Echoes isn't known. It counts how often each unit fell, so leaving Classic gives
  the warning `Rule::FallenInClassic` if any did, and `Rule::ModeAtCamp` refuses to
  change it while units are away from the camp.
- Each game stores items in its own way. Awakening's convoy adds up the uses of an
  item. Fates stacks identical items in entries, and Echoes has slots with one
  item each, in a convoy for each army.
- Awakening has no `Item::restriction` yet.
- A unit in Echoes holds one item and has it equipped, so `Rule::EquippedItem`
  already refuses to give it a weapon that it can't use. The item also decides
  which combat arts the unit learns, so `give` and `take` change those too, like
  the game. `Item::arts` lists them. For the three items that teach one whose ID
  isn't known, giving them out gives the warning `Rule::ItemArts`.
- Fates has two numbers for most classes, one for each gender. `set_class` takes the
  one it is given, and the fix for the wrong one is `Class::for_gender`.
- Awakening has a rule for the current HP. Fates can't, because it doesn't know
  what a character's own HP is. There, changing the class or the skill "HP +5"
  changes the current HP by the same amount. It can't be set by itself either,
  because units are always at full HP between battles.
- Where Fates keeps the extra movement from Boots comes from one public save. Six
  of its units have 1 or 2 there, and no other save has any.
- In Fates the equipped item is always the first one, so `equip` moves it there.
  The skills there that belong to one character can't be learned or forgotten.
- Classes from downloaded content can't be given out in Echoes. A unit there
  keeps its HP in every class. The game also raises stats that are below those of
  a new class, which `fedit` doesn't know, so each change gives the warning
  `Rule::ClassStats`. `Class::promotions` lists what a class leads to.
- Male villagers and female cavaliers are missing from the classes in Echoes,
  because no public save has one to take the ID from.
- In Echoes, a support rank is refused before its act with `Rule::SupportReached`,
  and until both characters have joined with `Rule::SupportJoined`.
- Only Fates has rank A+. It is stored for one of the two, with
  `unit.set_a_plus_partner(..)`, and needs rank A.
- Weapon experience is an array in Awakening, and a struct with a field for each
  kind in Fates.
