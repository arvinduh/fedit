//! Helpers shared by the command-line tests.

use std::path;
use std::process;

/// Builds a `fedit` command that keeps its backups in `data`, away from those
/// of the person running the tests.
pub fn fedit(data: &path::Path) -> process::Command {
  let mut command = process::Command::new(env!("CARGO_BIN_EXE_fedit"));
  command.env("XDG_DATA_HOME", data).env("LOCALAPPDATA", data);
  command
}
