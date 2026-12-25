//! Fire Emblem Fates chapter saves.
//!
//! Owns what the blocks of a Fates save mean, which edits can be made and the
//! rules they have to follow. Lower layers handle compression, the block index
//! and the steps every edit goes through; higher layers handle files and
//! display.
//!
//! A number with no known name, such as an item added by a mod, is kept and
//! shown as a number.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod campaign;
pub mod chapter;
pub mod character;
pub mod check;
pub mod class;
pub mod convoy;
pub mod draft;
pub mod edit;
pub mod error;
pub mod item;
mod named;
pub mod preview;
pub mod roster;
pub mod save;
pub mod skill;
pub mod unit;
pub mod weapon_name;

pub use chapter::Chapter;
pub use character::Character;
pub use class::Class;
pub use draft::Draft;
pub use edit::Applied;
pub use edit::Edit;
pub use edit::UnitEdit;
pub use error::Error;
pub use item::Item;
pub use save::ChapterSave;
pub use skill::Skill;
