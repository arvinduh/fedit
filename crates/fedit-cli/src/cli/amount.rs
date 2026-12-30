//! Named amounts as they are typed on the command line.

use std::fmt;
use std::str;

use crate::cli::error;

/// A name with a number, such as `speed=12`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Amount {
  /// What the number is for.
  name: String,
  /// The number.
  pub number: u8,
}

impl str::FromStr for Amount {
  type Err = String;

  fn from_str(typed: &str) -> Result<Self, Self::Err> {
    let parts = typed.split_once('=');
    let (name, number) = parts.ok_or("use NAME=NUMBER, such as speed=12")?;
    let number = number.trim().parse();
    Ok(Self {
      name: name.trim().to_string(),
      number: number.map_err(|_| "the number has to be from 0 to 255")?,
    })
  }
}

impl Amount {
  /// Finds what the number is for among everything that a game has.
  ///
  /// # Errors
  ///
  /// Fails if nothing there has this name. The error lists the names.
  pub fn find<T: Copy>(
    &self,
    all: &[T],
    name: impl Fn(T) -> String,
  ) -> Result<T, error::Error> {
    let mut found = all.iter().copied();
    let is_named = |one: &T| name(*one).eq_ignore_ascii_case(&self.name);
    found.find(is_named).ok_or_else(|| {
      let names: Vec<String> = all.iter().copied().map(name).collect();
      error::Error::NoSuchName {
        name: self.name.clone(),
        names: names.join(", "),
      }
    })
  }
}

impl fmt::Display for Amount {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}={}", self.name, self.number)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_name_comes_before_its_number() {
    let amount: Amount = "Speed = 12".parse().expect("both are there");
    assert_eq!(amount.to_string(), "Speed=12", "without the spaces");
    let found = amount.find(&["luck", "speed"], str::to_string);
    assert_eq!(found.expect("one is named so"), "speed", "in any case");
    let other = amount.find(&["luck", "skill"], str::to_string);
    let other = other.expect_err("none is named so").to_string();
    assert!(other.contains("luck, skill"), "what there is: {other}");
    for bad in ["speed", "speed=", "speed=x", "speed=-1", "speed=256"] {
      assert!(bad.parse::<Amount>().is_err(), "{bad} is refused");
    }
  }
}
