//! Support ranks between characters and paralogue progression.

pub(crate) mod paralogue;
pub(crate) mod support;

pub use paralogue::Error as ParalogueError;
pub use paralogue::ParalogueNeed;
pub use paralogue::ParalogueState;
pub use support::Error as SupportError;
pub use support::SupportRank;
