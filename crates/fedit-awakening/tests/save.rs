//! Integration tests for save parsing, mutation, and roundtrips.

use fedit_awakening as awakening;

use awakening::Edit;
use awakening::ForgeEdit;
use awakening::Forging;
use awakening::UnitEdit;
use awakening::check::UnitId;
use awakening::convoy::Item;
use awakening::convoy::ItemKind;
use awakening::convoy::ItemType;
use awakening::roster::StatKind;

const CHAPTER0: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter0");
const MAP0: &[u8] = include_bytes!("fixtures/20200831-225628/Map0");

/// Returns a save's file contents.
fn write(save: &awakening::Save) -> Vec<u8> {
  save.to_bytes().expect("pack save")
}

/// Edits every kind of `values` of the camp unit at `index`.
fn set_all<T: Copy>(
  save: &mut awakening::Save,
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
  let mut slot = awakening::Save::from_bytes(CHAPTER0).expect("parse slot");
  assert_eq!(slot.preview().avatar_name(), "Robin");
  assert_eq!(slot.preview().chapter_title(), "Chapter 19: The Conqueror");
  assert_eq!(
    slot.preview().difficulty(),
    Some(awakening::Difficulty::Lunatic)
  );
  assert_eq!(slot.roster().len(), 25);
  let sayri = slot.find_unit_by_name("say'ri").expect("say'ri exists");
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
    .edit(|draft| draft.set_gold(999_999))
    .expect("set gold");
  assert!(slot.edit(|draft| draft.set_gold(1_000_000)).is_err());
  let frederick = slot
    .find_unit_by_name("frederick")
    .expect("frederick exists");

  assert_eq!(
    frederick.character(),
    awakening::roster::Character::Frederick
  );
  assert_eq!(frederick.class(), awakening::roster::Class::GreatKnight);
  assert!(frederick.level() >= 1);
  assert_eq!(frederick.status(), awakening::roster::UnitStatus::Active);

  let chrom = slot.find_unit_by_name("chrom").expect("chrom exists");
  assert_eq!(chrom.character(), awakening::roster::Character::Chrom);
  assert_eq!(chrom.class(), awakening::roster::Class::GreatLord);
  assert_eq!(chrom.status(), awakening::roster::UnitStatus::Active);

  let cordelia = slot.find_unit_by_name("cordelia").expect("cordelia exists");
  assert_eq!(cordelia.character(), awakening::roster::Character::Cordelia);
  assert_eq!(cordelia.class(), awakening::roster::Class::PegasusKnight);
  assert_eq!(cordelia.status(), awakening::roster::UnitStatus::Active);

  let olivia = slot.find_unit_by_name("olivia").expect("olivia exists");
  assert_eq!(olivia.character(), awakening::roster::Character::Olivia);
  assert_eq!(olivia.class(), awakening::roster::Class::Dancer);
  assert_eq!(olivia.status(), awakening::roster::UnitStatus::Active);

  for edit in [
    Edit::Unit(UnitId::camp(0), UnitEdit::Stat(StatKind::Hp, 99)),
    Edit::Unit(UnitId::camp(0), UnitEdit::Stat(StatKind::Strength, 44)),
    Edit::Convoy {
      item: slot.convoy()[0].item_type(),
      uses: 42,
    },
  ] {
    slot.edit(|draft| draft.make(&edit)).expect("make edit");
  }
  assert_eq!(slot.gold(), 999_999);
  assert_eq!(slot.user().gold(), 999_999);

  let repacked = write(&slot);
  let reloaded = awakening::Save::from_bytes(&repacked).expect("reload slot");
  assert_eq!(reloaded.preview().avatar_name(), "Robin");
  assert_eq!(
    reloaded.preview().chapter_title(),
    "Chapter 19: The Conqueror"
  );
  assert_eq!(
    reloaded.preview().difficulty(),
    Some(awakening::Difficulty::Lunatic)
  );
  assert_eq!(reloaded.gold(), 999_999);
  assert_eq!(reloaded.user().gold(), 999_999);
  assert_eq!(reloaded.roster().len(), 25);
  assert_eq!(reloaded.roster()[0].hp.total(), 99);
  assert_eq!(reloaded.roster()[0].strength.total(), 44);
  assert_eq!(reloaded.convoy().len(), 55);
  assert_eq!(reloaded.convoy()[0].durability(), 42);
}

