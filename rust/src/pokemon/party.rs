//! The player's party and PC boxes.
//!
//! Like the save blocks (see crate::save_blocks), these are the game's
//! globals: the party is `gPlayerParty` and the PC is the block
//! `gPokemonStoragePtr` points to (the save code sets it at boot).

use crate::c::CArray;
use crate::types::{Pokemon, PokemonStorage};

pub const PARTY_SIZE: usize = 6;
pub const TOTAL_BOXES_COUNT: usize = 14;
pub const IN_BOX_COUNT: usize = 30;

/// The player's party.
///
/// Relies on:
/// No other reference to the party may be in use while the result lives.
pub fn player_party() -> crate::global::Link<CArray<Pokemon, PARTY_SIZE>> {
    crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
}

/// The PC's boxes.
///
/// Relies on:
/// As for [`player_party`]; the storage is set up at boot.
pub fn pc_storage() -> crate::global::Link<PokemonStorage> {
    crate::load_save::gPokemonStoragePtr.get().cast()
}
