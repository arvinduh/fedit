//! Command-line interface definitions and routing for `fedit`.
//!
//! Subcommands and arguments for viewing and editing Nintendo 3DS Fire Emblem
//! save files, and for unpacking and repacking them.

mod amount;
pub mod backup;
pub mod convoy;
pub mod edit;
pub mod inspect;
mod item_name;
mod open;
mod options;
pub mod repack;
pub mod restore;
pub mod roster;
pub mod supports;
pub mod unit;
pub mod unpack;
mod view;
mod write;

pub use crate::error;

use clap;
use clap::builder::styling;

/// Cargo-style terminal help styling.
pub const STYLES: styling::Styles = styling::Styles::styled()
  .header(styling::AnsiColor::Green.on_default().bold())
  .usage(styling::AnsiColor::Green.on_default().bold())
  .literal(styling::AnsiColor::Cyan.on_default().bold())
  .placeholder(styling::AnsiColor::Cyan.on_default());

/// Top-level command-line argument router for `fedit`.
#[derive(Debug, clap::Parser)]
#[command(
  name = "fedit",
  version,
  about = "Modular Nintendo 3DS Fire Emblem save toolchain",
  styles = STYLES
)]
pub struct Cli {
  /// Subcommand to execute.
  #[command(subcommand)]
  pub command: Command,
  /// Increase logging verbosity (-v = info, -vv = debug, -vvv = trace).
  #[arg(short = 'v', long = "verbose", action = clap::ArgAction::Count, global = true)]
  pub verbose: u8,
  /// Silence non-error output.
  #[arg(short = 'q', long = "quiet", global = true)]
  pub quiet: bool,
}

/// Available subcommands for `fedit`.
#[derive(Debug, clap::Subcommand)]
pub enum Command {
  /// Inspect save container headers, statistics, and checksums.
  Inspect(inspect::InspectArgs),
  /// Decompress save containers to disk.
  Unpack(unpack::UnpackArgs),
  /// Repack uncompressed save payloads into compressed containers.
  Repack(repack::RepackArgs),
  /// Mutate save slot parameters in-place.
  Edit(edit::EditArgs),
  /// Inspect character unit roster stats and attributes.
  Roster(roster::RosterArgs),
  /// Inspect and modify convoy inventory storage.
  Convoy(convoy::ConvoyArgs),
  /// Inspect and modify character unit attributes and statistics.
  Unit(Box<unit::UnitArgs>),
  /// List and change support ranks and marriages.
  Supports(supports::SupportsArgs),
  /// Create a snapshot backup of a save file in `AppData` storage.
  Backup(backup::BackupArgs),
  /// Restore a save file from `AppData` snapshot storage.
  Restore(restore::RestoreArgs),
}

impl Command {
  /// Dispatches the chosen subcommand.
  ///
  /// # Errors
  ///
  /// Returns an error if subcommand execution fails.
  pub fn run(self) -> Result<(), error::Error> {
    match self {
      Self::Inspect(args) => args.run(),
      Self::Unpack(args) => args.run(),
      Self::Repack(args) => args.run(),
      Self::Edit(args) => args.run(),
      Self::Roster(args) => args.run(),
      Self::Convoy(args) => args.run(),
      Self::Unit(args) => args.run(),
      Self::Supports(args) => args.run(),
      Self::Backup(args) => args.run(),
      Self::Restore(args) => args.run(),
    }
  }
}
