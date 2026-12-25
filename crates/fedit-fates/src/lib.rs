//! Read-only view of Fire Emblem Fates chapter saves.
//!
//! Owns what the blocks of a Fates save mean. Lower layers handle compression
//! and the block index; higher layers handle files and display.
//!
//! Nothing here can change a save. Characters, classes, items and skills are
//! plain numbers, because their names and limits live in the game's own data
//! rather than in the save.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod campaign;
pub mod convoy;
pub mod error;
pub mod id;
pub mod preview;
pub mod roster;
pub mod save;
pub mod unit;
pub mod weapon_name;

pub use error::Error;
pub use save::ChapterSave;
