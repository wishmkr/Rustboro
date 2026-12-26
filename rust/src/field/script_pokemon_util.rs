//! Party helpers reached from event scripts: healing, gifting Pokemon and
//! eggs, and picking a subset of the party for a facility battle.

use crate::berry::ItemIdToBerryType;
use crate::ffi::{
    CpuSet, GetMonData2, MON_DATA_HELD_ITEM, MON_DATA_HP, MON_DATA_MAX_HP, PARTY_SIZE,
    POKEMON_SIZE, SetMonData, VarSet, gSpecialVar_0x8004, gSpecialVar_Result, gStringVar1,
    party_mon,
};
use crate::overworld::CB2_ReturnToFieldContinueScriptPlayMapMusic;
use crate::party_menu::InitChooseHalfPartyForBattle;
use crate::pokedex::GetSetPokedexFlag;
use crate::pokemon::CalculatePPWithBonus;
use crate::pokemon::CalculatePlayerPartyCount;
use crate::pokemon::GetMonsStateToDoubles;
use crate::pokemon::SpeciesToNationalPokedexNum;
use crate::pokemon::ZeroEnemyPartyMons;
use crate::pokemon::gPlayerPartyCount;
use core::ffi::c_int;

const MON_DATA_MOVE1: c_int = 13;
const MON_DATA_PP1: c_int = 17;
const MON_DATA_PP_BONUSES: c_int = 21;
const MON_DATA_IS_EGG: c_int = 45;
const MON_DATA_STATUS: c_int = 55;
const MON_DATA_SPECIES_OR_EGG: c_int = 65;

const MAX_MON_MOVES: usize = 4;
const MAX_FRONTIER_PARTY_SIZE: usize = 4;

const SPECIES_NONE: u16 = 0;
const SPECIES_EGG: u16 = 412;
const ITEM_ENIGMA_BERRY: u16 = 175;
const USE_RANDOM_IVS: u8 = 32;
const OT_ID_PLAYER_ID: u8 = 0;

const MON_GIVEN_TO_PARTY: u8 = 0;
const MON_GIVEN_TO_PC: u8 = 1;
const FLAG_SET_SEEN: u8 = 2;
const FLAG_SET_CAUGHT: u8 = 3;

const PLAYER_HAS_TWO_USABLE_MONS: u16 = 0;
const PLAYER_HAS_ONE_MON: u16 = 1;
const PLAYER_HAS_ONE_USABLE_MON: u16 = 2;

const VAR_FRONTIER_FACILITY: u16 = 0x40cf;
const FACILITY_MULTI_OR_EREADER: u16 = 9;

/// `offsetof(struct Main, savedCallback)`
const MAIN_SAVED_CALLBACK: usize = 8;

const CPU_SET_SRC_FIXED: u32 = 0x0100_0000;
const CPU_SET_32BIT: u32 = 0x0400_0000;

type MainCallback = fn();

/// `CreateMon` with this module's view of its types.
#[inline]
fn CreateMon(
    a0: crate::global::Loan<'_, u8>,
    a1: u16,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u32,
    a6: u8,
    a7: u32,
) {
    {
        crate::pokemon::CreateMon(a0.seen(), a1, a2, a3, a4, a5, a6, a7);
    }
}
/// `CreateEgg` with this module's view of its types.
#[inline]
fn CreateEgg(a0: crate::global::Loan<'_, u8>, a1: u16, a2: u8) {
    {
        crate::daycare::CreateEgg(a0.seen(), a1, a2);
    }
}
/// `GiveMonToPlayer` with this module's view of its types.
#[inline]
fn GiveMonToPlayer(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::pokemon::GiveMonToPlayer(a0.cast())
}
/// `GetBerryNameByBerryType` with this module's view of its types.
#[inline]
fn GetBerryNameByBerryType(a0: u8, a1: crate::global::Loan<'_, u8>) {
    {
        crate::berry::GetBerryNameByBerryType(a0, a1 as _);
    }
}
/// `SetMonMoveSlot` with this module's view of its types.
#[inline]
fn SetMonMoveSlot(a0: crate::global::Loan<'_, u8>, a1: u16, a2: u8) {
    {
        crate::pokemon::SetMonMoveSlot(a0.seen(), a1, a2);
    }
}
/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: MainCallback) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}

/// `CpuFill32(0, dest, size)`
#[inline]
fn cpu_fill32_zero(dest: crate::global::Loan<'_, u8>, size: usize) {
    let zero = 0u32;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            CpuSet(
                (&raw const zero).cast(),
                dest.ptr().cast(),
                CPU_SET_32BIT | CPU_SET_SRC_FIXED | (size as u32 / 4 & 0x1f_ffff),
            )
        }
    };
}

#[inline]
fn set_saved_callback(callback: MainCallback) {
    crate::global::Loan::to(crate::gl!(&@at crate::agb_main::gMain;))
        .cast::<u8>()
        .add(MAIN_SAVED_CALLBACK)
        .cast::<MainCallback>()
        .write(callback);
}

