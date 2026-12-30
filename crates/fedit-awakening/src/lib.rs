//! Fire Emblem Awakening saves: chapter and battle saves, and `Global`.
//!
//! Owns what the blocks of an Awakening save mean, which edits can be made and
//! the rules they have to follow. Lower layers handle compression, the block
//! index and the steps every edit goes through; higher layers handle files and
//! display.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod global;
pub mod save;

pub use global::GlobalSave;
pub use save::Applied;
pub use save::AvatarCustomization;
pub use save::BattleEdit;
pub use save::ConvoyEdit;
pub use save::Draft;
pub use save::Edit;
pub use save::Error;
pub use save::ForgesEdit;
pub use save::Forging;
pub use save::PlayTime;
pub use save::Preview;
pub use save::Rejected;
pub use save::Save;
pub use save::Support;
pub use save::UnitEdit;
pub use save::avatar;
pub use save::campaign;
pub use save::campaign::Difficulty;
pub use save::campaign::Mode;
pub use save::check;
pub use save::check::Fix;
pub use save::check::Problem;
pub use save::check::Rule;
pub use save::convoy;
pub use save::convoy::HeldItem;
pub use save::convoy::Item;
pub use save::convoy::ItemKind;
pub use save::draft;
pub use save::draft::ConvoyDraft;
pub use save::draft::ForgesDraft;
pub use save::draft::UnitDraft;
pub use save::preview;
pub use save::roster;
pub use save::roster::Character;
pub use save::roster::Class;
pub use save::roster::Group;
pub use save::roster::Skill;
pub use save::roster::StatKind;
pub use save::roster::Unit;
pub use save::roster::UnitId;
pub use save::social;
pub use save::social::ParalogueNeed;
pub use save::social::ParalogueState;
pub use save::social::SupportRank;
