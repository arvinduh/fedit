//! Mid-map battle deployment state and combat grid coordinates.
//!
//! Encapsulates live battle attributes including current hit points,
//! map placement grid coordinates, and pair-up partner coordinates.

/// Active battle state for deployed player, enemy, and allied combatants.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BattleState {
  /// Current hit points during battle.
  pub(crate) current_hp: u8,
  /// Permanent boots movement bonus attribute stored at offset 0x15.
  pub(crate) boots_movement: u8,
  /// Battle map grid coordinates `[x, y]`.
  pub(crate) coordinates: [u8; 2],
  /// Pair-up partner position coordinates `[x, y]`.
  pub(crate) pair_up_coordinates: [u8; 2],
}

impl BattleState {
  /// Constructs a new [`BattleState`] record with specified coordinates.
  #[must_use]
  pub(crate) const fn new(
    current_hp: u8,
    boots_movement: u8,
    coordinates: [u8; 2],
    pair_up_coordinates: [u8; 2],
  ) -> Self {
    Self {
      current_hp,
      boots_movement,
      coordinates,
      pair_up_coordinates,
    }
  }

  /// Returns the current hit points.
  #[must_use]
  pub const fn current_hp(&self) -> u8 {
    self.current_hp
  }

  /// Returns the permanent movement bonus from boots.
  #[must_use]
  pub const fn boots_movement(&self) -> u8 {
    self.boots_movement
  }

  /// Returns the battle map coordinates `[x, y]`.
  #[must_use]
  pub const fn coordinates(&self) -> [u8; 2] {
    self.coordinates
  }

  /// Returns the pair-up partner coordinates `[x, y]`.
  #[must_use]
  pub const fn pair_up_coordinates(&self) -> [u8; 2] {
    self.pair_up_coordinates
  }
}