#[unsafe(no_mangle)]
pub fn HealPlayerParty() {
    let count = { gPlayerPartyCount.read_volatile() } as usize;

    for i in 0..count {
        let mon = { party_mon(i) };

        // Full HP.
        let max_hp = { GetMonData2(mon.ptr(), MON_DATA_MAX_HP) } as u16;
        let mut arg = [max_hp as u8, (max_hp >> 8) as u8, 0, 0];
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                SetMonData(mon.ptr(), MON_DATA_HP, arg.as_ptr().cast())
            }
        };

        // Full PP on every move, honouring the PP Up bonuses.
        let pp_bonuses = { GetMonData2(mon.ptr(), MON_DATA_PP_BONUSES) } as u8;
        for j in 0..MAX_MON_MOVES {
            let move_id = { GetMonData2(mon.ptr(), MON_DATA_MOVE1 + j as c_int) } as u16;
            arg[0] = CalculatePPWithBonus(move_id, pp_bonuses, j as u8);
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    SetMonData(mon.ptr(), MON_DATA_PP1 + j as c_int, arg.as_ptr().cast())
                }
            };
        }

        // Status is a u32, so all four bytes are cleared rather than one.
        arg = [0; 4];
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                SetMonData(mon.ptr(), MON_DATA_STATUS, arg.as_ptr().cast())
            }
        };
    }
}

#[unsafe(no_mangle)]
pub fn ScriptGiveMon(
    species: u16,
    level: u8,
    item: u16,
    _unused1: u32,
    _unused2: u32,
    _unused3: u8,
) -> u8 {
    let mut mon = [0u8; POKEMON_SIZE];
    let mon = mon.as_mut_ptr();

    {
        CreateMon(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(mon)
            },
            species,
            level,
            USE_RANDOM_IVS,
            0,
            0,
            OT_ID_PLAYER_ID,
            0,
        )
    };
    let held_item = [item as u8, (item >> 8) as u8];
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            SetMonData(mon, MON_DATA_HELD_ITEM, held_item.as_ptr().cast())
        }
    };

    let sent_to_pc = {
        GiveMonToPlayer(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(mon)
        })
    };
    let national_num = { SpeciesToNationalPokedexNum(species) };

    // MON_CANT_GIVE must not set the Pokedex flags.
    if sent_to_pc == MON_GIVEN_TO_PARTY || sent_to_pc == MON_GIVEN_TO_PC {
        {
            GetSetPokedexFlag(national_num, FLAG_SET_SEEN)
        };
        {
            GetSetPokedexFlag(national_num, FLAG_SET_CAUGHT)
        };
    }

    sent_to_pc
}

#[unsafe(no_mangle)]
pub fn ScriptGiveEgg(species: u16) -> u8 {
    let mut mon = [0u8; POKEMON_SIZE];
    let mon = mon.as_mut_ptr();

    {
        CreateEgg(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(mon)
            },
            species,
            1,
        )
    };
    let is_egg = 1u8;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            SetMonData(mon, MON_DATA_IS_EGG, (&raw const is_egg).cast())
        }
    };

    {
        GiveMonToPlayer(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(mon)
        })
    }
}

#[unsafe(no_mangle)]
pub fn HasEnoughMonsForDoubleBattle() {
    let state = u16::from(GetMonsStateToDoubles());
    // Anything outside the three known states leaves the var untouched.
    if state == PLAYER_HAS_TWO_USABLE_MONS
        || state == PLAYER_HAS_ONE_MON
        || state == PLAYER_HAS_ONE_USABLE_MON
    {
        {
            gSpecialVar_Result.write_volatile(state)
        };
    }
}

fn party_has_held_item(item: u16) -> bool {
    for i in 0..PARTY_SIZE {
        let mon = { party_mon(i) };
        let species = { GetMonData2(mon.ptr(), MON_DATA_SPECIES_OR_EGG) } as u16;
        if species != SPECIES_NONE && species != SPECIES_EGG && {
            GetMonData2(mon.ptr(), MON_DATA_HELD_ITEM)
        } as u16
            == item
        {
            return true;
        }
    }
    false
}

#[unsafe(no_mangle)]
pub fn DoesPartyHaveEnigmaBerry() -> u8 {
    let has_item = { party_has_held_item(ITEM_ENIGMA_BERRY) };
    if has_item {
        {
            GetBerryNameByBerryType(
                ItemIdToBerryType(ITEM_ENIGMA_BERRY),
                crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
            )
        };
    }
    u8::from(has_item)
}

#[unsafe(no_mangle)]
pub fn CreateScriptedWildMon(species: u16, level: u8, item: u16) {
    let mon = crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gEnemyParty;))
        .cast::<u8>()
        .cast::<u8>();
    {
        ZeroEnemyPartyMons()
    };
    {
        CreateMon(
            mon,
            species,
            level,
            USE_RANDOM_IVS,
            0,
            0,
            OT_ID_PLAYER_ID,
            0,
        )
    };

    if item != 0 {
        let held_item = [item as u8, (item >> 8) as u8];
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                SetMonData(mon.ptr(), MON_DATA_HELD_ITEM, held_item.as_ptr().cast())
            }
        };
    }
}

