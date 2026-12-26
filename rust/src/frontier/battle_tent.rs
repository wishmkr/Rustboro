//! Translated from `src/battle_tent.c` by tools/rustport/c2rs.py.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    static_mut_refs,
    unsafe_op_in_unsafe_fn,
    clashing_extern_declarations,
    unpredictable_function_pointer_comparisons,
    dangerous_implicit_autorefs,
    overflowing_literals,
    clippy::modulo_one,
    clippy::type_complexity,
    unused_assignments
)]

use crate::battle_factory_screen::{DoBattleFactorySelectScreen, DoBattleFactorySwapScreen};
use crate::battle_setup::gTrainerBattleOpponent_A;
use crate::battle_tower::gFrontierTempParty;
use crate::battle_tower::{
    FrontierSpeechToString, GetFrontierTrainerName, SetBattleFacilityTrainerGfxId,
    gFacilityTrainerMons, gFacilityTrainers,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::VarSet;
use crate::ffi::{gSpecialVar_0x8005, gSpecialVar_Result};
use crate::fieldmap::gMapHeader;
use crate::frontier_util::SaveGameFrontier;
use crate::item::{AddBagItem, CopyItemName};
use crate::overworld::SetDynamicWarp;
use crate::pokemon::ZeroPlayerPartyMons;
use crate::random::Random;
use crate::string_util::gStringVar1;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sVerdanturfTentFuncs sVerdanturfTentRewards sFallarborTentFuncs sFallarborTentRewards sSlateportTentFuncs sSlateportTentRewards

static sFallarborTentFuncs: Table<CArray<Option<fn()>, 7>> =
    Table((&raw const crate::data::battle_tent::sFallarborTentFuncs).cast());
static sFallarborTentRewards: Table<CArray<u16, 1>> =
    Table((&raw const crate::data::battle_tent::sFallarborTentRewards).cast());
static sSlateportTentFuncs: Table<CArray<Option<fn()>, 10>> =
    Table((&raw const crate::data::battle_tent::sSlateportTentFuncs).cast());
static sSlateportTentRewards: Table<CArray<u16, 1>> =
    Table((&raw const crate::data::battle_tent::sSlateportTentRewards).cast());
static sVerdanturfTentFuncs: Table<CArray<Option<fn()>, 8>> =
    Table((&raw const crate::data::battle_tent::sVerdanturfTentFuncs).cast());
static sVerdanturfTentRewards: Table<CArray<u16, 1>> =
    Table((&raw const crate::data::battle_tent::sVerdanturfTentRewards).cast());

pub(crate) static sRandMonId: crate::global::Global<u16> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
pub fn CallVerdanturfTentFunction() {
    sVerdanturfTentFuncs[crate::ffi::gSpecialVar_0x8004.get()]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn InitVerdanturfTentChallenge() {
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = 0);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
}
pub(crate) fn GetVerdanturfTentPrize() {
    gSpecialVar_Result.set(crate::gl!(
        (crate::save_blocks::save2()).frontier.verdanturfTentPrize
    ));
}
pub(crate) fn SetVerdanturfTentPrize() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.verdanturfTentPrize =
            crate::ffi::gSpecialVar_0x8006.get()
    );
}
pub(crate) fn SetVerdanturfTentTrainerGfx() {
    gTrainerBattleOpponent_A.set(((Random() as i32 % 255) as u32 * 5 / 64) as u16);
    SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
}
pub(crate) fn BufferVerdanturfTentTrainerIntro() {
    if gTrainerBattleOpponent_A.get() < FRONTIER_TRAINERS_COUNT {
        FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
            &(gFacilityTrainers
                .link()
                .at(gTrainerBattleOpponent_A.get())
                .r())
            .speechBefore[0]
        )));
    }
}
pub(crate) fn SaveVerdanturfTentChallenge() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveGameFrontier();
}
pub(crate) fn SetRandomVerdanturfTentPrize() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.verdanturfTentPrize =
            sVerdanturfTentRewards[Random() % 1]
    );
}
pub(crate) fn GiveVerdanturfTentPrize() {
    if AddBagItem(
        crate::gl!((crate::save_blocks::save2()).frontier.verdanturfTentPrize),
        1,
    ) == 1
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save2()).frontier.verdanturfTentPrize),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        crate::gl!((crate::save_blocks::save2()).frontier.verdanturfTentPrize = ITEM_NONE);
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn CallFallarborTentFunction() {
    sFallarborTentFuncs[crate::ffi::gSpecialVar_0x8004.get()]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn InitFallarborTentChallenge() {
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = 0);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
}
pub(crate) fn GetFallarborTentPrize() {
    gSpecialVar_Result.set(crate::gl!(
        (crate::save_blocks::save2()).frontier.fallarborTentPrize
    ));
}
pub(crate) fn SetFallarborTentPrize() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.fallarborTentPrize =
            crate::ffi::gSpecialVar_0x8006.get()
    );
}
pub(crate) fn SaveFallarborTentChallenge() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveGameFrontier();
}
pub(crate) fn SetRandomFallarborTentPrize() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.fallarborTentPrize =
            sFallarborTentRewards[Random() % 1]
    );
}
pub(crate) fn GiveFallarborTentPrize() {
    if AddBagItem(
        crate::gl!((crate::save_blocks::save2()).frontier.fallarborTentPrize),
        1,
    ) == 1
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save2()).frontier.fallarborTentPrize),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        crate::gl!((crate::save_blocks::save2()).frontier.fallarborTentPrize = ITEM_NONE);
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
pub(crate) fn BufferFallarborTentTrainerName() {
    GetFrontierTrainerName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        gTrainerBattleOpponent_A.get(),
    );
}
#[unsafe(no_mangle)]
pub fn CallSlateportTentFunction() {
    sSlateportTentFuncs[crate::ffi::gSpecialVar_0x8004.get()]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn InitSlateportTentChallenge() {
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = 0);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
}
pub(crate) fn GetSlateportTentPrize() {
    gSpecialVar_Result.set(crate::gl!(
        (crate::save_blocks::save2()).frontier.slateportTentPrize
    ));
}
pub(crate) fn SetSlateportTentPrize() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.slateportTentPrize =
            crate::ffi::gSpecialVar_0x8006.get()
    );
}
pub(crate) fn SaveSlateportTentChallenge() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveGameFrontier();
}
pub(crate) fn SetRandomSlateportTentPrize() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.slateportTentPrize =
            sSlateportTentRewards[Random() % 1]
    );
}
pub(crate) fn GiveSlateportTentPrize() {
    if AddBagItem(
        crate::gl!((crate::save_blocks::save2()).frontier.slateportTentPrize),
        1,
    ) == 1
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save2()).frontier.slateportTentPrize),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        crate::gl!((crate::save_blocks::save2()).frontier.slateportTentPrize = ITEM_NONE);
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
pub(crate) fn SelectInitialRentalMons() {
    ZeroPlayerPartyMons();
    DoBattleFactorySelectScreen();
}
pub(crate) fn SwapRentalMons() {
    DoBattleFactorySwapScreen();
}
pub fn InSlateportBattleTent() -> u8 {
    (crate::gl!(gMapHeader.regionMapSectionId) == MAPSEC_SLATEPORT_CITY as u8
        && (crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_TENT_CORRIDOR
            || crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_TENT_BATTLE_ROOM)) as u8
}
pub(crate) fn GenerateInitialRentalMons() {
    let mut j: i32 = 0;
    let mut monSetId: u16 = 0;
    let mut species: CArray<u16, 6> = zeroed();
    let mut monIds: CArray<u16, 6> = zeroed();
    let mut heldItems: CArray<u16, 6> = zeroed();
    let firstMonId: u8 = 0;
    gFacilityTrainers.follow(crate::global::Link::<BattleFrontierTrainer>::table(
        &crate::data::battle_tower::gSlateportBattleTentTrainers,
    ));
    for i in 0..PARTY_SIZE {
        species[i] = 0;
        monIds[i] = 0;
        heldItems[i] = 0;
    }
    gFacilityTrainerMons.follow(crate::global::Link::<FacilityMon>::table(
        &crate::data::battle_tower::gSlateportBattleTentMons,
    ));
    let mut currSpecies: u16 = SPECIES_NONE;
    let mut i: i32 = 0;
    while i != PARTY_SIZE {
        monSetId = (Random() as i32 % 70) as u16;
        j = firstMonId as i32;
        while j < firstMonId as i32 + i {
            if monIds[j] == monSetId {
                break;
            }
            if species[j] == (*gFacilityTrainerMons.link().at(monSetId)).species {
                if currSpecies == SPECIES_NONE {
                    currSpecies = (*gFacilityTrainerMons.link().at(monSetId)).species;
                } else {
                    break;
                }
            }
            j += 1;
        }
        if j != i + firstMonId as i32 {
            continue;
        }
        j = firstMonId as i32;
        while j < i + firstMonId as i32 {
            if heldItems[j] != 0
                && heldItems[j]
                    == (*crate::c::view::<CArray<u16, 0>, _>(
                        &crate::data::battle_tower::gBattleFrontierHeldItems,
                    ))[(*gFacilityTrainerMons.link().at(monSetId)).itemTableId]
            {
                if (*gFacilityTrainerMons.link().at(monSetId)).species == currSpecies {
                    currSpecies = SPECIES_NONE;
                }
                break;
            }
            j += 1;
        }
        if j != i + firstMonId as i32 {
            continue;
        }
        crate::gl!((crate::save_blocks::save2()).frontier.rentalMons[i].monId = monSetId);
        species[i] = (*gFacilityTrainerMons.link().at(monSetId)).species;
        heldItems[i] = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::battle_tower::gBattleFrontierHeldItems,
        ))[(*gFacilityTrainerMons.link().at(monSetId)).itemTableId];
        monIds[i] = monSetId;
        i += 1;
    }
}
pub(crate) fn GenerateOpponentMons() {
    let mut trainerId: u16 = 0;
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    let mut monSet: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut species: CArray<u16, 3> = zeroed();
    let mut heldItems: CArray<u16, 3> = zeroed();
    let mut numMons: i32 = 0;
    gFacilityTrainers.follow(crate::global::Link::<BattleFrontierTrainer>::table(
        &crate::data::battle_tower::gSlateportBattleTentTrainers,
    ));
    gFacilityTrainerMons.follow(crate::global::Link::<FacilityMon>::table(
        &crate::data::battle_tower::gSlateportBattleTentMons,
    ));
    loop {
        loop {
            trainerId = (Random() as i32 % 30) as u16;
            i = 0;
            while i < crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                as i32
            {
                if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == trainerId {
                    break;
                }
                i += 1;
            }
            if i == crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32
            {
                break;
            }
        }
        gTrainerBattleOpponent_A.set(trainerId);
        monSet = (*gFacilityTrainers.link().at(gTrainerBattleOpponent_A.get())).monSet;
        while *monSet.at(numMons) != 0xFFFF {
            numMons += 1;
        }
        if numMons > 8 {
            break;
        }
        numMons = 0;
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) < 2 {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds
                [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)] =
                gTrainerBattleOpponent_A.get()
        );
    }
    monSet = (*gFacilityTrainers.link().at(gTrainerBattleOpponent_A.get())).monSet;
    i = 0;
    while i != FRONTIER_PARTY_SIZE {
        sRandMonId.set(*monSet.at(rem_i32(Random() as i32, numMons)));
        j = 0;
        while j < 6 {
            if (*gFacilityTrainerMons.link().at(sRandMonId.get())).species
                == (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.rentalMons[j].monId
                )))
                .species
            {
                break;
            }
            j += 1;
        }
        if j != 6 {
            continue;
        }
        k = 0;
        while k < i {
            if species[k] == (*gFacilityTrainerMons.link().at(sRandMonId.get())).species {
                break;
            }
            k += 1;
        }
        if k != i {
            continue;
        }
        k = 0;
        while k < i {
            if heldItems[k] != ITEM_NONE
                && heldItems[k]
                    == (*crate::c::view::<CArray<u16, 0>, _>(
                        &crate::data::battle_tower::gBattleFrontierHeldItems,
                    ))[(*gFacilityTrainerMons.link().at(sRandMonId.get())).itemTableId]
            {
                break;
            }
            k += 1;
        }
        if k != i {
            continue;
        }
        species[i] = (*gFacilityTrainerMons.link().at(sRandMonId.get())).species;
        heldItems[i] = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::battle_tower::gBattleFrontierHeldItems,
        ))[(*gFacilityTrainerMons.link().at(sRandMonId.get())).itemTableId];
        crate::gl!(gFrontierTempParty[i] = sRandMonId.get());
        i += 1;
    }
}
