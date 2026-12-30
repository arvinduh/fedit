//! The rules about what players can choose for their avatar.
//!
//! The numbers of choices are from
//! <https://fireemblemwiki.org/wiki/Avatar_(Fates)>.

use crate::avatar::AvatarCustomization;
use crate::character::Gender;
use crate::check::Problem;
use crate::check::Rule;
use crate::edit::Edit;
use crate::save::Save;
use crate::stat::StatKind;
use crate::unit::Unit;

/// Finds everything wrong with the player's own avatar.
pub(super) fn find(save: &Save) -> Vec<Problem> {
  let Ok(choices) = save.avatar() else {
    return Vec::new();
  };
  let nearest = nearest(save, &choices);
  let wrong = wrong_choices(&choices, &nearest);
  let mut problems = Vec::new();
  if save.preview().avatar_name() != choices.name {
    let detail = "the name differs from the avatar's";
    let problem = Problem::block(Rule::HeaderMatches, "header", detail);
    let edit = Edit::Avatar(choices.clone());
    problems.push(problem.with_fix("use the avatar's", edit));
  }
  if !wrong.is_empty() {
    let detail = format!("the game doesn't offer {}", wrong.join(", "));
    let problem = Problem::block(Rule::AvatarChoice, "avatar", detail);
    let edit = Edit::Avatar(nearest.clone());
    problems.push(problem.with_fix("use the last one there is", edit));
  }
  let (month, day) = (choices.birthday_month, choices.birthday_day);
  if (month, day) != (nearest.birthday_month, nearest.birthday_day) {
    let detail = format!("there is no day {day} in month {month}");
    let fix = format!(
      "set day {} in month {}",
      nearest.birthday_day, nearest.birthday_month
    );
    let problem = Problem::block(Rule::Birthday, "avatar", detail);
    problems.push(problem.with_fix(fix, Edit::Avatar(nearest)));
  }
  // There is no fix, because nothing tells which stats are meant instead.
  let boon_and_bane =
    |detail| Some(Problem::block(Rule::BoonAndBane, "avatar", detail));
  problems.extend(match (choices.boon, choices.bane) {
    (Some(boon), Some(bane)) if boon == bane => {
      boon_and_bane(format!("{boon} can't be both the boon and the bane"))
    }
    (Some(_), Some(_)) => None,
    _ => boon_and_bane("needs a boon and a bane".to_string()),
  });
  problems.extend(caps(save, &choices));
  problems
}

/// Returns the choices that the game has, and that are closest to these.
fn nearest(save: &Save, choices: &AvatarCustomization) -> AvatarCustomization {
  let unit = save.avatar_id().and_then(|id| save.unit(id));
  let is_man = unit.and_then(Unit::gender) == Some(Gender::Male);
  let month = choices.birthday_month.clamp(1, 12);
  AvatarCustomization {
    build: choices.build.min(1),
    face: choices.face.min(6),
    hair: choices.hair.min(11),
    decoration: choices.decoration.min(if is_man { 0 } else { 5 }),
    voice: choices.voice.min(2),
    birthday_month: month,
    birthday_day: choices.birthday_day.clamp(1, days_in(month)),
    ..choices.clone()
  }
}

/// Returns the number of days in a month of a leap year.
const fn days_in(month: u8) -> u8 {
  match month {
    2 => 29,
    4 | 6 | 9 | 11 => 30,
    _ => 31,
  }
}

/// Names the looks that the game doesn't have.
fn wrong_choices(
  choices: &AvatarCustomization,
  nearest: &AvatarCustomization,
) -> Vec<String> {
  let looks = [
    ("build", choices.build, nearest.build),
    ("face", choices.face, nearest.face),
    ("hair style", choices.hair, nearest.hair),
    ("hair decoration", choices.decoration, nearest.decoration),
    ("voice", choices.voice, nearest.voice),
  ];
  let wrong = looks.into_iter().filter(|(_, own, nearest)| own != nearest);
  wrong
    .map(|(name, own, _)| format!("{name} {own}"))
    .collect()
}

/// Warns that another boon or bane changes how high stats can go.
fn caps(save: &Save, now: &AvatarCustomization) -> Option<Problem> {
  let before = save.opened().avatar().ok()?;
  let traits =
    |of: &AvatarCustomization| -> [Option<StatKind>; 2] { [of.boon, of.bane] };
  (traits(&before) != traits(now)).then(|| {
    let detail = "a boon and a bane change the stat caps of the avatar and \
                  their children, which fedit can't check";
    Problem::warn(Rule::StatCap, "avatar", detail)
  })
}
