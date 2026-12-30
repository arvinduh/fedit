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

pub mod avatar;
pub mod campaign;
mod castle;
pub mod chapter;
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
pub mod paralogue;
pub mod preview;
pub mod roster;
pub mod save;
pub mod skill;
pub mod stat;
pub mod support;
pub mod unit;
pub mod weapon_name;
mod world_map;

pub use avatar::AvatarCustomization;
pub use campaign::Difficulty;
pub use campaign::Mode;
pub use campaign::Route;
pub use chapter::Chapter;
pub use character::Character;
pub use character::Gender;
pub use check::Fix;
pub use check::Problem;
pub use check::Rejected;
pub use check::Rule;
pub use class::Class;
pub use convoy::ConvoyItem;
pub use draft::ConvoyDraft;
pub use draft::Draft;
pub use draft::UnitDraft;
pub use edit::Applied;
pub use edit::ConvoyEdit;
pub use edit::Edit;
pub use edit::UnitEdit;
pub use error::Error;
pub use fedit_save::PlayTime;
pub use fedit_save::Rgb;
pub use fedit_save::SupportRank;
pub use held::HeldItem;
pub use item::Item;
pub use item::WeaponKind;
pub use paralogue::ParalogueNeed;
pub use paralogue::ParalogueState;
pub use roster::Group;
pub use roster::UnitId;
pub use save::Save;
pub use skill::Skill;
pub use stat::StatKind;
pub use support::Support;
pub use unit::Unit;
