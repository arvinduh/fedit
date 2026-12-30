//! Save layout shared by the 3DS Fire Emblem games.
//!
//! Owns the block index every decompressed save starts with, rebuilding a save
//! from its blocks, telling the games apart, bounds-checked byte reading, play
//! time, support ranks, hair colors, and the steps that every edit goes through.
//! Lower layers handle compression and checksums; each game's crate owns what its
//! blocks mean and which edits are safe.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod blocks;
pub mod cursor;
pub mod edit;
pub mod error;
pub mod frame;
pub mod game;
pub mod play_time;
pub mod problem;
pub mod rgb;
pub mod support_rank;
pub mod text;

pub use blocks::Block;
pub use blocks::BlockIndex;
pub use blocks::Tag;
pub use cursor::Cursor;
pub use edit::Editable;
pub use error::Error;
pub use frame::Frame;
pub use game::Game;
pub use play_time::PlayTime;
pub use rgb::Rgb;
pub use support_rank::SupportRank;
