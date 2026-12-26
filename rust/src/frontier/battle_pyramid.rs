//! Translated from `src/battle_pyramid.c` by tools/rustport/c2rs.py.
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
    clippy::eq_op,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::DoSoftReset;
use crate::battle_main::{gBattleOutcome, gBattleTypeFlags};
use crate::battle_pyramid_bag::InitBattlePyramidBagCursorPosition;
use crate::battle_setup::{gTrainerBattleOpponent_A, gTrainerBattleOpponent_B};
use crate::battle_tower::{
    FrontierSpeechToString, GetBattleFacilityTrainerGfxId, GetRandomScaledFrontierTrainerId,
    SetFacilityPtrsGetLevel, gFacilityTrainers,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::VarSet;
use crate::ffi::{
    gSpecialVar_0x8000, gSpecialVar_0x8001, gSpecialVar_0x8005, gSpecialVar_0x8006,
    gSpecialVar_LastTalked, gSpecialVar_Result,
};
use crate::field_control_avatar::gSelectedObjectEvent;
use crate::field_message_box::ShowFieldMessage;
use crate::field_player_avatar::gObjectEvents;
use crate::field_screen_effect::WriteBattlePyramidViewScanlineEffectBuffer;
use crate::fieldmap::{SaveMapView, gBackupMapLayout, gMapHeader};
use crate::item::{AddBagItem, AddPyramidBagItem, CopyItemName};
use crate::load_save::LoadPlayerParty;
use crate::overworld::Overworld_GetMapHeaderByGroupAndId;
use crate::palette::gPaletteFade;
use crate::palette::gPlttBufferUnfaded;
use crate::party_menu::gSelectedOrderFromParty;
use crate::pokemon::{
    CalculateMonStats, GetMonData3, GetSpeciesName, SetMonData, SetMonMoveSlot, gEnemyParty,
    gPlayerParty,
};
use crate::random::{Random, Random2, SeedRng2};
use crate::save::TrySavingData;
use crate::script::RunOnLoadMapScript;
use crate::script::ScriptContext_SetupScript;
use crate::sound::PlaySE;
use crate::start_menu::ShowBattlePyramidStartMenu;
use crate::string_util::gStringVar1;
use crate::task::DestroyTask;
use crate::trainer_see::GetChosenApproachingTrainerObjectEventId;
#[allow(unused_imports)]
use crate::types::*;
use crate::util::gBitTable;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
// Data tables (translate with cdata.py): sLevel50WildMons_Round1 sLevel50WildMons_Round2 sLevel50WildMons_Round3 sLevel50WildMons_Round4 sLevel50WildMons_Round5 sLevel50WildMons_Round6 sLevel50WildMons_Round7 sLevel50WildMons_Round8 sLevel50WildMons_Round9 sLevel50WildMons_Round10 sLevel50WildMons_Round11 sLevel50WildMons_Round12 sLevel50WildMons_Round13 sLevel50WildMons_Round14 sLevel50WildMons_Round15 sLevel50WildMons_Round16 sLevel50WildMons_Round17 sLevel50WildMons_Round18 sLevel50WildMons_Round19 sLevel50WildMons_Round20 sLevel50WildMonPointers sOpenLevelWildMons_Round1 sOpenLevelWildMons_Round2 sOpenLevelWildMons_Round3 sOpenLevelWildMons_Round4 sOpenLevelWildMons_Round5 sOpenLevelWildMons_Round6 sOpenLevelWildMons_Round7 sOpenLevelWildMons_Round8 sOpenLevelWildMons_Round9 sOpenLevelWildMons_Round10 sOpenLevelWildMons_Round11 sOpenLevelWildMons_Round12 sOpenLevelWildMons_Round13 sOpenLevelWildMons_Round14 sOpenLevelWildMons_Round15 sOpenLevelWildMons_Round16 sOpenLevelWildMons_Round17 sOpenLevelWildMons_Round18 sOpenLevelWildMons_Round19 sOpenLevelWildMons_Round20 sOpenLevelWildMonPointers sPyramidFloorTemplates sPyramidFloorTemplateOptions sFloorTemplateOffsets sPickupItemsLvl50 sPickupItemsLvlOpen sPickupItemSlots sPickupItemOffsets sTrainerClassEncounterMusic sTrainerTextGroups sExitDirectionHintTexts1 sRemainingItemsHintTexts1 sRemainingTrainersHintTexts1 sExitDirectionHintTexts2 sRemainingItemsHintTexts2 sRemainingTrainersHintTexts2 sExitDirectionHintTexts3 sRemainingItemsHintTexts3 sRemainingTrainersHintTexts3 sExitDirectionHintTexts4 sRemainingItemsHintTexts4 sRemainingTrainersHintTexts4 sExitDirectionHintTexts5 sRemainingItemsHintTexts5 sRemainingTrainersHintTexts5 sExitDirectionHintTexts6 sRemainingItemsHintTexts6 sRemainingTrainersHintTexts6 sPostBattleHintTexts1 sPostBattleHintTexts2 sPostBattleHintTexts3 sPostBattleHintTexts4 sPostBattleHintTexts5 sPostBattleHintTexts6 sPostBattleTexts sHintTextTypes sBattlePyramidFunctions sShortStreakRewardItems sLongStreakRewardItems sBorderedSquareIds sPickupPercentages

/// `struct PyramidWildMon`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PyramidWildMon {
    pub species: u16,
    pub lvl: u8,
    pub abilityNum: u8,
    pub moves: CArray<u16, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PyramidWildMon {}

unsafe impl Sync for PyramidWildMon {}

/// `struct PyramidFloorTemplate`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PyramidFloorTemplate {
    pub numItems: u8,
    pub numTrainers: u8,
    pub itemPositions: u8,
    pub trainerPositions: u8,
    pub runMultiplier: u8,
    pub layoutOffsets: CArray<u8, 8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PyramidFloorTemplate {}

unsafe impl Sync for PyramidFloorTemplate {}

/// `struct PyramidTrainerEncounterMusic`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PyramidTrainerEncounterMusic {
    pub trainerClass: u8,
    pub trainerEncounterMusic: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PyramidTrainerEncounterMusic {}

unsafe impl Sync for PyramidTrainerEncounterMusic {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PyramidWildMon>() == 12);
    assert!(offset_of!(PyramidWildMon, species) == 0);
    assert!(offset_of!(PyramidWildMon, lvl) == 2);
    assert!(offset_of!(PyramidWildMon, abilityNum) == 3);
    assert!(offset_of!(PyramidWildMon, moves) == 4);
    assert!(size_of::<PyramidFloorTemplate>() == 16);
    assert!(offset_of!(PyramidFloorTemplate, numItems) == 0);
    assert!(offset_of!(PyramidFloorTemplate, numTrainers) == 1);
    assert!(offset_of!(PyramidFloorTemplate, itemPositions) == 2);
    assert!(offset_of!(PyramidFloorTemplate, trainerPositions) == 3);
    assert!(offset_of!(PyramidFloorTemplate, runMultiplier) == 4);
    assert!(offset_of!(PyramidFloorTemplate, layoutOffsets) == 5);
    assert!(size_of::<PyramidTrainerEncounterMusic>() == 4);
    assert!(offset_of!(PyramidTrainerEncounterMusic, trainerClass) == 0);
    assert!(offset_of!(PyramidTrainerEncounterMusic, trainerEncounterMusic) == 1);
};

