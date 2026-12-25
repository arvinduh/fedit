//! Save layout shared by the 3DS Fire Emblem games.
//!
//! Owns the block index every decompressed save starts with, telling the games
//! apart, and bounds-checked byte reading. Lower layers handle compression and
//! checksums; each game's crate owns what its blocks mean.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod blocks;
pub mod cursor;
pub mod error;
pub mod game;
pub mod text;

pub use blocks::Block;
pub use blocks::BlockIndex;
pub use blocks::Tag;
pub use cursor::Cursor;
pub use error::Error;
pub use game::Game;
