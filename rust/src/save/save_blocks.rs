//! Access to the save blocks.
//!
//! The game state that gets saved lives in two structs in EWRAM,
//! `SaveBlock1` (the world: flags, vars, items, map state...) and
//! `SaveBlock2` (the player: name, options, Pokédex, play time...). The save
//! code (load_save.rs) keeps them behind `gSaveBlock1Ptr` and
//! `gSaveBlock2Ptr`, which it sets at boot before any game code runs and
//! moves only while nothing else runs (when it shuffles the blocks around to
//! defeat memory-editing cheats).

use crate::load_save::{gSaveBlock1Ptr, gSaveBlock2Ptr};
pub use crate::load_save::{save1, save2};
use crate::types::{SaveBlock1, SaveBlock2};

/// The first save block.
///
/// Relies on:
/// No other reference to the block may be in use while the result lives
/// (keep it short: within one function, not across calls into other game
/// code that might take its own).
pub fn save_block1() -> crate::global::Link<SaveBlock1> {
    gSaveBlock1Ptr.link()
}

/// The second save block.
///
/// Relies on:
/// As for [`save_block1`].
pub fn save_block2() -> crate::global::Link<SaveBlock2> {
    gSaveBlock2Ptr.link()
}
