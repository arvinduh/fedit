//! Fire Emblem Echoes: Shadows of Valentia chapter saves.
//!
//! Owns what the blocks of an Echoes save mean, which edits can be made and the
//! rules they have to follow. Lower layers handle compression, the block index
//! and the steps every edit goes through; higher layers handle files and
//! display.
//!
//! An ID with no known name, such as an item added by a mod, is kept and shown
//! as its digits.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod army;
pub mod art;
pub mod campaign;
pub mod character;
pub mod check;
pub mod class;
pub mod convoy;
pub mod draft;
pub mod edit;
pub mod error;
pub mod held;
pub mod item;
mod named;
pub mod preview;
pub mod roster;
pub mod save;
pub mod stat;
pub mod support;
pub mod unit;

pub use army::Army;
pub use art::Art;
pub use campaign::Difficulty;
pub use campaign::Marks;
pub use campaign::Mode;
pub use character::Character;
pub use check::Fix;
pub use check::Problem;
pub use check::Rejected;
pub use check::Rule;
pub use class::Class;
pub use draft::ConvoyDraft;
pub use draft::Draft;
pub use draft::UnitDraft;
pub use edit::Applied;
pub use edit::ConvoyEdit;
pub use edit::Edit;
pub use edit::UnitEdit;
pub use error::Error;
pub use fedit_save::PlayTime;
pub use fedit_save::SupportRank;
pub use held::HeldItem;
pub use item::Item;
pub use item::WeaponKind;
pub use roster::Group;
pub use roster::UnitId;
pub use save::Save;
pub use stat::StatKind;
pub use support::Support;
pub use unit::Unit;