#[test]
fn test_map0_save_roundtrip() {
  let slot = awakening::Save::from_bytes(MAP0).expect("parse map0 slot");
  assert_eq!(slot.roster().len(), 9);
  assert_eq!(slot.deployed_units().len(), 2);
  assert_eq!(slot.enemy_units().len(), 4);
  assert_eq!(slot.convoy().len(), 5);
  let repacked = write(&slot);
  let reloaded = awakening::Save::from_bytes(&repacked).expect("reload map0");
  assert_eq!(reloaded.roster().len(), 9);
  assert_eq!(reloaded.deployed_units().len(), 2);
  assert_eq!(reloaded.enemy_units().len(), 4);
  assert_eq!(reloaded.convoy().len(), 5);
}

#[test]
fn test_avatar_customization_can_be_neutral() {
  let mut slot = awakening::Save::from_bytes(CHAPTER0).expect("parse slot");
  let mut custom = slot
    .avatar_customization()
    .expect("read avatar customization");
  assert_eq!(custom.name, "Robin");
  assert_eq!(custom.gender, awakening::roster::Gender::Female);
  custom.flaw = custom.asset;
  assert!(slot.edit(|draft| draft.set_avatar(&custom)).is_ok());
}

#[test]
fn test_growths_and_weapon_ranks() {
  let mut slot = awakening::Save::from_bytes(CHAPTER0).expect("parse slot");
  let chrom_idx = slot
    .roster()
    .iter()
    .position(|u| u.character() == awakening::roster::Character::Chrom)
    .expect("chrom index");

  for edit in [
    UnitEdit::Growth(StatKind::Hp, 42),
    UnitEdit::WeaponExp(ItemKind::Sword, 75),
  ] {
    set_all(&mut slot, chrom_idx, &[edit], |edit| edit);
  }
  assert_eq!(slot.roster()[chrom_idx].growths()[0], 42);
  assert_eq!(slot.roster()[chrom_idx].weapon_ranks()[0], 75);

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
  for stat in slot.roster()[chrom_idx].stats() {
    assert_eq!(stat.total(), 99);
  }
  assert_eq!(*slot.roster()[chrom_idx].weapon_ranks(), [90; 6]);

  let repacked = write(&slot);
  let reloaded = awakening::Save::from_bytes(&repacked).expect("reload slot");
  let reloaded_chrom = reloaded
    .find_unit_by_name("chrom")
    .expect("find reloaded chrom");
  for stat in reloaded_chrom.stats() {
    assert_eq!(stat.total(), 99);
  }
  assert_eq!(*reloaded_chrom.weapon_ranks(), [90; 6]);
}

fn forge(name: &str, might: i8, hit: i8, crit: i8) -> Edit {
  Edit::Forge(ForgeEdit::New {
    base: ItemType::IronSword,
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
  let mut slot = awakening::Save::from_bytes(CHAPTER0).expect("parse slot");
  slot
    .edit(|draft| draft.make(&forge("SuperBlade", 5, 10, 5)))
    .expect("forge weapon");
  assert_eq!(slot.forges().len(), 1);
  assert_eq!(slot.forges()[0].name(), "SuperBlade");
  let position = slot.forges()[0].position();
  assert!(slot.is_forge_in_use(position));

  let give = Edit::Forge(ForgeEdit::Give {
    unit: UnitId::camp(0),
    slot: 4,
    position,
    uses: Some(40),
  });
  slot.edit(|draft| draft.make(&give)).expect("give to unit");
  let id = slot.convoy().forged_item_id(position).expect("item id");
  let carried = slot.roster()[0].item(4).map(Item::id);
  assert_eq!(carried, Some(id));

  let change = Edit::Forge(ForgeEdit::Change {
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

  let remove = Edit::Forge(ForgeEdit::Remove { position });
  let unused = Edit::Forge(ForgeEdit::RemoveUnused);
  assert!(matches!(
    slot.edit(|draft| draft.make(&remove)),
    Err(awakening::save::Error::ForgeInUse { .. })
  ));
  slot
    .edit(|draft| draft.make(&unused))
    .expect("nothing to remove");
  assert_eq!(slot.forges().len(), 1);

  let everywhere = [
    Edit::Convoy {
      item: ItemType::from_id(id),
      uses: 0,
    },
    Edit::Unit(
      UnitId::camp(0),
      UnitEdit::Item {
        slot: 4,
        item: None,
      },
    ),
    unused,
  ];
  slot
    .edit(|draft| draft.make_all(&everywhere))
    .expect("remove the weapon");
  assert!(slot.forges().is_empty());
}

#[test]
fn test_forge_total_stat_bounds() {
  let mut slot = awakening::Save::from_bytes(CHAPTER0).expect("parse slot");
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