const NUM_LAYOUT_OFFSETS: i32 = 8;

static sBattlePyramidFunctions: Table<CArray<Option<fn()>, 18>> =
    Table((&raw const crate::data::battle_pyramid::sBattlePyramidFunctions).cast());
static sBorderedSquareIds: Table<CArray<CArray<u8, 4>, 16>> =
    Table((&raw const crate::data::battle_pyramid::sBorderedSquareIds).cast());
static sFloorTemplateOffsets: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::battle_pyramid::sFloorTemplateOffsets).cast());
static sHintTextTypes: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::battle_pyramid::sHintTextTypes).cast());
static sLevel50WildMonPointers: Table<CArray<crate::global::Link<PyramidWildMon>, 20>> =
    Table((&raw const crate::data::battle_pyramid::sLevel50WildMonPointers).cast());
static sLongStreakRewardItems: Table<CArray<u16, 9>> =
    Table((&raw const crate::data::battle_pyramid::sLongStreakRewardItems).cast());
static sOpenLevelWildMonPointers: Table<CArray<crate::global::Link<PyramidWildMon>, 20>> =
    Table((&raw const crate::data::battle_pyramid::sOpenLevelWildMonPointers).cast());
static sPickupItemOffsets: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::battle_pyramid::sPickupItemOffsets).cast());
static sPickupItemSlots: Table<CArray<CArray<u8, 2>, 63>> =
    Table((&raw const crate::data::battle_pyramid::sPickupItemSlots).cast());
static sPickupItemsLvl50: Table<CArray<CArray<u16, 10>, 20>> =
    Table((&raw const crate::data::battle_pyramid::sPickupItemsLvl50).cast());
static sPickupItemsLvlOpen: Table<CArray<CArray<u16, 10>, 20>> =
    Table((&raw const crate::data::battle_pyramid::sPickupItemsLvlOpen).cast());
static sPickupPercentages: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::battle_pyramid::sPickupPercentages).cast());
static sPostBattleTexts: Table<CArray<*mut crate::global::Link<crate::global::Link<u8>>, 6>> =
    Table((&raw const crate::data::battle_pyramid::sPostBattleTexts).cast());
static sPyramidFloorTemplateOptions: Table<CArray<CArray<u8, 2>, 34>> =
    Table((&raw const crate::data::battle_pyramid::sPyramidFloorTemplateOptions).cast());
static sPyramidFloorTemplates: Table<CArray<PyramidFloorTemplate, 16>> =
    Table((&raw const crate::data::battle_pyramid::sPyramidFloorTemplates).cast());
static sShortStreakRewardItems: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::battle_pyramid::sShortStreakRewardItems).cast());
static sTrainerClassEncounterMusic: Table<CArray<PyramidTrainerEncounterMusic, 54>> =
    Table((&raw const crate::data::battle_pyramid::sTrainerClassEncounterMusic).cast());
