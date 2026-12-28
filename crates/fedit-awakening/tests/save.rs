//! Integration tests for save parsing, mutation, and roundtrips.

use fedit_awakening::Character;
use fedit_awakening::ConvoyEdit;
use fedit_awakening::Edit;
use fedit_awakening::ForgesEdit;
use fedit_awakening::Forging;
use fedit_awakening::Group;
use fedit_awakening::HeldItem;
use fedit_awakening::Item;
use fedit_awakening::ItemKind;
use fedit_awakening::Save;
use fedit_awakening::StatKind;
use fedit_awakening::Unit;
use fedit_awakening::UnitEdit;
use fedit_awakening::UnitId;

const CHAPTER0: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter0");
const MAP0: &[u8] = include_bytes!("fixtures/20200831-225628/Map0");

/// Returns a save's file contents.
fn write(save: &Save) -> Vec<u8> {
  save.to_bytes().expect("pack save")
}

/// Returns the units in the camp.
fn camp(save: &Save) -> &[Unit] {
  save.group(Group::Camp)
}

/// Returns the one unit that is this character.
fn unit(save: &Save, character: Character) -> &Unit {
  let id = save.find(character).expect("character in the army");
  save.unit(id).expect("unit there")
}

/// Edits every kind of `values` of the camp unit at `index`.
fn set_all<T: Copy>(
  save: &mut Save,
  index: usize,
  values: &[T],
  edit: impl Fn(T) -> UnitEdit,
) {
  let unit = UnitId::camp(index);
  let edits: Vec<Edit> =
    values.iter().map(|&v| Edit::Unit(unit, edit(v))).collect();
  save
    .edit_with_fixes(|draft| draft.make_all(&edits))
    .expect("edit unit");
}

#[test]
fn test_chapter0_save_roundtrip() {
  let mut slot = Save::from_bytes(CHAPTER0).expect("parse slot");
  assert_eq!(slot.preview().avatar_name(), "Robin");
  assert_eq!(slot.preview().chapter_label(), "Chapter 19");
  assert_eq!(slot.preview().chapter_title(), "The Conqueror");
  assert_eq!(
    slot.preview().difficulty(),
    Some(fedit_awakening::Difficulty::Lunatic)
  );
  assert_eq!(camp(&slot).len(), 25);
  let sayri = unit(&slot, Character::SayRi);
  assert_eq!(sayri.hp.total(), 43);
  assert_eq!(sayri.strength.total(), 19);
  assert_eq!(sayri.magic.total(), 8);
  assert_eq!(sayri.skill.total(), 26);
  assert_eq!(sayri.speed.total(), 29);
  assert_eq!(sayri.luck.total(), 22);
  assert_eq!(sayri.defense.total(), 14);
  assert_eq!(sayri.resistance.total(), 12);
  assert_eq!(slot.convoy().len(), 55);
  assert_eq!(slot.gold(), 11_575);

  slot
    .edit(|draft| draft.make(&Edit::Gold(999_999)))
    .expect("set gold");
  assert!(
    slot
      .edit(|draft| draft.make(&Edit::Gold(1_000_000)))
      .is_err()
  );
  let frederick = unit(&slot, Character::Frederick);

  assert_eq!(frederick.character(), Character::Frederick);
  assert_eq!(frederick.class(), fedit_awakening::Class::GreatKnight);
  assert!(frederick.level() >= 1);
  assert_eq!(
    frederick.status(),
    fedit_awakening::roster::UnitStatus::Active
  );

  let chrom = unit(&slot, Character::Chrom);
  assert_eq!(chrom.character(), Character::Chrom);
  assert_eq!(chrom.class(), fedit_awakening::Class::GreatLord);
  assert_eq!(chrom.status(), fedit_awakening::roster::UnitStatus::Active);

  let cordelia = unit(&slot, Character::Cordelia);
  assert_eq!(cordelia.character(), Character::Cordelia);
  assert_eq!(cordelia.class(), fedit_awakening::Class::PegasusKnight);
  assert_eq!(
    cordelia.status(),
    fedit_awakening::roster::UnitStatus::Active
  );

  let olivia = unit(&slot, Character::Olivia);
  assert_eq!(olivia.character(), Character::Olivia);
  assert_eq!(olivia.class(), fedit_awakening::Class::Dancer);
  assert_eq!(olivia.status(), fedit_awakening::roster::UnitStatus::Active);

  for edit in [
    Edit::Unit(UnitId::camp(0), UnitEdit::Stat(StatKind::Hp, 99)),
    Edit::Unit(UnitId::camp(0), UnitEdit::Stat(StatKind::Strength, 44)),
    Edit::Convoy(ConvoyEdit::Uses {
      item: slot.convoy()[0].item(),
      uses: 42,
    }),
  ] {
    slot.edit(|draft| draft.make(&edit)).expect("make edit");
  }
  assert_eq!(slot.gold(), 999_999);

  let repacked = write(&slot);
  let reloaded = Save::from_bytes(&repacked).expect("reload slot");
  assert_eq!(reloaded.preview().avatar_name(), "Robin");
  assert_eq!(reloaded.preview().chapter_label(), "Chapter 19");
  assert_eq!(
    reloaded.preview().difficulty(),
    Some(fedit_awakening::Difficulty::Lunatic)
  );
  assert_eq!(reloaded.gold(), 999_999);
  assert_eq!(camp(&reloaded).len(), 25);
  assert_eq!(camp(&reloaded)[0].hp.total(), 99);
  assert_eq!(camp(&reloaded)[0].strength.total(), 44);
  assert_eq!(reloaded.convoy().len(), 55);
  assert_eq!(reloaded.convoy()[0].uses(), 42);
}

