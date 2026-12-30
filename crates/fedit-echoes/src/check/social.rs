//! The rules about supports.

use fedit_save::SupportRank;

use crate::character::Character;
use crate::check::Problem;
use crate::check::Rule;
use crate::edit::Edit;
use crate::save::Save;
use crate::support::Status;

/// Finds everything wrong with the supports.
pub(super) fn find(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  for status in save.supports() {
    problems.extend(points(&status));
    problems.extend(reached(save, &status));
    problems.extend(joined(save, &status));
  }
  problems
}

/// Names a pair of characters.
fn pair(status: &Status) -> String {
  let [a, b] = status.characters;
  format!("{a} and {b}")
}

/// Checks that the points go with the rank.
fn points(status: &Status) -> Option<Problem> {
  let &Status { rank, points, .. } = status;
  let [a, b] = status.characters;
  (!status.fits).then(|| {
    let detail = format!("{points} support points don't go with rank {rank}");
    let edit = Edit::Support { a, b, rank };
    Problem::block(Rule::SupportPoints, pair(status), detail)
      .with_fix(format!("set the points that rank {rank} starts at"), edit)
  })
}

/// Checks that the story has reached the act that a rank needs.
fn reached(save: &Save, status: &Status) -> Option<Problem> {
  let &Status { rank, act, .. } = status;
  let now = save.act();
  (act > now).then(|| {
    let detail =
      format!("rank {rank} needs act {act}, but the story is in act {now}");
    Problem::block(Rule::SupportReached, pair(status), detail)
  })
}

/// Checks that both characters have joined if they got a higher rank.
///
/// A character who fell keeps the ranks from before. Fernand never joins, and
/// is only there in downloadable maps.
fn joined(save: &Save, status: &Status) -> Option<Problem> {
  let [a, b] = status.characters;
  let before = save.opened().support(a, b).unwrap_or(SupportRank::None);
  if status.rank <= before {
    return None;
  }
  let is_away = |character: &Character| {
    *character != Character::Fernand
      && !save
        .units()
        .any(|(_, unit)| unit.character() == character.id())
  };
  let away = status.characters.into_iter().find(is_away)?;
  let detail = format!("can't get closer, because {away} isn't in the save");
  Some(Problem::block(Rule::SupportJoined, pair(status), detail))
}
