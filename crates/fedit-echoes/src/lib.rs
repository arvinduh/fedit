//! Read-only view of Fire Emblem Echoes: Shadows of Valentia chapter saves.
//!
//! Owns what the blocks of an Echoes save mean. Lower layers handle compression
//! and the block index; higher layers handle files and display.
//!
//! Nothing here can change a save. An ID with no known name, such as an item
//! added by a mod, is kept and shown as its digits.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod army;
pub mod art;
pub mod campaign;
pub mod character;
pub mod class;
pub mod convoy;
pub mod error;
pub mod held;
pub mod item;
mod named;
pub mod roster;
pub mod save;
pub mod unit;

pub use army::Army;
pub use art::Art;
pub use character::Character;
pub use class::Class;
pub use error::Error;
pub use item::Item;
pub use save::ChapterSave;
