//! Printing Fates and Echoes saves.
//!
//! Owns the layout of lists and tables. Each game's module picks what goes in
//! them.

pub mod echoes;
pub mod fates;

use std::fmt;

use serde_json;

use crate::cli::error;

/// Printed under a roster whose stats are only the points gained.
const GAINED_NOTE: &str = "\nStats are the points each unit gained. The game \
  adds base stats to them, which aren't in the save.";

/// A name and what to print after it.
pub type Field = (&'static str, String);

/// Prints one field on each line.
pub fn print_fields(fields: &[Field]) {
  for (name, value) in fields {
    println!("{:18} {value}", format!("{name}:"));
  }
}

/// Prints JSON over several lines.
pub fn print_json(rows: &[serde_json::Value]) -> Result<(), error::Error> {
  println!("{}", serde_json::to_string_pretty(rows)?);
  Ok(())
}

/// Prints rows under their column names.
///
/// A column is as wide as its longest cell. Numbers line up on the right.
fn print_table<const N: usize>(names: [&str; N], rows: &[[String; N]]) {
  let widths: [usize; N] = std::array::from_fn(|column| {
    let cells = rows.iter().map(|row| row[column].chars().count());
    cells
      .chain([names[column].chars().count()])
      .max()
      .unwrap_or(0)
  });
  let is_number: [bool; N] = std::array::from_fn(|column| {
    rows.iter().all(|row| row[column].parse::<i64>().is_ok())
  });
  let print_row = |cells: [&str; N]| {
    let line = (0..N).fold(String::new(), |mut line, column| {
      let (cell, width) = (cells[column], widths[column]);
      let padded = if is_number[column] {
        format!("{cell:>width$}  ")
      } else {
        format!("{cell:<width$}  ")
      };
      line.push_str(&padded);
      line
    });
    println!("{}", line.trim_end());
  };
  print_row(names);
  println!("{}", "-".repeat(widths.iter().sum::<usize>() + 2 * (N - 1)));
  for row in rows {
    print_row(std::array::from_fn(|column| row[column].as_str()));
  }
}

/// Lists the paralogues that are completed or unlocked, by their numbers.
pub fn paralogues(completed: &[u8], unlocked: &[u8]) -> String {
  let groups = [(completed, "completed"), (unlocked, "unlocked")];
  let groups = groups.iter().filter(|(numbers, _)| !numbers.is_empty());
  let groups: Vec<String> = groups
    .map(|(numbers, state)| format!("{} {state}", list(*numbers)))
    .collect();
  if groups.is_empty() {
    "None".to_string()
  } else {
    groups.join("; ")
  }
}

/// Joins values with commas, or says that there are none.
fn list<T: fmt::Display>(values: impl IntoIterator<Item = T>) -> String {
  let texts: Vec<String> =
    values.into_iter().map(|value| value.to_string()).collect();
  if texts.is_empty() {
    "None".to_string()
  } else {
    texts.join(", ")
  }
}
