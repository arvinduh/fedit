//! Chapters.
//!
//! Each route's chapters follow the last route's, then come the paralogues and
//! the invasions.

use crate::named;

named::named! {
  /// The number of a chapter.
  ChapterId(u8);

  /// A chapter of the story, a paralogue or an invasion.
  ///
  /// Hero battles and online battles have numbers too, but aren't listed here
  /// yet.
  Chapter {
    Prologue = 2, "Prologue";
    Chapter1 = 3, "Chapter 1";
    Chapter2 = 4, "Chapter 2";
    Chapter3 = 5, "Chapter 3";
    Chapter4 = 6, "Chapter 4";
    Chapter5 = 7, "Chapter 5";
    Birthright6 = 8, "Birthright Chapter 6";
    Birthright7 = 9, "Birthright Chapter 7";
    Birthright8 = 10, "Birthright Chapter 8";
    Birthright9 = 11, "Birthright Chapter 9";
    Birthright10 = 12, "Birthright Chapter 10";
    Birthright11 = 13, "Birthright Chapter 11";
    Birthright12 = 14, "Birthright Chapter 12";
    Birthright13 = 15, "Birthright Chapter 13";
    Birthright14 = 16, "Birthright Chapter 14";
    Birthright15 = 17, "Birthright Chapter 15";
    Birthright16 = 18, "Birthright Chapter 16";
    Birthright17 = 19, "Birthright Chapter 17";
    Birthright18 = 20, "Birthright Chapter 18";
    Birthright19 = 21, "Birthright Chapter 19";
    Birthright20 = 22, "Birthright Chapter 20";
    Birthright21 = 23, "Birthright Chapter 21";
    Birthright22 = 24, "Birthright Chapter 22";
    Birthright23 = 25, "Birthright Chapter 23";
    Birthright24 = 26, "Birthright Chapter 24";
    Birthright25 = 27, "Birthright Chapter 25";
    Birthright26 = 28, "Birthright Chapter 26";
    Birthright27 = 29, "Birthright Chapter 27";
    BirthrightEndgame = 30, "Birthright Endgame";
    Conquest6 = 31, "Conquest Chapter 6";
    Conquest7 = 32, "Conquest Chapter 7";
    Conquest8 = 33, "Conquest Chapter 8";
    Conquest9 = 34, "Conquest Chapter 9";
    Conquest10 = 35, "Conquest Chapter 10";
    Conquest11 = 36, "Conquest Chapter 11";
    Conquest12 = 37, "Conquest Chapter 12";
    Conquest13 = 38, "Conquest Chapter 13";
    Conquest14 = 39, "Conquest Chapter 14";
    Conquest15 = 40, "Conquest Chapter 15";
    Conquest16 = 41, "Conquest Chapter 16";
    Conquest17 = 42, "Conquest Chapter 17";
    Conquest18 = 43, "Conquest Chapter 18";
    Conquest19 = 44, "Conquest Chapter 19";
    Conquest20 = 45, "Conquest Chapter 20";
    Conquest21 = 46, "Conquest Chapter 21";
    Conquest22 = 47, "Conquest Chapter 22";
    Conquest23 = 48, "Conquest Chapter 23";
    Conquest24 = 49, "Conquest Chapter 24";
    Conquest25 = 50, "Conquest Chapter 25";
    Conquest26 = 51, "Conquest Chapter 26";
    Conquest27 = 52, "Conquest Chapter 27";
    ConquestEndgame = 53, "Conquest Endgame";
    Revelation6 = 54, "Revelation Chapter 6";
    Revelation7 = 55, "Revelation Chapter 7";
    Revelation8 = 56, "Revelation Chapter 8";
    Revelation9 = 57, "Revelation Chapter 9";
    Revelation10 = 58, "Revelation Chapter 10";
    Revelation11 = 59, "Revelation Chapter 11";
    Revelation12 = 60, "Revelation Chapter 12";
    Revelation13 = 61, "Revelation Chapter 13";
    Revelation14 = 62, "Revelation Chapter 14";
    Revelation15 = 63, "Revelation Chapter 15";
    Revelation16 = 64, "Revelation Chapter 16";
    Revelation17 = 65, "Revelation Chapter 17";
    Revelation18 = 66, "Revelation Chapter 18";
    Revelation19 = 67, "Revelation Chapter 19";
    Revelation20 = 68, "Revelation Chapter 20";
    Revelation21 = 69, "Revelation Chapter 21";
    Revelation22 = 70, "Revelation Chapter 22";
    Revelation23 = 71, "Revelation Chapter 23";
    Revelation24 = 72, "Revelation Chapter 24";
    Revelation25 = 73, "Revelation Chapter 25";
    Revelation26 = 74, "Revelation Chapter 26";
    Revelation27 = 75, "Revelation Chapter 27";
    RevelationEndgame = 76, "Revelation Endgame";
    Paralogue1 = 77, "Paralogue 1";
    Paralogue2 = 78, "Paralogue 2";
    Paralogue3 = 79, "Paralogue 3";
    Paralogue4 = 80, "Paralogue 4";
    Paralogue5 = 81, "Paralogue 5";
    Paralogue6 = 82, "Paralogue 6";
    Paralogue7 = 83, "Paralogue 7";
    Paralogue8 = 84, "Paralogue 8";
    Paralogue9 = 85, "Paralogue 9";
    Paralogue10 = 86, "Paralogue 10";
    Paralogue11 = 87, "Paralogue 11";
    Paralogue12 = 88, "Paralogue 12";
    Paralogue13 = 89, "Paralogue 13";
    Paralogue14 = 90, "Paralogue 14";
    Paralogue15 = 91, "Paralogue 15";
    Paralogue16 = 92, "Paralogue 16";
    Paralogue17 = 93, "Paralogue 17";
    Paralogue18 = 94, "Paralogue 18";
    Paralogue19 = 95, "Paralogue 19";
    Paralogue20 = 96, "Paralogue 20";
    Paralogue21 = 97, "Paralogue 21";
    Paralogue22 = 98, "Paralogue 22";
    BirthrightInvasion1 = 99, "Birthright Invasion 1";
    BirthrightInvasion2 = 100, "Birthright Invasion 2";
    BirthrightInvasion3 = 101, "Birthright Invasion 3";
    ConquestInvasion1 = 102, "Conquest Invasion 1";
    ConquestInvasion2 = 103, "Conquest Invasion 2";
    ConquestInvasion3 = 104, "Conquest Invasion 3";
    RevelationInvasion1 = 105, "Revelation Invasion 1";
    RevelationInvasion2 = 106, "Revelation Invasion 2";
    RevelationInvasion3 = 107, "Revelation Invasion 3";
  }
}
