//! Characters.
//!
//! The names, and the order that numbers them, come from the constants of
//! exalt-rs, which is MIT licensed. Its notice is in `third-party/exalt-rs-LICENSE.md`.

use std::fmt;

use crate::named;

named::named! {
  /// The number of a character.
  CharacterId(u16);

  /// A character with a name.
  ///
  /// Bosses who can be captured and other generic units have numbers too, but
  /// aren't listed here yet.
  Character {
    CorrinMale = 1, "Corrin";
    CorrinFemale = 2, "Corrin";
    Gunter = 3, "Gunter";
    Felicia = 4, "Felicia";
    Jakob = 5, "Jakob";
    Rinkah = 6, "Rinkah";
    Kaze = 7, "Kaze";
    Sakura = 8, "Sakura";
    Azura = 9, "Azura";
    Hana = 10, "Hana";
    Subaki = 11, "Subaki";
    Silas = 12, "Silas";
    Saizo = 13, "Saizo";
    Orochi = 14, "Orochi";
    Hinoka = 15, "Hinoka";
    Azama = 16, "Azama";
    Setsuna = 17, "Setsuna";
    Hayato = 18, "Hayato";
    Oboro = 19, "Oboro";
    Hinata = 20, "Hinata";
    Takumi = 21, "Takumi";
    Kagero = 22, "Kagero";
    Reina = 23, "Reina";
    Kaden = 24, "Kaden";
    Ryoma = 25, "Ryoma";
    Scarlet = 26, "Scarlet";
    Shura = 27, "Shura";
    Elise = 28, "Elise";
    Arthur = 29, "Arthur";
    Effie = 30, "Effie";
    Odin = 31, "Odin";
    Niles = 32, "Niles";
    Nyx = 33, "Nyx";
    Camilla = 34, "Camilla";
    Selena = 35, "Selena";
    Beruka = 36, "Beruka";
    Laslow = 37, "Laslow";
    Peri = 38, "Peri";
    Benny = 39, "Benny";
    Charlotte = 40, "Charlotte";
    Leo = 41, "Leo";
    Keaton = 42, "Keaton";
    Xander = 43, "Xander";
    Izana = 44, "Izana";
    Fuga = 45, "Fuga";
    Yukimura = 46, "Yukimura";
    Flora = 47, "Flora";
    Mozu = 48, "Mozu";
    KanaMale = 49, "Kana";
    KanaFemale = 50, "Kana";
    Shigure = 51, "Shigure";
    Dwyer = 52, "Dwyer";
    Sophie = 53, "Sophie";
    Midori = 54, "Midori";
    Shiro = 55, "Shiro";
    Kiragi = 56, "Kiragi";
    Asugi = 57, "Asugi";
    Selkie = 58, "Selkie";
    Hisame = 59, "Hisame";
    Mitama = 60, "Mitama";
    Caeldori = 61, "Caeldori";
    Rhajat = 62, "Rhajat";
    Siegbert = 63, "Siegbert";
    Forrest = 64, "Forrest";
    Ignatius = 65, "Ignatius";
    Velouria = 66, "Velouria";
    Percy = 67, "Percy";
    Ophelia = 68, "Ophelia";
    Soleil = 69, "Soleil";
    Nina = 70, "Nina";
    Anna = 71, "Anna";
    CastleLilith = 245, "Lilith";
    Marth = 250, "Marth";
    Ike = 251, "Ike";
    Lucina = 252, "Lucina";
    Robin = 253, "Robin";
  }
}

/// A gender, as far as classes depend on it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gender {
  /// Male.
  Male,
  /// Female.
  Female,
}

impl fmt::Display for Gender {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Male => "male",
      Self::Female => "female",
    })
  }
}

impl Character {
  /// Returns the character's gender.
  #[must_use]
  pub const fn gender(self) -> Gender {
    match self {
      Self::CorrinMale
      | Self::Gunter
      | Self::Jakob
      | Self::Kaze
      | Self::Subaki
      | Self::Silas
      | Self::Saizo
      | Self::Azama
      | Self::Hayato
      | Self::Hinata
      | Self::Takumi
      | Self::Kaden
      | Self::Ryoma
      | Self::Shura
      | Self::Arthur
      | Self::Odin
      | Self::Niles
      | Self::Laslow
      | Self::Benny
      | Self::Leo
      | Self::Keaton
      | Self::Xander
      | Self::Izana
      | Self::Fuga
      | Self::Yukimura
      | Self::KanaMale
      | Self::Shigure
      | Self::Dwyer
      | Self::Shiro
      | Self::Kiragi
      | Self::Asugi
      | Self::Hisame
      | Self::Siegbert
      | Self::Forrest
      | Self::Ignatius
      | Self::Percy
      | Self::Marth
      | Self::Ike
      | Self::Robin => Gender::Male,
      _ => Gender::Female,
    }
  }
}