#[test]
fn test_map0_save_roundtrip() {
  let slot = Save::from_bytes(MAP0).expect("parse map0 slot");
  assert_eq!(camp(&slot).len(), 9);
  assert_eq!(slot.group(Group::Deployed).len(), 2);
  assert_eq!(slot.group(Group::Enemy).len(), 4);
  assert_eq!(slot.convoy().len(), 5);
  let repacked = write(&slot);
  let reloaded = Save::from_bytes(&repacked).expect("reload map0");
  assert_eq!(camp(&reloaded).len(), 9);
  assert_eq!(reloaded.group(Group::Deployed).len(), 2);
  assert_eq!(reloaded.group(Group::Enemy).len(), 4);
  assert_eq!(reloaded.convoy().len(), 5);
}

#[test]
fn test_avatar_customization_can_be_neutral() {
  let mut slot = Save::from_bytes(CHAPTER0).expect("parse slot");
  let mut custom = slot.avatar().expect("read avatar");
  assert_eq!(custom.name, "Robin");
  assert_eq!(custom.gender, fedit_awakening::roster::Gender::Female);
  custom.flaw = custom.asset;
  assert!(slot.edit(|draft| draft.set_avatar(&custom)).is_ok());
}

#[test]
fn test_growths_and_weapon_ranks() {
  let mut slot = Save::from_bytes(CHAPTER0).expect("parse slot");
  let chrom_idx = slot.find(Character::Chrom).expect("Chrom").index;

  set_all(&mut slot, chrom_idx, &[StatKind::Hp], |kind| {
    UnitEdit::Growth(kind, 42)
  });
  set_all(&mut slot, chrom_idx, &[ItemKind::Sword], |kind| {
    UnitEdit::WeaponExp(kind, 75)
  });
  assert_eq!(camp(&slot)[chrom_idx].growths()[0], 42);
  assert_eq!(camp(&slot)[chrom_idx].weapon_exp()[0], 75);

  set_all(&mut slot, chrom_idx, &StatKind::ALL, |kind| {
    UnitEdit::Stat(kind, 99)
  });
  let kinds = [
    ItemKind::Sword,
    ItemKind::Lance,
    ItemKind::Axe,
    ItemKind::Bow,
    ItemKind::Tome,
    ItemKind::Staff,
  ];
  set_all(&mut slot, chrom_idx, &kinds, |kind| {
    UnitEdit::WeaponExp(kind, 90)
  });
  for stat in camp(&slot)[chrom_idx].stats() {
    assert_eq!(stat.total(), 99);
  }
  assert_eq!(*camp(&slot)[chrom_idx].weapon_exp(), [90; 6]);

  let repacked = write(&slot);
  let reloaded = Save::from_bytes(&repacked).expect("reload slot");
  let reloaded_chrom = unit(&reloaded, Character::Chrom);
  for stat in reloaded_chrom.stats() {
    assert_eq!(stat.total(), 99);
  }
  assert_eq!(*reloaded_chrom.weapon_exp(), [90; 6]);
}