static sTrainerTextGroups: Table<CArray<CArray<u8, 2>, 50>> =
    Table((&raw const crate::data::battle_pyramid::sTrainerTextGroups).cast());

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn CallBattlePyramidFunction() {
    sBattlePyramidFunctions[crate::ffi::gSpecialVar_0x8004.get()]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn InitPyramidChallenge() {
    let mut isCurrent: u32 = 0;
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = 0);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    if lvlMode != FRONTIER_LVL_50 as u32 {
        isCurrent = crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
            & STREAK_PYRAMID_OPEN;
    } else {
        isCurrent = crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
            & STREAK_PYRAMID_50;
    }
    if isCurrent == 0 {
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode] = 0);
        InitPyramidBagItems(lvlMode as u8);
    }
    InitBattlePyramidBagCursorPosition();
    gTrainerBattleOpponent_A.set(0);
    gBattleOutcome.set(0);
}
pub(crate) fn GetBattlePyramidData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        PYRAMID_DATA_PRIZE => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidPrize
            ));
        }
        PYRAMID_DATA_WIN_STREAK => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]
            ));
        }
        PYRAMID_DATA_WIN_STREAK_ACTIVE => {
            if lvlMode != FRONTIER_LVL_50 as u32 {
                gSpecialVar_Result.set(
                    crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) as u16
                        & STREAK_PYRAMID_OPEN as u16,
                );
            } else {
                gSpecialVar_Result.set(
                    crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) as u16
                        & STREAK_PYRAMID_50 as u16,
                );
            }
        }
        PYRAMID_DATA_WIN_STREAK_50 => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidWinStreaks[0]
            ));
        }
        PYRAMID_DATA_WIN_STREAK_OPEN => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidWinStreaks[1]
            ));
        }
        PYRAMID_DATA_WIN_STREAK_ACTIVE_50 => {
            gSpecialVar_Result.set(
                crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) as u16
                    & STREAK_PYRAMID_50 as u16,
            );
        }
        PYRAMID_DATA_WIN_STREAK_ACTIVE_OPEN => {
            gSpecialVar_Result.set(
                crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) as u16
                    & STREAK_PYRAMID_OPEN as u16,
            );
        }
        _ => {}
    }
}
pub(crate) fn SetBattlePyramidData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        PYRAMID_DATA_PRIZE => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidPrize =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        PYRAMID_DATA_WIN_STREAK => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode] =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        PYRAMID_DATA_WIN_STREAK_ACTIVE => {
            if lvlMode != FRONTIER_LVL_50 as u32 {
                if gSpecialVar_0x8006.get() != 0 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags |=
                            STREAK_PYRAMID_OPEN
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags &= 0xffffdfff
                    );
                }
            } else {
                if gSpecialVar_0x8006.get() != 0 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags |=
                            STREAK_PYRAMID_50
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags &= 0xffffefff
                    );
                }
            }
        }
        PYRAMID_DATA_TRAINER_FLAGS => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidTrainerFlags =
                    gSpecialVar_0x8006.get() as u8
            );
        }
        _ => {}
    }
}
pub(crate) fn SavePyramidChallenge() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveMapView();
    TrySavingData(SAVE_LINK);
}
pub(crate) fn SetBattlePyramidPrize() {
    if crate::gl!(
        (crate::save_blocks::save2()).frontier.pyramidWinStreaks
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())]
    ) > 41
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidPrize =
                sLongStreakRewardItems[Random() % 9]
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidPrize =
                sShortStreakRewardItems[Random() % 6]
        );
    }
}
pub(crate) fn GiveBattlePyramidPrize() {
    if AddBagItem(
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidPrize),
        1,
    ) == 1
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save2()).frontier.pyramidPrize),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidPrize = 0);
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
pub(crate) fn SeedPyramidFloor() {
    for i in 0..4i32 {
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[i] = Random());
    }
    crate::gl!((crate::save_blocks::save2()).frontier.pyramidTrainerFlags = 0);
}
pub(crate) fn SetPickupItem() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let floor: u32 =
        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as u32;
    let mut round: u32 =
        (crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]) as i32 / 7
            % 20) as u32;
    if round >= TOTAL_PYRAMID_ROUNDS as u32 {
        round = 19;
    }
    let id: u8 = GetPyramidFloorTemplateId();
    let itemIndex: i32 =
        gSpecialVar_LastTalked.get() as i32 - sPyramidFloorTemplates[id].numTrainers as i32 - 1;
    let mut rand: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[itemIndex / 2]) as i32;
    SeedRng2(rand as u16);
    for i in 0..(itemIndex + 1) {
        rand = Random2() as i32 % 100;
    }
    let mut i: i32 = sPickupItemOffsets[floor] as i32;
    while i < 63 {
        if rand < sPickupItemSlots[i][0] as i32 {
            break;
        }
        i += 1;
    }
    if lvlMode != FRONTIER_LVL_50 as u32 {
        gSpecialVar_0x8000.set(sPickupItemsLvlOpen[round][sPickupItemSlots[i][1]]);
    } else {
        gSpecialVar_0x8000.set(sPickupItemsLvl50[round][sPickupItemSlots[i][1]]);
    }
    gSpecialVar_0x8001.set(1);
}
pub(crate) fn HidePyramidItem() {
    let events: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).objectEventTemplates[0]
    ));
    let mut i: i32 = 0;
    loop {
        if (*events.at(i)).localId as u16 == gSpecialVar_LastTalked.get() {
            (*events.at(i)).x = 32767;
            (*events.at(i)).y = 32767;
            break;
        }
        i += 1;
        if (*events.at(i)).localId == LOCALID_NONE {
            break;
        }
    }
}
pub(crate) fn SetPyramidFacilityTrainers() {
    gFacilityTrainers.follow(crate::global::Link::<BattleFrontierTrainer>::table(
        &crate::data::battle_tower::gBattleFrontierTrainers,
    ));
}
pub(crate) fn ShowPostBattleHintText() {
    let mut id: u8 = 0;
    let mut textGroup: i32 = 0;
    let mut textIndex: i32 = 0;
    let events: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).objectEventTemplates[0]
    ));
    let trainerId: u16 = LocalIdToPyramidTrainerId({
        let gl_s0 = crate::gl!(gSelectedObjectEvent);
        crate::gl!(gObjectEvents[gl_s0].localId)
    });
    for i in 0..50i32 {
        if sTrainerTextGroups[i][0] == (*gFacilityTrainers.link().at(trainerId)).facilityClass {
            textGroup = sTrainerTextGroups[i][1] as i32;
            break;
        }
    }
    let mut hintType: i32 = sHintTextTypes[({
        let gl_s0 = crate::gl!(gSelectedObjectEvent);
        crate::gl!(gObjectEvents[gl_s0].localId)
    }) as i32
        - 1] as i32;
    let mut i: i32 = 0;
    while i == 0 {
        match hintType {
            0 => {
                textIndex = GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    8,
                    HINT_EXIT_DIRECTION,
                ) as i32;
                i = 1;
            }
            1 => {
                i = 0;
                while i < GetNumBattlePyramidObjectEvents() as i32 {
                    if (*events.at(i)).graphicsId == OBJ_EVENT_GFX_ITEM_BALL
                        && (*events.at(i)).x != 32767
                        && (*events.at(i)).y != 32767
                    {
                        textIndex += 1;
                    }
                    i += 1;
                }
                i = 1;
            }
            2 => {
                id = GetPyramidFloorTemplateId();
                textIndex = sPyramidFloorTemplates[id].numTrainers as i32;
                for i in 0..MAX_PYRAMID_TRAINERS {
                    if gBitTable[i]
                        & crate::gl!((crate::save_blocks::save2()).frontier.pyramidTrainerFlags)
                            as u32
                        != 0
                    {
                        textIndex -= 1;
                    }
                }
                i = 1;
            }
            HINT_EXIT_SHORT_REMAINING_TRAINERS => {
                GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    8,
                    HINT_REMAINING_TRAINERS,
                );
            }
            HINT_EXIT_SHORT_REMAINING_ITEMS => {
                GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    8,
                    HINT_REMAINING_ITEMS,
                );
            }
            HINT_EXIT_MEDIUM_REMAINING_TRAINERS => {
                GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    16,
                    HINT_REMAINING_TRAINERS,
                );
            }
            HINT_EXIT_MEDIUM_REMAINING_ITEMS => {
                GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    16,
                    HINT_REMAINING_ITEMS,
                );
            }
            HINT_EXIT_FAR_REMAINING_TRAINERS => {
                GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    24,
                    HINT_REMAINING_TRAINERS,
                );
            }
            HINT_EXIT_FAR_REMAINING_ITEMS => {
                GetPostBattleDirectionHintTextIndex(
                    crate::global::Loan::of(&mut hintType),
                    24,
                    HINT_REMAINING_ITEMS,
                );
            }
            _ => {}
        }
    }
    ShowFieldMessage(unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*(*sPostBattleTexts[textGroup].at(hintType)).at(textIndex)).rom()
    });
}
pub(crate) fn UpdatePyramidWinStreak() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    if crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]) < 999 {
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode] += 1);
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
        > crate::gl!((crate::save_blocks::save2()).frontier.pyramidRecordStreaks[lvlMode])
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidRecordStreaks[lvlMode] =
                crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
        );
    }
}
pub(crate) fn GetCurrentBattlePyramidLocation() {
    gSpecialVar_Result.set(CurrentBattlePyramidLocation() as u16);
}
pub(crate) fn UpdatePyramidLightRadius() {
    match crate::ffi::gSpecialVar_0x8006.get() {
        PYRAMID_LIGHT_SET_RADIUS => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidLightRadius =
                    gSpecialVar_0x8005.get() as u8
            );
        }
        PYRAMID_LIGHT_INCR_RADIUS => match crate::ffi::gSpecialVar_Result.get() {
            0 => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    if crate::gl!((crate::save_blocks::save2()).frontier.pyramidLightRadius) >= 120
                    {
                        crate::gl!((crate::save_blocks::save2()).frontier.pyramidLightRadius = 120);
                    } else {
                        PlaySE(crate::ffi::gSpecialVar_0x8007.get());
                    }
                    gSpecialVar_Result.set(gSpecialVar_Result.get() + (1));
                }
            }
            1 => {
                if gSpecialVar_0x8005.get() != 0 {
                    gSpecialVar_0x8005.set(gSpecialVar_0x8005.get() - (1));
                    crate::gl!((crate::save_blocks::save2()).frontier.pyramidLightRadius += 1);
                    if crate::gl!((crate::save_blocks::save2()).frontier.pyramidLightRadius) > 120 {
                        crate::gl!((crate::save_blocks::save2()).frontier.pyramidLightRadius = 120);
                        gSpecialVar_Result.set(gSpecialVar_Result.get() + (1));
                    }
                    WriteBattlePyramidViewScanlineEffectBuffer();
                } else {
                    gSpecialVar_Result.set(2);
                }
            }
            _ => {}
        },
        _ => {}
    }
}
pub(crate) fn ClearPyramidPartyHeldItems() {
    let mut j: i32 = 0;
    let mut item: u16 = 0;
    for i in 0..PARTY_SIZE {
        j = 0;
        while j
            < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
                3
            } else {
                if 4 >= 2 { 4 } else { 2 }
            })
        {
            if crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[j]) != 0
                && crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[j]) as i32
                    - 1
                    == i
            {
                SetMonData(
                    crate::gl!(&gPlayerParty[i]),
                    MON_DATA_HELD_ITEM,
                    crate::global::Loan::of(&mut item).cast(),
                );
            }
            j += 1;
        }
    }
}
pub(crate) fn SetPyramidFloorPalette() {
    CreateTask(Some(Task_SetPyramidFloorPalette), 0);
}
pub(crate) fn Task_SetPyramidFloorPalette(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) != 0 {
        CpuSet(
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u16, 16>, 0>, _>(
                    &crate::data::graphics::gBattlePyramidFloor_Pal,
                ))[crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)],
            )
            .cast(),
            crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[96])).cast(),
            16,
        );
        DestroyTask(taskId);
    }
}
pub(crate) fn BattlePyramidStartMenu() {
    ShowBattlePyramidStartMenu();
}
pub(crate) fn RestorePyramidPlayerParty() {
    let mut l: i32 = 0;
    let mut i: i32 = 0;
    while i < FRONTIER_PARTY_SIZE {
        let partyIndex: i32 =
            crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) as i32 - 1;
        for j in 0..FRONTIER_PARTY_SIZE {
            if GetMonData3(
                crate::gl!(&(crate::save_blocks::save1()).playerParty[partyIndex]),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) == GetMonData3(
                crate::gl!(&gPlayerParty[j]),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) {
                for k in 0..MAX_MON_MOVES {
                    l = 0;
                    while l < MAX_MON_MOVES {
                        if GetMonData3(
                            crate::gl!(&(crate::save_blocks::save1()).playerParty[partyIndex]),
                            MON_DATA_MOVE1 + l,
                            crate::global::Link::NULL,
                        ) == GetMonData3(
                            crate::gl!(&gPlayerParty[j]),
                            MON_DATA_MOVE1 + k,
                            crate::global::Link::NULL,
                        ) {
                            break;
                        }
                        l += 1;
                    }
                    if l == MAX_MON_MOVES {
                        SetMonMoveSlot(crate::gl!(&gPlayerParty[j]), MOVE_SKETCH, k as u8);
                    }
                }
                crate::gl!(
                    (crate::save_blocks::save1()).playerParty[partyIndex] =
                        crate::gl!(gPlayerParty[j])
                );
                crate::gl!(gSelectedOrderFromParty[j] = partyIndex as u8 + 1);
                break;
            }
        }
        i += 1;
    }
    for i in 0..FRONTIER_PARTY_SIZE {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.selectedPartyMons[i] =
                crate::gl!(gSelectedOrderFromParty[i]) as u16
        );
    }
}
fn GetPostBattleDirectionHintTextIndex(
    mut hintType: crate::global::Loan<'_, i32>,
    minDistanceForExitHint: u8,
    defaultHintType: u8,
) -> u8 {
    let mut x: i32 = 0;
    let mut textIndex: u8 = 0;
    let mut map: crate::global::Loan<'_, u16> = crate::gl!(gBackupMapLayout.map);
    map = map.at(crate::gl!(gBackupMapLayout.width) * MAP_OFFSET + MAP_OFFSET);
    let mut y: i32 = 0;
    while y < 32 {
        x = 0;
        while x < 32 {
            if *map.at(x) as i32 & MAPGRID_METATILE_ID_MASK == METATILE_BattlePyramid_Exit {
                x -= ({
                    let gl_s0 = crate::gl!(gSelectedObjectEvent);
                    crate::gl!(gObjectEvents[gl_s0].initialCoords.x)
                }) as i32
                    - MAP_OFFSET;
                y -= ({
                    let gl_s0 = crate::gl!(gSelectedObjectEvent);
                    crate::gl!(gObjectEvents[gl_s0].initialCoords.y)
                }) as i32
                    - MAP_OFFSET;
                if x >= minDistanceForExitHint as i32
                    || x <= -(minDistanceForExitHint as i32)
                    || y >= minDistanceForExitHint as i32
                    || y <= -(minDistanceForExitHint as i32)
                    || defaultHintType == HINT_EXIT_DIRECTION
                {
                    if x > 0 && y > 0 {
                        if x >= y {
                            textIndex = 2;
                        } else {
                            textIndex = 3;
                        }
                    } else if x < 0 && y < 0 {
                        if x > y {
                            textIndex = 0;
                        } else {
                            textIndex = 1;
                        }
                    } else if x == 0 {
                        if y > 0 {
                            textIndex = 3;
                        } else {
                            textIndex = 0;
                        }
                    } else if y == 0 {
                        if x > 0 {
                            textIndex = 2;
                        } else {
                            textIndex = 1;
                        }
                    } else if x < 0 {
                        if x + y > 0 {
                            textIndex = 3;
                        } else {
                            textIndex = 1;
                        }
                    } else {
                        if x + y >= 0 {
                            textIndex = 2;
                        } else {
                            textIndex = 0;
                        }
                    }
                    *hintType = HINT_EXIT_DIRECTION as i32;
                } else {
                    *hintType = defaultHintType as i32;
                }
                return textIndex;
            }
            x += 1;
        }
        map = map.at(47);
        y += 1;
    }
    textIndex
}
pub fn LocalIdToPyramidTrainerId(localId: u8) -> u16 {
    crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[localId as i32 - 1])
}
pub fn GetBattlePyramidTrainerFlag(eventId: u8) -> u8 {
    crate::gl!((crate::save_blocks::save2()).frontier.pyramidTrainerFlags)
        & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))
            [crate::gl!(gObjectEvents[eventId].localId) as i32 - 1] as u8
}
pub fn MarkApproachingPyramidTrainersAsBattled() {
    MarkPyramidTrainerAsBattled(gTrainerBattleOpponent_A.get());
    if gBattleTypeFlags.get() & BATTLE_TYPE_TWO_OPPONENTS != 0 {
        crate::gl!(gSelectedObjectEvent = GetChosenApproachingTrainerObjectEventId(1));
        MarkPyramidTrainerAsBattled(gTrainerBattleOpponent_B.get());
    }
}
fn MarkPyramidTrainerAsBattled(trainerId: u16) {
    for i in 0..MAX_PYRAMID_TRAINERS {
        if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == trainerId {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidTrainerFlags |= gBitTable[i] as u8
            );
        }
    }
    ({
        let gl_s0 = crate::gl!(gSelectedObjectEvent);
        crate::gl!(gObjectEvents[gl_s0].movementType = MOVEMENT_TYPE_WANDER_AROUND)
    });
    crate::gl!(
        (crate::save_blocks::save1()).objectEventTemplates
            [gSpecialVar_LastTalked.get() as i32 - 1]
            .movementType = MOVEMENT_TYPE_WANDER_AROUND
    );
    ({
        let gl_s0 = crate::gl!(gSelectedObjectEvent);
        let gl_s1 = crate::gl!(gSelectedObjectEvent);
        crate::gl!(
            gObjectEvents[gl_s0].initialCoords.x = crate::gl!(gObjectEvents[gl_s1].currentCoords.x)
        )
    });
    ({
        let gl_s0 = crate::gl!(gSelectedObjectEvent);
        let gl_s1 = crate::gl!(gSelectedObjectEvent);
        crate::gl!(
            gObjectEvents[gl_s0].initialCoords.y = crate::gl!(gObjectEvents[gl_s1].currentCoords.y)
        )
    });
}
pub fn GenerateBattlePyramidWildMon() {
    let mut name: CArray<u8, 11> = zeroed();
    let mut i: i32 = 0;
    let mut wildMons: crate::global::Loan<'_, PyramidWildMon> = crate::global::Link::NULL;
    let mut lvl: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let mut round: u16 =
        (crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvl]) as i32 / 7 % 20)
            as u16;
    if round >= TOTAL_PYRAMID_ROUNDS {
        round = 19;
    }
    if lvl != FRONTIER_LVL_50 as u32 {
        wildMons = sOpenLevelWildMonPointers[round];
    } else {
        wildMons = sLevel50WildMonPointers[round];
    }
    let mut id: u32 = GetMonData3(
        crate::gl!(&gEnemyParty[0]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) - 1;
    SetMonData(crate::gl!(&gEnemyParty[0]), MON_DATA_SPECIES, {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((&raw mut (*wildMons.at(id)).species as *mut c_void).cast())
        }
    });
    GetSpeciesName(
        crate::global::Loan::items(&mut name),
        (*wildMons.at(id)).species,
    );
    SetMonData(
        crate::gl!(&gEnemyParty[0]),
        MON_DATA_NICKNAME,
        crate::global::Loan::of(&mut name).cast(),
    );
    if lvl != FRONTIER_LVL_50 as u32 {
        lvl = SetFacilityPtrsGetLevel() as u32;
        lvl -= (*wildMons.at(id)).lvl as u32;
        lvl = lvl - 5 + (Random() as i32 % 11) as u32;
    } else {
        lvl = (*wildMons.at(id)).lvl as u32 - 5 + (Random() as i32 % 11) as u32;
    }
    SetMonData(crate::gl!(&gEnemyParty[0]), MON_DATA_EXP, {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((&raw const (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
                    &crate::data::pokemon::gExperienceTables,
                ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[(*wildMons.at(id)).species]
                    .growthRate][lvl])
                    .cast_mut() as *mut c_void)
                    .cast(),
            )
        }
    });
    match (*wildMons.at(id)).abilityNum {
        0 | 1 => {
            SetMonData(crate::gl!(&gEnemyParty[0]), MON_DATA_ABILITY_NUM, {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (&raw mut (*wildMons.at(id)).abilityNum as *mut c_void).cast(),
                    )
                }
            });
        }
        _ => {
            if (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [(*wildMons.at(id)).species]
                .abilities[1]
                != 0
            {
                i = (GetMonData3(
                    crate::gl!(&gEnemyParty[0]),
                    MON_DATA_PERSONALITY,
                    crate::global::Link::NULL,
                ) % 2) as i32;
                SetMonData(
                    crate::gl!(&gEnemyParty[0]),
                    MON_DATA_ABILITY_NUM,
                    crate::global::Loan::of(&mut i).cast(),
                );
            } else {
                i = 0;
                SetMonData(
                    crate::gl!(&gEnemyParty[0]),
                    MON_DATA_ABILITY_NUM,
                    crate::global::Loan::of(&mut i).cast(),
                );
            }
        }
    }
    i = 0;
    while i < MAX_MON_MOVES {
        SetMonMoveSlot(
            crate::gl!(&gEnemyParty[0]),
            (*wildMons.at(id)).moves[i],
            i as u8,
        );
        i += 1;
    }
    if crate::gl!(
        (crate::save_blocks::save2()).frontier.pyramidWinStreaks
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())]
    ) >= 140
    {
        id = (Random() as i32 % 17) as u32 + 15;
        i = 0;
        while i < NUM_STATS {
            SetMonData(
                crate::gl!(&gEnemyParty[0]),
                MON_DATA_HP_IV + i,
                crate::global::Loan::of(&mut id).cast(),
            );
            i += 1;
        }
    }
    CalculateMonStats(crate::gl!(&gEnemyParty[0]));
}
pub fn GetPyramidRunMultiplier() -> u8 {
    let id: u8 = GetPyramidFloorTemplateId();
    sPyramidFloorTemplates[id].runMultiplier
}
#[unsafe(no_mangle)]
pub fn CurrentBattlePyramidLocation() -> u8 {
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR {
        return PYRAMID_LOCATION_FLOOR;
    } else if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_TOP {
        return PYRAMID_LOCATION_TOP;
    } else {
        return PYRAMID_LOCATION_NONE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn InBattlePyramid_() -> u8 {
    (crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR
        || crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_TOP)
        as u8
}
pub fn PausePyramidChallenge() {
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        RestorePyramidPlayerParty();
        crate::gl!(
            (crate::save_blocks::save2()).frontier.challengeStatus = CHALLENGE_STATUS_PAUSED
        );
        VarSet(VAR_TEMP_PLAYING_PYRAMID_MUSIC, 0);
        LoadPlayerParty();
    }
}
pub fn SoftResetInBattlePyramid() {
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        DoSoftReset();
    }
}
pub fn CopyPyramidTrainerSpeechBefore(trainerId: u16) {
    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
        &(gFacilityTrainers.link().at(trainerId).r()).speechBefore[0]
    )));
}
pub fn CopyPyramidTrainerWinSpeech(trainerId: u16) {
    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
        &(gFacilityTrainers.link().at(trainerId).r()).speechWin[0]
    )));
}
pub fn CopyPyramidTrainerLoseSpeech(trainerId: u16) {
    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
        &(gFacilityTrainers.link().at(trainerId).r()).speechLose[0]
    )));
}
pub fn GetTrainerEncounterMusicIdInBattlePyramid(trainerId: u16) -> u8 {
    for i in 0..54i32 {
        if sTrainerClassEncounterMusic[i].trainerClass
            == (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToTrainerClass,
            ))[(*gFacilityTrainers.link().at(trainerId)).facilityClass]
        {
            return sTrainerClassEncounterMusic[i].trainerEncounterMusic;
        }
    }
    TRAINER_ENCOUNTER_MUSIC_MALE
}
fn BattlePyramidRetireChallenge() {
    ScriptContext_SetupScript(crate::label!(BattlePyramid_Retire));
}
fn GetUniqueTrainerId(objectEventId: u8) -> u16 {
    let mut i: i32 = 0;
    let mut trainerId: u16 = 0;
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let challengeNum: u32 =
        (crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]) as i32 / 7)
            as u32;
    let floor: u32 =
        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as u32;
    if floor == FRONTIER_STAGES_PER_CHALLENGE as u32 {
        loop {
            trainerId = GetRandomScaledFrontierTrainerId(challengeNum as u8 + 1, floor as u8);
            i = 0;
            while i < objectEventId as i32 {
                if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == trainerId {
                    break;
                }
                i += 1;
            }
            if i == objectEventId as i32 {
                break;
            }
        }
    } else {
        loop {
            trainerId = GetRandomScaledFrontierTrainerId(challengeNum as u8, floor as u8);
            i = 0;
            while i < objectEventId as i32 {
                if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == trainerId {
                    break;
                }
                i += 1;
            }
            if i == objectEventId as i32 {
                break;
            }
        }
    }
    trainerId
}
pub fn GenerateBattlePyramidFloorLayout(
    backupMapData: crate::global::Link<u16>,
    setPlayerPosition: u8,
) {
    let mut y: i32 = 0;
    let mut x: i32 = 0;
    let mut entranceSquareId: u8 = 0;
    let mut exitSquareId: u8 = 0;
    let floorLayoutOffsets: crate::global::Loan<'_, u8> =
        crate::global::Link::<u8>::alloc_zeroed(NUM_PYRAMID_FLOOR_SQUARES);
    GetPyramidFloorLayoutOffsets(floorLayoutOffsets);
    GetPyramidEntranceAndExitSquareIds(
        crate::global::Loan::of(&mut entranceSquareId),
        crate::global::Loan::of(&mut exitSquareId),
    );
    for i in 0..(NUM_PYRAMID_FLOOR_SQUARES as i32) {
        let mut map: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
        let mapLayout: &crate::global::Global<MapLayout> = (*crate::label!(gMapLayouts)
            .cast::<CArray<crate::global::Link<MapLayout>, 0>>())
            [*floorLayoutOffsets.at(i) as i32 + LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR as i32]
            .r();
        let mut layoutMap: crate::global::Loan<'_, u16> = crate::gl!(mapLayout.map);
        crate::gl!(gBackupMapLayout.map = backupMapData);
        crate::gl!(
            gBackupMapLayout.width =
                crate::gl!(mapLayout.width) * PYRAMID_FLOOR_SQUARES_WIDE + MAP_OFFSET_W
        );
        crate::gl!(
            gBackupMapLayout.height =
                crate::gl!(mapLayout.height) * PYRAMID_FLOOR_SQUARES_HIGH + MAP_OFFSET_H
        );
        map = crate::gl!(gBackupMapLayout.map);
        map = map.at(crate::gl!(gBackupMapLayout.width)
            * (MAP_OFFSET + i / 4 * crate::gl!(mapLayout.height))
            + MAP_OFFSET
            + i % 4 * crate::gl!(mapLayout.width));
        y = 0;
        while y < crate::gl!(mapLayout.height) {
            x = 0;
            while x < crate::gl!(mapLayout.width) {
                if *layoutMap.at(x) as i32 & MAPGRID_METATILE_ID_MASK != METATILE_BattlePyramid_Exit
                {
                    *map.at(x) = *layoutMap.at(x);
                } else if i != exitSquareId as i32 {
                    if i == entranceSquareId as i32 && setPlayerPosition == FALSE {
                        crate::gl!(
                            (crate::save_blocks::save1()).pos.x =
                                crate::gl!(mapLayout.width) as i16 * (i % 4) as i16 + x as i16
                        );
                        crate::gl!(
                            (crate::save_blocks::save1()).pos.y =
                                crate::gl!(mapLayout.height) as i16 * (i / 4) as i16 + y as i16
                        );
                    }
                    *map.at(x) = *layoutMap.at(x) & 64512 | METATILE_BattlePyramid_Floor;
                } else {
                    *map.at(x) = *layoutMap.at(x);
                }
                x += 1;
            }
            map = map.at(MAP_OFFSET_W + crate::gl!(mapLayout.width) * PYRAMID_FLOOR_SQUARES_WIDE);
            layoutMap = layoutMap.at(crate::gl!(mapLayout.width));
            y += 1;
        }
    }
    RunOnLoadMapScript();
    Free(floorLayoutOffsets.cast());
}
pub fn LoadBattlePyramidObjectEventTemplates() {
    let mut entranceSquareId: u8 = 0;
    let mut exitSquareId: u8 = 0;
    for i in 0..MAX_PYRAMID_TRAINERS {
        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i] = 0xFFFF);
    }
    let id: u8 = GetPyramidFloorTemplateId();
    GetPyramidEntranceAndExitSquareIds(
        crate::global::Loan::of(&mut entranceSquareId),
        crate::global::Loan::of(&mut exitSquareId),
    );
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).objectEventTemplates[0]
                ))
                .cast(),
                0x5000180,
            );
        }
    }
    for i in 0..2i32 {
        let mut objectPositionsType: u8 = 0;
        if i == OBJ_TRAINERS as i32 {
            objectPositionsType = sPyramidFloorTemplates[id].trainerPositions;
        } else {
            objectPositionsType = sPyramidFloorTemplates[id].itemPositions;
        }
        match objectPositionsType {
            OBJ_POSITIONS_UNIFORM => {
                SetPyramidObjectPositionsUniformly(i as u8);
            }
            OBJ_POSITIONS_IN_AND_NEAR_ENTRANCE => {
                if SetPyramidObjectPositionsInAndNearSquare(i as u8, entranceSquareId) != 0 {
                    SetPyramidObjectPositionsUniformly(i as u8);
                }
            }
            OBJ_POSITIONS_IN_AND_NEAR_EXIT => {
                if SetPyramidObjectPositionsInAndNearSquare(i as u8, exitSquareId) != 0 {
                    SetPyramidObjectPositionsUniformly(i as u8);
                }
            }
            OBJ_POSITIONS_NEAR_ENTRANCE => {
                if SetPyramidObjectPositionsNearSquare(i as u8, entranceSquareId) != 0 {
                    SetPyramidObjectPositionsUniformly(i as u8);
                }
            }
            OBJ_POSITIONS_NEAR_EXIT
                if SetPyramidObjectPositionsNearSquare(i as u8, exitSquareId) != 0 =>
            {
                SetPyramidObjectPositionsUniformly(i as u8);
            }
            _ => {}
        }
    }
}
pub fn LoadBattlePyramidFloorObjectEventScripts() {
    let events: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).objectEventTemplates[0]
    ));
    for i in 0..OBJECT_EVENT_TEMPLATES_COUNT {
        if (*events.at(i)).graphicsId != OBJ_EVENT_GFX_ITEM_BALL {
            (*events.at(i)).script = crate::label!(BattlePyramid_TrainerBattle).link();
        } else {
            (*events.at(i)).script = crate::label!(BattlePyramid_FindItemBall).link();
        }
    }
}
fn GetPyramidEntranceAndExitSquareIds(
    mut entranceSquareId: crate::global::Loan<'_, u8>,
    mut exitSquareId: crate::global::Loan<'_, u8>,
) {
    *entranceSquareId =
        (crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[3]) as i32 % 16) as u8;
    *exitSquareId =
        (crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[0]) as i32 % 16) as u8;
    if *entranceSquareId == *exitSquareId {
        *entranceSquareId = ((crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[3])
            as i32
            + 1)
            % 16) as u8;
        *exitSquareId = ((crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[0])
            as i32
            + NUM_PYRAMID_FLOOR_SQUARES as i32
            - 1)
            % 16) as u8;
    }
}
fn SetPyramidObjectPositionsUniformly(objType: u8) {
    let mut numObjects: i32 = 0;
    let mut objectStartIndex: i32 = 0;
    let mut bits: u32 = 0;
    let id: u8 = GetPyramidFloorTemplateId();
    let floorLayoutOffsets: crate::global::Loan<'_, u8> =
        crate::global::Link::<u8>::alloc_zeroed(NUM_PYRAMID_FLOOR_SQUARES);
    GetPyramidFloorLayoutOffsets(floorLayoutOffsets);
    let mut squareId: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[2]) as i32 % 16;
    if objType == OBJ_TRAINERS {
        numObjects = sPyramidFloorTemplates[id].numTrainers as i32;
        objectStartIndex = 0;
    } else {
        numObjects = sPyramidFloorTemplates[id].numItems as i32;
        objectStartIndex = sPyramidFloorTemplates[id].numTrainers as i32;
    }
    for i in 0..numObjects {
        loop {
            loop {
                if bits & 1 != 0 {
                    if gBitTable[squareId]
                        & crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[3])
                            as u32
                        == 0
                    {
                        bits |= 2;
                    }
                } else {
                    if gBitTable[squareId]
                        & crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[3])
                            as u32
                        != 0
                    {
                        bits |= 2;
                    }
                }
                if ({
                    squareId += 1;
                    squareId
                }) >= NUM_PYRAMID_FLOOR_SQUARES as i32
                {
                    squareId = 0;
                }
                if squareId
                    == crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[2]) as i32
                        % 16
                {
                    if bits & 1 != 0 {
                        bits |= 6;
                    } else {
                        bits |= 1;
                    }
                }
                if bits & 2 != 0 {
                    break;
                }
            }
            if !(bits & 4 == 0
                && TrySetPyramidObjectEventPositionInSquare(
                    objType,
                    floorLayoutOffsets,
                    squareId as u8,
                    objectStartIndex as u8 + i as u8,
                ) != 0)
            {
                break;
            }
        }
        bits &= 1;
    }
    Free(floorLayoutOffsets.cast());
}
fn SetPyramidObjectPositionsInAndNearSquare(objType: u8, squareId: u8) -> u8 {
    let mut objectStartIndex: i32 = 0;
    let mut borderedIndex: i32 = 0;
    let mut r7: i32 = 0;
    let mut numPlacedObjects: i32 = 0;
    let mut numObjects: i32 = 0;
    let id: u8 = GetPyramidFloorTemplateId();
    let floorLayoutOffsets: crate::global::Loan<'_, u8> =
        crate::global::Link::<u8>::alloc_zeroed(NUM_PYRAMID_FLOOR_SQUARES);
    GetPyramidFloorLayoutOffsets(floorLayoutOffsets);
    if objType == OBJ_TRAINERS {
        numObjects = sPyramidFloorTemplates[id].numTrainers as i32;
        objectStartIndex = 0;
    } else {
        numObjects = sPyramidFloorTemplates[id].numItems as i32;
        objectStartIndex = sPyramidFloorTemplates[id].numTrainers as i32;
    }
    for i in 0..numObjects {
        if r7 == 0 {
            if TrySetPyramidObjectEventPositionInSquare(
                objType,
                floorLayoutOffsets,
                squareId,
                objectStartIndex as u8 + i as u8,
            ) != 0
            {
                r7 = 1;
            } else {
                numPlacedObjects += 1;
            }
        }
        if r7 & 1 != 0 {
            if TrySetPyramidObjectEventPositionInSquare(
                objType,
                floorLayoutOffsets,
                sBorderedSquareIds[squareId][borderedIndex],
                objectStartIndex as u8 + i as u8,
            ) != 0
            {
                loop {
                    borderedIndex += 1;
                    if sBorderedSquareIds[squareId][borderedIndex] == 0xFF || borderedIndex >= 4 {
                        borderedIndex = 0;
                    }
                    r7 += 2;
                    if !(r7 >> 1 != 4
                        && TrySetPyramidObjectEventPositionInSquare(
                            objType,
                            floorLayoutOffsets,
                            sBorderedSquareIds[squareId][borderedIndex],
                            objectStartIndex as u8 + i as u8,
                        ) != 0)
                    {
                        break;
                    }
                }
                numPlacedObjects += 1;
            } else {
                borderedIndex += 1;
                if sBorderedSquareIds[squareId][borderedIndex] == 0xFF || borderedIndex >= 4 {
                    borderedIndex = 0;
                }
                numPlacedObjects += 1;
            }
        }
        if r7 >> 1 == 4 {
            break;
        }
        r7 &= 1;
    }
    (numObjects / 2 > numPlacedObjects) as u8
}
fn SetPyramidObjectPositionsNearSquare(objType: u8, squareId: u8) -> u8 {
    let mut objectStartIndex: i32 = 0;
    let mut borderOffset: i32 = 0;
    let mut numPlacedObjects: i32 = 0;
    let mut r8: i32 = 0;
    let mut numObjects: i32 = 0;
    let id: u8 = GetPyramidFloorTemplateId();
    let floorLayoutOffsets: crate::global::Loan<'_, u8> =
        crate::global::Link::<u8>::alloc_zeroed(NUM_PYRAMID_FLOOR_SQUARES);
    GetPyramidFloorLayoutOffsets(floorLayoutOffsets);
    if objType == OBJ_TRAINERS {
        numObjects = sPyramidFloorTemplates[id].numTrainers as i32;
        objectStartIndex = 0;
    } else {
        numObjects = sPyramidFloorTemplates[id].numItems as i32;
        objectStartIndex = sPyramidFloorTemplates[id].numTrainers as i32;
    }
    for i in 0..numObjects {
        if TrySetPyramidObjectEventPositionInSquare(
            objType,
            floorLayoutOffsets,
            sBorderedSquareIds[squareId][borderOffset],
            objectStartIndex as u8 + i as u8,
        ) != 0
        {
            loop {
                borderOffset += 1;
                if sBorderedSquareIds[squareId][borderOffset] == 0xFF || borderOffset >= 4 {
                    borderOffset = 0;
                }
                r8 += 1;
                if !(r8 != 4
                    && TrySetPyramidObjectEventPositionInSquare(
                        objType,
                        floorLayoutOffsets,
                        sBorderedSquareIds[squareId][borderOffset],
                        objectStartIndex as u8 + i as u8,
                    ) != 0)
                {
                    break;
                }
            }
            numPlacedObjects += 1;
        } else {
            borderOffset += 1;
            if sBorderedSquareIds[squareId][borderOffset] == 0xFF || borderOffset >= 4 {
                borderOffset = 0;
            }
            numPlacedObjects += 1;
        }
        if r8 == 4 {
            break;
        }
    }
    (numObjects / 2 > numPlacedObjects) as u8
}
fn TrySetPyramidObjectEventPositionInSquare(
    objType: u8,
    floorLayoutOffsets: crate::global::Loan<'_, u8>,
    squareId: u8,
    objectEventId: u8,
) -> u8 {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    if crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[0]) as i32 & 1 != 0 {
        y = 7;
        while y > -1 {
            x = 7;
            while x > -1 {
                if TrySetPyramidObjectEventPositionAtCoords(
                    objType,
                    x as u8,
                    y as u8,
                    floorLayoutOffsets,
                    squareId,
                    objectEventId,
                ) == 0
                {
                    return FALSE;
                }
                x -= 1;
            }
            y -= 1;
        }
    } else {
        for y in 0..8i32 {
            for x in 0..8i32 {
                if TrySetPyramidObjectEventPositionAtCoords(
                    objType,
                    x as u8,
                    y as u8,
                    floorLayoutOffsets,
                    squareId,
                    objectEventId,
                ) == 0
                {
                    return FALSE;
                }
            }
        }
    }
    TRUE
}
fn TrySetPyramidObjectEventPositionAtCoords(
    objType: u8,
    x: u8,
    y: u8,
    floorLayoutOffsets: crate::global::Loan<'_, u8>,
    squareId: u8,
    objectEventId: u8,
) -> u8 {
    let mut j: i32 = 0;
    let floorEvents: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).objectEventTemplates[0]),
    );
    let mapHeader: &crate::global::Global<MapHeader> =
        (Overworld_GetMapHeaderByGroupAndId(25, *floorLayoutOffsets.at(squareId) as u16 + 44)).r();
    let mut i: i32 = 0;
    while i < crate::gl!((crate::gl!(mapHeader.events).r()).objectEventCount) as i32 {
        'l1: {
            if crate::gl!(
                (crate::gl!((crate::gl!(mapHeader.events).r()).objectEvents)
                    .at(i)
                    .r())
                .x
            ) != x as i16
                || crate::gl!(
                    (crate::gl!((crate::gl!(mapHeader.events).r()).objectEvents)
                        .at(i)
                        .r())
                    .y
                ) != y as i16
            {
                break 'l1;
            }
            if (objType != OBJ_TRAINERS
                || crate::gl!(
                    (crate::gl!((crate::gl!(mapHeader.events).r()).objectEvents)
                        .at(i)
                        .r())
                    .graphicsId
                ) == OBJ_EVENT_GFX_ITEM_BALL)
                && (objType != OBJ_ITEMS
                    || crate::gl!(
                        (crate::gl!((crate::gl!(mapHeader.events).r()).objectEvents)
                            .at(i)
                            .r())
                        .graphicsId
                    ) != OBJ_EVENT_GFX_ITEM_BALL)
            {
                break 'l1;
            }
            j = 0;
            while j < objectEventId as i32 {
                if (*floorEvents.at(j)).x as i32 == x as i32 + squareId as i32 % 4 * 8
                    && (*floorEvents.at(j)).y as i32 == y as i32 + squareId as i32 / 4 * 8
                {
                    break;
                }
                j += 1;
            }
            if j == objectEventId as i32 {
                *floorEvents.at(objectEventId) =
                    *crate::gl!((crate::gl!(mapHeader.events).r()).objectEvents).at(i);
                (*floorEvents.at(objectEventId)).x += (squareId as i32 % 4) as i16 * 8;
                (*floorEvents.at(objectEventId)).y += (squareId as i32 / 4) as i16 * 8;
                (*floorEvents.at(objectEventId)).localId = objectEventId + 1;
                if (*floorEvents.at(objectEventId)).graphicsId != OBJ_EVENT_GFX_ITEM_BALL {
                    i = GetUniqueTrainerId(objectEventId) as i32;
                    (*floorEvents.at(objectEventId)).graphicsId =
                        GetBattleFacilityTrainerGfxId(i as u16);
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.trainerIds[objectEventId] = i as u16
                    );
                }
                return FALSE;
            }
        }
        i += 1;
    }
    TRUE
}
fn GetPyramidFloorLayoutOffsets(layoutOffsets: crate::global::Loan<'_, u8>) {
    let mut rand: i32 = crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[0]) as i32
        | (crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[1]) as i32) << 16;
    let id: u8 = GetPyramidFloorTemplateId();
    for i in 0..(NUM_PYRAMID_FLOOR_SQUARES as i32) {
        *layoutOffsets.at(i) =
            sPyramidFloorTemplates[id].layoutOffsets[if 0 != 0 { rand % 8 } else { rand & 7 }];
        rand >>= 3;
        if i == 7 {
            rand = crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[2]) as i32
                | (crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[3]) as i32)
                    << 16;
            rand >>= 8;
        }
    }
}
fn GetPyramidFloorTemplateId() -> u8 {
    let rand: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidRandoms[3]) as i32 % 100;
    let floor: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32;
    for i in (sFloorTemplateOffsets[floor] as i32)..34 {
        if rand < sPyramidFloorTemplateOptions[i][0] as i32 {
            return sPyramidFloorTemplateOptions[i][1];
        }
    }
    0
}
pub fn GetNumBattlePyramidObjectEvents() -> u8 {
    let events: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).objectEventTemplates[0]
    ));
    let mut i: u8 = 0;
    while i < OBJECT_EVENTS_COUNT {
        if (*events.at(i)).localId == LOCALID_NONE {
            break;
        }
        i += 1;
    }
    i
}
fn InitPyramidBagItems(lvlMode: u8) {
    for i in 0..(PYRAMID_BAG_ITEMS_COUNT as i32) {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidBag.itemId[lvlMode][i] = ITEM_NONE
        );
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidBag.quantity[lvlMode][i] =
                ITEM_NONE as u8
        );
    }
    AddPyramidBagItem(ITEM_HYPER_POTION, 1);
    AddPyramidBagItem(ITEM_ETHER, 1);
}
pub fn GetBattlePyramidPickupItemId() -> u16 {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let mut round: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]) as i32 / 7;
    if round >= TOTAL_PYRAMID_ROUNDS as i32 {
        round = 19;
    }
    let rand: i32 = Random() as i32 % 100;
    let mut i: u32 = 0;
    while i < 10 {
        if sPickupPercentages[i] as i32 > rand {
            break;
        }
        i += 1;
    }
    if i >= PICKUP_ITEMS_PER_ROUND {
        i = 9;
    }
    if lvlMode != FRONTIER_LVL_50 as u32 {
        return sPickupItemsLvlOpen[round][i];
    } else {
        return sPickupItemsLvl50[round][i];
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
