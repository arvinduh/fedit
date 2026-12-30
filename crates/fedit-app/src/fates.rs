//! Fates saves.
//!
//! They hold the points a unit gained instead of its stats, so that is what a
//! screen shows. Only the HP is a total.

pub(crate) mod catalog;
mod change;
mod convoy;
mod view;

pub(crate) use change::State;
