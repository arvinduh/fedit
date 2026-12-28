//! What the desktop app does, without its window.
//!
//! A [`Session`] holds an open save folder. It describes the save as plain data
//! that a screen can show ([`view`]), and makes the changes a screen can ask for
//! ([`Change`]). The game's rules stay in the game's crate. This one only does
//! the follow-ups that a person would expect, such as equipping another weapon
//! when a new class can't use the old one.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod art;
pub mod catalog;
pub mod change;
pub mod error;
pub mod session;
pub mod view;

pub use catalog::Catalog;
pub use change::Change;
pub use error::Error;
pub use session::Session;
