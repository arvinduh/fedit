//! Read-only view of Fire Emblem Fates chapter saves.
//!
//! Owns what the blocks of a Fates save mean. Lower layers handle compression
//! and the block index; higher layers handle files and display.
//!
//! Nothing here can change a save. A number with no known name, such as an item
//! added by a mod, is kept and shown as a number.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod campaign;
pub mod chapter;
pub mod character;
pub mod class;
pub mod convoy;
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
pub use error::Error;
pub use item::Item;
pub use save::ChapterSave;
pub use skill::Skill;