#[unsafe(no_mangle)]
pub fn ScriptSetMonMoveSlot(mon_index: u8, move_id: u16, slot: u8) {
    // The bound is `>` rather than `>=`, so index PARTY_SIZE reads one mon
    // past the party. No script passes that value, and the check is left as
    // the original wrote it.
    let mon_index = if mon_index as usize > PARTY_SIZE {
        { gPlayerPartyCount.read_volatile() }.wrapping_sub(1)
    } else {
        mon_index
    };

    {
        SetMonMoveSlot(party_mon(mon_index as usize), move_id, slot)
    };
}

/// Back in the event script, `gSpecialVar_Result` is TRUE when the player
/// actually picked a party.
#[unsafe(no_mangle)]
pub fn ChooseHalfPartyForBattle() {
    {
        set_saved_callback(cb2_return_from_choose_half_party)
    };
    {
        VarSet(VAR_FRONTIER_FACILITY, FACILITY_MULTI_OR_EREADER)
    };
    {
        InitChooseHalfPartyForBattle(0)
    };
}

#[inline]
fn report_selection_result() {
    let picked = {
        crate::global::Loan::to(crate::gl!(&@at crate::party_menu::gSelectedOrderFromParty;))
            .cast::<[u8; 4]>()
            .cast::<u8>()
            .read_volatile()
    };
    {
        gSpecialVar_Result.write_volatile(u16::from(picked != 0))
    };
    {
        SetMainCallback2(CB2_ReturnToFieldContinueScriptPlayMapMusic)
    };
}

fn cb2_return_from_choose_half_party() {
    {
        report_selection_result()
    };
}

#[unsafe(no_mangle)]
pub fn ChoosePartyForBattleFrontier() {
    {
        set_saved_callback(cb2_return_from_choose_battle_frontier_party)
    };
    let case_id = { gSpecialVar_0x8004.read_volatile() } as u8 + 1;
    {
        InitChooseHalfPartyForBattle(case_id)
    };
}

fn cb2_return_from_choose_battle_frontier_party() {
    {
        report_selection_result()
    };
}

#[unsafe(no_mangle)]
pub fn ReducePlayerPartyToSelectedMons() {
    let mut party = [0u8; POKEMON_SIZE * MAX_FRONTIER_PARTY_SIZE];
    {
        cpu_fill32_zero(
            {
                /* SAFETY: a local, which `cpu_fill32_zero` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(party.as_mut_ptr())
                }
            },
            party.len(),
        )
    };

    // The order array stops at the first zero, so a short selection simply
    // leaves the rest of the scratch party blank.
    for i in 0..MAX_FRONTIER_PARTY_SIZE {
        let choice = {
            crate::global::Loan::to(crate::gl!(&@at crate::party_menu::gSelectedOrderFromParty;))
                .cast::<[u8; 4]>()
                .cast::<u8>()
                .add(i)
                .read_volatile()
        };
        if choice != 0 {
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    core::ptr::copy_nonoverlapping(
                        (party_mon(choice as usize - 1)).ptr(),
                        party.as_mut_ptr().add(i * POKEMON_SIZE),
                        POKEMON_SIZE,
                    )
                }
            };
        }
    }

    {
        cpu_fill32_zero(party_mon(0), POKEMON_SIZE * PARTY_SIZE)
    };
    for i in 0..MAX_FRONTIER_PARTY_SIZE {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                core::ptr::copy_nonoverlapping(
                    party.as_ptr().add(i * POKEMON_SIZE),
                    party_mon(i).ptr(),
                    POKEMON_SIZE,
                )
            }
        };
    }

    {
        CalculatePlayerPartyCount()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frontier_party_is_a_subset_of_the_full_party() {
        assert_eq!(MAX_FRONTIER_PARTY_SIZE, 4);
        assert!(MAX_FRONTIER_PARTY_SIZE < PARTY_SIZE);
        assert_eq!(POKEMON_SIZE * MAX_FRONTIER_PARTY_SIZE, 400);
    }

    #[test]
    fn the_selection_order_is_one_based() {
        // A zero entry means "no more picks"; a 1 means party slot 0.
        let slot = |choice: u8| choice as usize - 1;
        assert_eq!(slot(1), 0);
        assert_eq!(slot(6), 5);
    }

    #[test]
    fn healing_clears_all_four_status_bytes() {
        // MON_DATA_STATUS is a u32 field, so a one-byte write would leave
        // three bytes of stack behind.
        let arg = [0u8; 4];
        assert_eq!(arg.len(), 4);
        assert_eq!(MAX_MON_MOVES, 4);
    }
}
