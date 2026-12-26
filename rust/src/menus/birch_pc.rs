//! Professor Birch's Pokédex rating, from the PC or in person (was
//! src/birch_pc.c).

use crate::event_data::is_national_pokedex_enabled;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006};
use crate::pokedex::{GetHoennPokedexCount, GetNationalPokedexCount, GetSetPokedexFlag};
use crate::pokemon::SpeciesToNationalPokedexNum;

const FLAG_GET_SEEN: u8 = 0;
const FLAG_GET_CAUGHT: u8 = 1;
const SPECIES_JIRACHI: u16 = 409;
const SPECIES_DEOXYS: u16 = 410;
const HOENN_DEX_COUNT: u16 = 202;
/// Jirachi and Deoxys are in the Hoenn dex but don't count for completing it.
const HOENN_DEX_COUNT_WITHOUT_MYTHICALS: u16 = HOENN_DEX_COUNT - 2;

/// `ShowFieldMessage` with this module's view of its types.
#[inline]
fn ShowFieldMessage(a0: crate::global::View<'_, u8>) -> u8 {
    crate::field_message_box::ShowFieldMessage(a0 as _)
}

/// The rating for fewer than `10 * (i + 1)` Pokémon.
fn rating_texts() -> [crate::global::Rom<u8>; 20] {
    [
        crate::label!(gBirchDexRatingText_LessThan10),
        crate::label!(gBirchDexRatingText_LessThan20),
        crate::label!(gBirchDexRatingText_LessThan30),
        crate::label!(gBirchDexRatingText_LessThan40),
        crate::label!(gBirchDexRatingText_LessThan50),
        crate::label!(gBirchDexRatingText_LessThan60),
        crate::label!(gBirchDexRatingText_LessThan70),
        crate::label!(gBirchDexRatingText_LessThan80),
        crate::label!(gBirchDexRatingText_LessThan90),
        crate::label!(gBirchDexRatingText_LessThan100),
        crate::label!(gBirchDexRatingText_LessThan110),
        crate::label!(gBirchDexRatingText_LessThan120),
        crate::label!(gBirchDexRatingText_LessThan130),
        crate::label!(gBirchDexRatingText_LessThan140),
        crate::label!(gBirchDexRatingText_LessThan150),
        crate::label!(gBirchDexRatingText_LessThan160),
        crate::label!(gBirchDexRatingText_LessThan170),
        crate::label!(gBirchDexRatingText_LessThan180),
        crate::label!(gBirchDexRatingText_LessThan190),
        crate::label!(gBirchDexRatingText_LessThan200),
    ]
}

fn is_caught(species: u16) -> bool {
    // SAFETY: plain Pokédex queries.
    GetSetPokedexFlag(SpeciesToNationalPokedexNum(species), FLAG_GET_CAUGHT) != 0
}

/// Puts the seen and caught counts in `VAR_0x8005`/`VAR_0x8006`: Hoenn's if
/// `VAR_0x8004` is 0, else the national ones. Returns whether the national
/// dex is on.
pub fn script_get_pokedex_info() -> bool {
    // SAFETY: the special vars are plain u16s only the script engine uses.
    {
        let (seen, caught) = if gSpecialVar_0x8004.get() == 0 {
            (
                GetHoennPokedexCount(FLAG_GET_SEEN),
                GetHoennPokedexCount(FLAG_GET_CAUGHT),
            )
        } else {
            (
                GetNationalPokedexCount(FLAG_GET_SEEN),
                GetNationalPokedexCount(FLAG_GET_CAUGHT),
            )
        };
        gSpecialVar_0x8005.set(seen);
        gSpecialVar_0x8006.set(caught);
    }
    is_national_pokedex_enabled()
}

/// Birch's comment on `count` Pokémon caught in the Hoenn dex.
pub fn pokedex_rating_text(count: u16) -> crate::global::Rom<u8> {
    let jirachi_or_deoxys_counted = match count {
        // one of them caught: one short of the 200 that count
        HOENN_DEX_COUNT_WITHOUT_MYTHICALS => {
            is_caught(SPECIES_JIRACHI) || is_caught(SPECIES_DEOXYS)
        }
        // both caught: still one short
        201 => is_caught(SPECIES_JIRACHI) && is_caught(SPECIES_DEOXYS),
        HOENN_DEX_COUNT => false,
        200.. => return crate::label!(gBirchDexRatingText_LessThan10),
        _ => {
            let texts = rating_texts();
            return texts
                .get(usize::from(count / 10))
                .copied()
                .unwrap_or(texts[0]);
        }
    };
    if jirachi_or_deoxys_counted {
        crate::label!(gBirchDexRatingText_LessThan200)
    } else {
        crate::label!(gBirchDexRatingText_DexCompleted)
    }
}

pub fn show_pokedex_rating_message() {
    // SAFETY: as in script_get_pokedex_info; ShowFieldMessage takes any text.
    {
        ShowFieldMessage(pokedex_rating_text(gSpecialVar_0x8004.get()))
    };
}

// ------------------------------------------------------------------ C names

#[unsafe(no_mangle)]
pub fn ScriptGetPokedexInfo() -> u16 {
    script_get_pokedex_info().into()
}

#[unsafe(no_mangle)]
pub fn GetPokedexRatingText(count: u16) -> crate::global::Rom<u8> {
    pokedex_rating_text(count)
}

#[unsafe(no_mangle)]
pub fn ShowPokedexRatingMessage() {
    show_pokedex_rating_message();
}