fn forge(name: &str, might: i8, hit: i8, crit: i8) -> Edit {
  Edit::Convoy(ConvoyEdit::AddForged {
    base: Item::IronSword,
    forging: Forging {
      name: name.to_string(),
      might,
      hit,
      crit,
    },
    uses: Some(30),
  })
}

#[test]
fn test_forged_weapon_lifecycle() {
  let mut slot = Save::from_bytes(CHAPTER0).expect("parse slot");
  slot
    .edit(|draft| draft.make(&forge("SuperBlade", 5, 10, 5)))
    .expect("forge weapon");
  assert_eq!(slot.forges().len(), 1);
  assert_eq!(slot.forges()[0].name(), "SuperBlade");
  let position = slot.forges()[0].position();
  assert!(slot.is_forge_in_use(position));

  let give = UnitEdit::ForgedItem {
    slot: 4,
    position,
    uses: Some(40),
  };
  let give = Edit::Unit(UnitId::camp(0), give);
  slot.edit(|draft| draft.make(&give)).expect("give to unit");
  let id = slot.convoy().forged_item_id(position).expect("item id");
  let carried = camp(&slot)[0].item(4).map(HeldItem::id);
  assert_eq!(carried, Some(id));

  let change = Edit::Forges(ForgesEdit::Change {
    position,
    forging: Forging {
      name: "Better".to_string(),
      might: 6,
      ..Forging::default()
    },
  });
  slot
    .edit(|draft| draft.make(&change))
    .expect("change weapon");
  assert_eq!(slot.forges()[0].name(), "Better");
  assert_eq!(slot.forges()[0].might(), 6);

  let remove = Edit::Forges(ForgesEdit::Remove { position });
  let unused = Edit::Forges(ForgesEdit::RemoveUnused);
  assert!(matches!(
    slot.edit(|draft| draft.make(&remove)),
    Err(fedit_awakening::Error::ForgeInUse { .. })
  ));
  slot
    .edit(|draft| draft.make(&unused))
    .expect("nothing to remove");
  assert_eq!(slot.forges().len(), 1);

  let everywhere = [
    Edit::Convoy(ConvoyEdit::Remove(Item::from_id(id))),
    Edit::Unit(UnitId::camp(0), UnitEdit::Take { slot: 4 }),
    unused,
  ];
  slot
    .edit(|draft| draft.make_all(&everywhere))
    .expect("remove the weapon");
  assert!(slot.forges().is_empty());
}

#[test]
fn test_forge_total_stat_bounds() {
  let mut slot = Save::from_bytes(CHAPTER0).expect("parse slot");
  assert!(
    slot
      .edit(|draft| draft.make(&forge("Valid", 5, 15, 10)))
      .is_ok()
  );
  assert!(
    slot
      .edit(|draft| draft.make(&forge("NegativeMight", -10, 0, 0)))
      .is_err()
  );
  assert!(
    slot
      .edit(|draft| draft.make(&forge("OverflowMight", 100, 0, 0)))
      .is_err()
  );
  assert!(
    slot
      .edit(|draft| draft.make(&forge("OverflowHit", 0, 60, 0)))
      .is_err()
  );
}
