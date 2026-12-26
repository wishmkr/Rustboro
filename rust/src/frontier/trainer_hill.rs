//! Translated from `src/trainer_hill.c` by tools/rustport/c2rs.py.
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
    clippy::if_same_then_else,
    clippy::type_complexity,
    dead_code,
    unused_assignments
)]

use crate::agb_main::{ClearTrainerHillVBlankCounter, SetTrainerHillVBlankCounter};
use crate::battle_main::{gBattleOutcome, gBattleTypeFlags};
use crate::battle_setup::{gTrainerBattleOpponent_A, gTrainerBattleOpponent_B};
use crate::battle_tower::{
    FacilityClassToGraphicsId, FrontierSpeechToString, GetHighestLevelInPlayerParty,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ereader_helpers::ReadTrainerHillAndValidate;
use crate::event_data::{FlagGet, VarGet};
use crate::ffi::{RomBytes, gSpecialVar_Result};
use crate::field_message_box::ShowFieldMessageFromBuffer;
use crate::field_player_avatar::gObjectEvents;
use crate::fieldmap::{InitMapFromSavedGame, gBackupMapLayout, gMapHeader};
use crate::international_string_util::{GetStringCenterAlignXOffset, GetStringRightAlignXOffset};
use crate::item::{AddBagItem, CopyItemName};
use crate::load_save::gSaveBlock1Ptr;
use crate::menu::AddTextPrinterParameterized3;
use crate::overworld::Overworld_GetMapHeaderByGroupAndId;
use crate::palette::LoadPalette;
use crate::pokemon::{
    CalculateMonStats, CreateBattleTowerMon, GetMonData3, SetMonData, ZeroEnemyPartyMons,
    gEnemyParty,
};
use crate::script::RunOnLoadMapScript;
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::gBitTable;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
// Data tables (translate with cdata.py): sChallenge_JPDefault sFloors_JPDefault sChallenge_Normal sFloors_Normal sChallenge_Variety sFloors_Variety sChallenge_Unique sFloors_Unique sChallenge_Expert sFloors_Expert sTrainerClassesAndMusic sPrizeListRareCandy1 sPrizeListLuxuryBall1 sPrizeListMaxRevive1 sPrizeListMaxEther1 sPrizeListElixir1 sPrizeListRoar sPrizeListSludgeBomb sPrizeListToxic sPrizeListSunnyDay sPrizeListEarthQuake sPrizeListRareCandy2 sPrizeListLuxuryBall2 sPrizeListMaxRevive2 sPrizeListMaxEther2 sPrizeListElixir2 sPrizeListBrickBreak sPrizeListTorment sPrizeListSkillSwap sPrizeListGigaDrain sPrizeListAttract sPrizeLists1 sPrizeLists2 sPrizeListSets sEReader_Pal sRecordWinColors sChallengeData sFloorStrings sHillFunctions sModeStrings sTrainerObjectEventTemplate sNextFloorMapNum sTrainerPartySlots

/// `__typeof__(*((__typeof__(sHillData))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sHillData_0_t {
    pub floorId: u8,
    pub challenge: TrainerHillChallenge,
    pub floors: CArray<TrainerHillFloor, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sHillData_0_t {}

unsafe impl Sync for typeof___sHillData_0_t {}

/// `struct FloorTrainers`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FloorTrainers {
    pub name: CArray<CArray<u8, 11>, 2>,
    pub facilityClass: CArray<u8, 2>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FloorTrainers {}

unsafe impl Sync for FloorTrainers {}

/// `__typeof__(sTrainerClassesAndMusic[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sTrainerClassesAndMusic_0_t {
    pub trainerClass: u8,
    pub musicId: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sTrainerClassesAndMusic_0_t {}

unsafe impl Sync for sTrainerClassesAndMusic_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<typeof___sHillData_0_t>() == 3820);
    assert!(offset_of!(typeof___sHillData_0_t, floorId) == 0);
    assert!(offset_of!(typeof___sHillData_0_t, challenge) == 4);
    assert!(offset_of!(typeof___sHillData_0_t, floors) == 12);
    assert!(size_of::<FloorTrainers>() == 24);
    assert!(offset_of!(FloorTrainers, name) == 0);
    assert!(offset_of!(FloorTrainers, facilityClass) == 22);
    assert!(size_of::<sTrainerClassesAndMusic_0_t>() == 4);
    assert!(offset_of!(sTrainerClassesAndMusic_0_t, trainerClass) == 0);
    assert!(offset_of!(sTrainerClassesAndMusic_0_t, musicId) == 1);
};

const HILL_MAX_TIME: u32 = 0x34bbf;

/// Each mode's challenge header with its floors right behind it. `SetUpDataStruct`
/// copies both in one go, so they have to be one table.
static sChallengeData: [RomBytes<HILL_DATA_SIZE>; 4] = {
    use crate::data::trainer_hill as data;
    [
        with_floors(&data::sChallenge_Normal, &data::sFloors_Normal),
        with_floors(&data::sChallenge_Variety, &data::sFloors_Variety),
        with_floors(&data::sChallenge_Unique, &data::sFloors_Unique),
        with_floors(&data::sChallenge_Expert, &data::sFloors_Expert),
    ]
};
const HILL_DATA_SIZE: usize = size_of::<TrainerHillChallenge>()
    + NUM_TRAINER_HILL_FLOORS as usize * size_of::<TrainerHillFloor>();

const fn with_floors(header: &RomBytes<8>, floors: &RomBytes<3808>) -> RomBytes<HILL_DATA_SIZE> {
    assert!(HILL_DATA_SIZE == 8 + 3808);
    let mut all = [0; HILL_DATA_SIZE];
    let (first, rest) = all.split_at_mut(8);
    first.copy_from_slice(&header.0);
    rest.copy_from_slice(&floors.0);
    RomBytes(all)
}
static sEReader_Pal: Table<CArray<u16, 16>> = Table::of(&crate::data::trainer_hill::sEReader_Pal);
static sHillFunctions: Table<CArray<Option<fn()>, 18>> =
    Table::of(&crate::data::trainer_hill::sHillFunctions);
static sModeStrings: Table<CArray<crate::global::Link<u8>, 4>> =
    Table::of(&crate::data::trainer_hill::sModeStrings);
static sNextFloorMapNum: Table<CArray<u32, 4>> =
    Table::of(&crate::data::trainer_hill::sNextFloorMapNum);
static sPrizeListSets: Table<CArray<crate::global::Link<crate::global::Link<u16>>, 2>> =
    Table::of(&crate::data::trainer_hill::sPrizeListSets);
static sRecordWinColors: Table<CArray<u8, 3>> =
    Table::of(&crate::data::trainer_hill::sRecordWinColors);
static sTrainerClassesAndMusic: Table<CArray<sTrainerClassesAndMusic_0_t, 54>> =
    Table::of(&crate::data::trainer_hill::sTrainerClassesAndMusic);
static sTrainerObjectEventTemplate: Table<ObjectEventTemplate> =
    Table::of(&crate::data::trainer_hill::sTrainerObjectEventTemplate);
static sTrainerPartySlots: Table<CArray<CArray<u8, 3>, 2>> =
    Table::of(&crate::data::trainer_hill::sTrainerPartySlots);

pub(crate) static sHillData: crate::global::Slot<typeof___sHillData_0_t> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFloorTrainers: crate::global::Slot<FloorTrainers> = crate::global::Slot::new();
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gTrainerHillVBlankCounter: crate::global::Global<crate::global::Link<u32>> =
    crate::global::Global::new(crate::global::Link::NULL);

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
pub fn CallTrainerHillFunction() {
    SetUpDataStruct();
    sHillFunctions[crate::ffi::gSpecialVar_0x8004.get()].unwrap_or_else(|| crate::c::missing())();
    FreeDataStruct();
}
#[unsafe(no_mangle)]
pub fn ResetTrainerHillResults() {
    crate::gl!((crate::save_blocks::save2()).frontier.set_savedGame(0));
    crate::gl!((crate::save_blocks::save2()).frontier.set_unk_EF9(0));
    crate::gl!((crate::save_blocks::save1()).trainerHill.bestTime = 0);
    for i in 0..NUM_TRAINER_HILL_MODES {
        SetTimerValue(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).trainerHillTimes[i]
            )),
            HILL_MAX_TIME,
        );
    }
}
fn GetFloorId() -> u8 {
    crate::gl!(gMapHeader.mapLayoutId) as u8 - LAYOUT_TRAINER_HILL_1F as u8
}
pub fn GetTrainerHillOpponentClass(trainerId: u16) -> u8 {
    let id: u8 = trainerId as u8 - 1;
    (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gFacilityClassToTrainerClass))
        [crate::gl!((sFloorTrainers.r()).facilityClass[id])]
}
pub fn GetTrainerHillTrainerName(dst: crate::global::Loan<'_, u8>, trainerId: u16) {
    let id: u8 = trainerId as u8 - 1;
    for i in 0..11i32 {
        *dst.at(i) = crate::gl!((sFloorTrainers.r()).name[id][i]);
    }
}
pub fn GetTrainerHillTrainerFrontSpriteId(trainerId: u16) -> u8 {
    let mut facilityClass: u8 = 0;
    SetUpDataStruct();
    let id: u8 = trainerId as u8 - 1;
    facilityClass = crate::gl!(
        (sHillData.r()).floors[crate::gl!((sHillData.r()).floorId)].trainers[id].facilityClass
    );
    FreeDataStruct();
    (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gFacilityClassToPicIndex))
        [facilityClass]
}
#[unsafe(no_mangle)]
pub fn InitTrainerHillBattleStruct() {
    SetUpDataStruct();
    sFloorTrainers.alloc_zeroed(24);
    for i in 0..(HILL_TRAINERS_PER_FLOOR as i32) {
        for j in 0..11i32 {
            crate::gl!(
                (sFloorTrainers.r()).name[i][j] = crate::gl!(
                    (sHillData.r()).floors[crate::gl!((sHillData.r()).floorId)].trainers[i].name[j]
                )
            );
        }
        crate::gl!(
            (sFloorTrainers.r()).facilityClass[i] = crate::gl!(
                (sHillData.r()).floors[crate::gl!((sHillData.r()).floorId)].trainers[i]
                    .facilityClass
            )
        );
    }
    SetTrainerHillVBlankCounter(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).trainerHill.timer))
            .cast(),
    );
    FreeDataStruct();
}
#[unsafe(no_mangle)]
pub fn FreeTrainerHillBattleStruct() {
    if !sFloorTrainers.link().is_null() {
        Free(sFloorTrainers.link().cast());
        sFloorTrainers.clear();
    }
}
fn SetUpDataStruct() {
    if sHillData.link().is_null() {
        sHillData.alloc_zeroed(3820);
        crate::gl!(
            (sHillData.r()).floorId =
                crate::gl!(gMapHeader.mapLayoutId) as u8 - LAYOUT_TRAINER_HILL_1F as u8
        );
        CpuSet(
            sChallengeData
                [usize::from(crate::gl!((crate::save_blocks::save1()).trainerHill.mode())) & 3]
                .rom()
                .link(),
            crate::global::Loan::to(crate::gl!(&(sHillData.r()).challenge)).cast(),
            0x40003ba,
        );
        TrainerHillDummy();
    }
}
fn FreeDataStruct() {
    if !sHillData.link().is_null() {
        Free(sHillData.link().cast());
        sHillData.clear();
    }
}
pub fn CopyTrainerHillTrainerText(which: u8, localId: u16) {
    SetUpDataStruct();
    let floorId: u8 = GetFloorId();
    let id: u8 = localId as u8 - 1;
    match which {
        TRAINER_HILL_TEXT_INTRO => {
            FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                &(sHillData.r()).floors[floorId].trainers[id].speechBefore[0]
            )));
        }
        TRAINER_HILL_TEXT_PLAYER_LOST => {
            FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                &(sHillData.r()).floors[floorId].trainers[id].speechWin[0]
            )));
        }
        TRAINER_HILL_TEXT_PLAYER_WON => {
            FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                &(sHillData.r()).floors[floorId].trainers[id].speechLose[0]
            )));
        }
        TRAINER_HILL_TEXT_AFTER => {
            FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                &(sHillData.r()).floors[floorId].trainers[id].speechAfter[0]
            )));
        }
        _ => {}
    }
    FreeDataStruct();
}
pub(crate) fn TrainerHillStartChallenge() {
    TrainerHillDummy();
    if ReadTrainerHillAndValidate() == 0 {
        crate::gl!(
            (crate::save_blocks::save1())
                .trainerHill
                .set_field_3D6E_0f(1)
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save1())
                .trainerHill
                .set_field_3D6E_0f(0)
        );
    }
    crate::gl!((crate::save_blocks::save1()).trainerHill.unk_3D6C = 0);
    SetTrainerHillVBlankCounter(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).trainerHill.timer))
            .cast(),
    );
    crate::gl!((crate::save_blocks::save1()).trainerHill.timer = 0);
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_spokeToOwner(0)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_checkedFinalTime(0)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_maybeECardScanDuringChallenge(0)
    );
    crate::gl!((crate::save_blocks::save2()).frontier.trainerFlags = 0);
    gBattleOutcome.set(0);
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_receivedPrize(0)
    );
}
pub(crate) fn GetOwnerState() {
    ClearTrainerHillVBlankCounter();
    gSpecialVar_Result.set(0);
    if crate::gl!((crate::save_blocks::save1()).trainerHill.spokeToOwner()) != 0 {
        gSpecialVar_Result.set(gSpecialVar_Result.get() + (1));
    }
    if crate::gl!((crate::save_blocks::save1()).trainerHill.receivedPrize()) != 0
        && crate::gl!((crate::save_blocks::save1()).trainerHill.checkedFinalTime()) != 0
    {
        gSpecialVar_Result.set(gSpecialVar_Result.get() + (1));
    }
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_spokeToOwner(TRUE as u16)
    );
}
pub(crate) fn GiveChallengePrize() {
    let itemId: u16 = GetPrizeItemId();
    if crate::gl!((sHillData.r()).challenge.numFloors) != NUM_TRAINER_HILL_FLOORS
        || crate::gl!((crate::save_blocks::save1()).trainerHill.receivedPrize()) != 0
    {
        gSpecialVar_Result.set(2);
    } else if AddBagItem(itemId, 1) == 1 {
        CopyItemName(itemId, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
        crate::gl!(
            (crate::save_blocks::save1())
                .trainerHill
                .set_receivedPrize(TRUE as u16)
        );
        crate::gl!((crate::save_blocks::save2()).frontier.set_unk_EF9(0));
        gSpecialVar_Result.set(0);
    } else {
        gSpecialVar_Result.set(1);
    }
}
pub(crate) fn CheckFinalTime() {
    if crate::gl!((crate::save_blocks::save1()).trainerHill.checkedFinalTime()) != 0 {
        gSpecialVar_Result.set(2);
    } else if GetTimerValue(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).trainerHill.bestTime
    ))) > crate::gl!((crate::save_blocks::save1()).trainerHill.timer)
    {
        SetTimerValue(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).trainerHill.bestTime
            )),
            crate::gl!((crate::save_blocks::save1()).trainerHill.timer),
        );
        crate::gl!(
            (gSaveBlock1Ptr.r()).trainerHillTimes
                [crate::gl!((crate::save_blocks::save1()).trainerHill.mode())] =
                crate::gl!((crate::save_blocks::save1()).trainerHill.bestTime)
        );
        gSpecialVar_Result.set(0);
    } else {
        gSpecialVar_Result.set(1);
    }
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_checkedFinalTime(TRUE as u16)
    );
}
pub(crate) fn TrainerHillResumeTimer() {
    if crate::gl!((crate::save_blocks::save1()).trainerHill.spokeToOwner()) == 0 {
        if crate::gl!((crate::save_blocks::save1()).trainerHill.timer) >= HILL_MAX_TIME {
            crate::gl!((crate::save_blocks::save1()).trainerHill.timer = HILL_MAX_TIME);
        } else {
            SetTrainerHillVBlankCounter(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).trainerHill.timer
                ))
                .cast(),
            );
        }
    }
}
pub(crate) fn TrainerHillSetPlayerLost() {
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_hasLost(TRUE as u16)
    );
}
pub(crate) fn TrainerHillGetChallengeStatus() {
    if crate::gl!((crate::save_blocks::save1()).trainerHill.hasLost()) != 0 {
        crate::gl!(
            (crate::save_blocks::save1())
                .trainerHill
                .set_hasLost(FALSE as u16)
        );
        gSpecialVar_Result.set(TRAINER_HILL_PLAYER_STATUS_LOST);
    } else if crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .maybeECardScanDuringChallenge()
    ) != 0
    {
        crate::gl!(
            (crate::save_blocks::save1())
                .trainerHill
                .set_maybeECardScanDuringChallenge(0)
        );
        gSpecialVar_Result.set(TRAINER_HILL_PLAYER_STATUS_ECARD_SCANNED);
    } else {
        gSpecialVar_Result.set(TRAINER_HILL_PLAYER_STATUS_NORMAL);
    }
}
pub(crate) fn BufferChallengeTime() {
    let mut total: i32 = crate::gl!((crate::save_blocks::save1()).trainerHill.timer) as i32;
    if total >= HILL_MAX_TIME as i32 {
        total = HILL_MAX_TIME as i32;
    }
    let minutes: i32 = total / 3600;
    total %= 3600;
    let secondsWhole: i32 = total / 60;
    total %= 60;
    let secondsFraction: i32 = total * 168 / 100;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        minutes,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        secondsWhole,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        secondsFraction,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
}
pub(crate) fn GetAllFloorsUsed() {
    SetUpDataStruct();
    if crate::gl!((sHillData.r()).challenge.numFloors) != NUM_TRAINER_HILL_FLOORS {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((sHillData.r()).challenge.numFloors) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            1,
        );
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
    FreeDataStruct();
}
pub(crate) fn GetInEReaderMode() {
    SetUpDataStruct();
    gSpecialVar_Result.set(FALSE as u16);
    FreeDataStruct();
}
#[unsafe(no_mangle)]
pub fn InTrainerHillChallenge() -> u8 {
    if VarGet(VAR_TRAINER_HILL_IS_ACTIVE) == 0 {
        return FALSE;
    } else if crate::gl!((crate::save_blocks::save1()).trainerHill.spokeToOwner()) != 0 {
        return FALSE;
    } else if GetCurrentTrainerHillMapId() != 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn IsTrainerHillChallengeActive() {
    if InTrainerHillChallenge() == 0 {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
}
fn TrainerHillDummy_Unused() {}
fn TrainerHillDummy() {}
pub fn PrintOnTrainerHillRecordsWindow() {
    let mut total: u32 = 0;
    let mut minutes: u32 = 0;
    let mut secondsWhole: u32 = 0;
    let mut secondsFraction: u32 = 0;
    SetUpDataStruct();
    FillWindowPixelBuffer(0, 0);
    let mut x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Rom::table(&crate::data::strings::gText_TimeBoard),
        0xD0,
    );
    AddTextPrinterParameterized3(
        0,
        FONT_NORMAL,
        x as u8,
        2,
        crate::global::Link::first(&sRecordWinColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Link::table(&crate::data::strings::gText_TimeBoard),
    );
    let mut y: i32 = 18;
    for i in 0..NUM_TRAINER_HILL_MODES {
        AddTextPrinterParameterized3(
            0,
            FONT_NORMAL,
            0,
            y as u8,
            crate::global::Link::first(&sRecordWinColors),
            TEXT_SKIP_DRAW as i8,
            sModeStrings[i],
        );
        y += 15;
        total = GetTimerValue(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).trainerHillTimes[i]
        )));
        minutes = total / 3600;
        total %= 3600;
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            minutes as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        secondsWhole = total / 60;
        total %= 60;
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            secondsWhole as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        secondsFraction = total * 168 / 100;
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            secondsFraction as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            2,
        );
        StringExpandPlaceholders(
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Rom::table(&crate::data::strings::gText_TimeCleared),
            ),
            crate::global::Rom::table(&crate::data::strings::gText_XMinYDotZSec),
        );
        x = GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
            0xD0,
        );
        AddTextPrinterParameterized3(
            0,
            FONT_NORMAL,
            x as u8,
            y as u8,
            crate::global::Link::first(&sRecordWinColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
        y += 17;
    }
    PutWindowTilemap(0);
    CopyWindowToVram(0, COPYWIN_FULL);
    FreeDataStruct();
}
fn GetTimerValue(src: crate::global::Loan<'_, u32>) -> u32 {
    *src
}
fn SetTimerValue(mut dst: crate::global::Loan<'_, u32>, val: u32) {
    *dst = val;
}
pub fn LoadTrainerHillObjectEventTemplates() {
    let eventTemplates: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).objectEventTemplates[0]),
    );
    if LoadTrainerHillFloorObjectEventScripts() == 0 {
        return;
    }
    SetUpDataStruct();
    let mut i: u8 = 0;
    while i < HILL_TRAINERS_PER_FLOOR {
        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i] = 0xFFFF);
        i += 1;
    }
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
    let floorId: u8 = GetFloorId();
    for i in 0..HILL_TRAINERS_PER_FLOOR {
        *eventTemplates.at(i) = *sTrainerObjectEventTemplate;
        (*eventTemplates.at(i)).localId = i + 1;
        (*eventTemplates.at(i)).graphicsId = FacilityClassToGraphicsId(crate::gl!(
            (sHillData.r()).floors[floorId].trainers[i].facilityClass
        ));
        (*eventTemplates.at(i)).x =
            crate::gl!((sHillData.r()).floors[floorId].map.trainerCoords[i]) as i16 & 0xF;
        (*eventTemplates.at(i)).y =
            ((crate::gl!((sHillData.r()).floors[floorId].map.trainerCoords[i]) >> 4) as i16 & 0xF)
                + HILL_FLOOR_HEIGHT_MARGIN;
        let bits: u8 = i << 2;
        (*eventTemplates.at(i)).movementType = (shr_i32(
            crate::gl!((sHillData.r()).floors[floorId].map.trainerDirections) as i32,
            bits as u32,
        ) as u8
            & 0xF)
            + MOVEMENT_TYPE_FACE_UP;
        (*eventTemplates.at(i)).trainerRange_berryTreeId = shr_i32(
            crate::gl!((sHillData.r()).floors[floorId].map.trainerRanges) as i32,
            bits as u32,
        ) as u16
            & 0xF;
        (*eventTemplates.at(i)).script =
            crate::label!(TrainerHill_EventScript_TrainerBattle).link();
        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i] = i as u16 + 1);
    }
    FreeDataStruct();
}
pub fn LoadTrainerHillFloorObjectEventScripts() -> u32 {
    SetUpDataStruct();
    FreeDataStruct();
    TRUE as u32
}
fn GetMapDataForFloor(floorId: u8, x: u32, y: u32, floorWidth: u32) -> u16 {
    let impassable: u8 = shr_i32(
        crate::gl!((sHillData.r()).floors[floorId].map.collisionData[y]) as i32,
        15 - x,
    ) as u8
        & 1;
    let metatileId: u16 =
        crate::gl!((sHillData.r()).floors[floorId].map.metatileData[floorWidth * y + x]) as u16
            + NUM_METATILES_IN_PRIMARY;
    let elevation: u16 = 12288;
    (impassable as u16) << 10 & 0x0C00 | elevation | metatileId & 0x03FF
}
pub fn GenerateTrainerHillFloorLayout(mapArg: crate::global::Link<u16>) {
    let mut mapId: u8 = GetCurrentTrainerHillMapId();
    if mapId == TRAINER_HILL_ENTRANCE {
        InitMapFromSavedGame();
        return;
    }
    SetUpDataStruct();
    if mapId == TRAINER_HILL_ROOF {
        InitMapFromSavedGame();
        FreeDataStruct();
        return;
    }
    mapId = GetFloorId();
    let mut src: crate::global::Loan<'_, u16> =
        crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).map);
    crate::gl!(gBackupMapLayout.map = mapArg);
    crate::gl!(gBackupMapLayout.width = 31);
    crate::gl!(gBackupMapLayout.height = 35);
    let mut dst: crate::global::Loan<'_, u16> = mapArg.at(224);
    let mut y: i32 = 0;
    while y < HILL_FLOOR_HEIGHT_MARGIN as i32 {
        for x in 0..HILL_FLOOR_WIDTH {
            *dst.at(x) = *src.at(x);
        }
        dst = dst.at(31);
        src = src.at(16);
        y += 1;
    }
    for y in 0..HILL_FLOOR_HEIGHT_MAIN {
        for x in 0..HILL_FLOOR_WIDTH {
            *dst.at(x) = GetMapDataForFloor(mapId, x as u32, y as u32, HILL_FLOOR_WIDTH as u32);
        }
        dst = dst.at(31);
    }
    RunOnLoadMapScript();
    FreeDataStruct();
}
pub fn InTrainerHill() -> u32 {
    let mut ret: u32 = 0;
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_1F
        || crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_2F
        || crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_3F
        || crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_4F
    {
        ret = TRUE as u32;
    } else {
        ret = FALSE as u32;
    }
    ret
}
pub fn GetCurrentTrainerHillMapId() -> u8 {
    let mut mapId: u8 = 0;
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_1F {
        mapId = TRAINER_HILL_1F;
    } else if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_2F {
        mapId = TRAINER_HILL_2F;
    } else if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_3F {
        mapId = TRAINER_HILL_3F;
    } else if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_4F {
        mapId = TRAINER_HILL_4F;
    } else if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_ROOF {
        mapId = TRAINER_HILL_ROOF;
    } else if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_ENTRANCE {
        mapId = TRAINER_HILL_ENTRANCE;
    } else {
        mapId = 0;
    }
    mapId
}
fn OnTrainerHillRoof() -> u32 {
    let mut onRoof: u32 = 0;
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_TRAINER_HILL_ROOF {
        onRoof = TRUE as u32;
    } else {
        onRoof = FALSE as u32;
    }
    onRoof
}
pub fn SetWarpDestinationTrainerHill4F() -> crate::global::Link<WarpEvent> {
    let header: &crate::global::Global<MapHeader> =
        (Overworld_GetMapHeaderByGroupAndId(26, 64)).r();
    crate::gl!((crate::gl!(header.events).r()).warps).at(1)
}
pub fn SetWarpDestinationTrainerHillFinalFloor(warpEventId: u8) -> crate::global::Link<WarpEvent> {
    if warpEventId == 1 {
        return crate::gl!((crate::gl!(gMapHeader.events).r()).warps).at(1);
    }
    let mut numFloors: u8 = GetNumFloorsInTrainerHillChallenge();
    if numFloors == 0 || numFloors > NUM_TRAINER_HILL_FLOORS {
        numFloors = NUM_TRAINER_HILL_FLOORS;
    }
    let header: &crate::global::Global<MapHeader> =
        (Overworld_GetMapHeaderByGroupAndId(26, sNextFloorMapNum[numFloors as i32 - 1] as u16)).r();
    crate::gl!((crate::gl!(header.events).r()).warps)
}
pub fn LocalIdToHillTrainerId(localId: u8) -> u16 {
    crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[localId as i32 - 1])
}
pub fn GetHillTrainerFlag(objectEventId: u8) -> u8 {
    let trainerIndexStart: u32 = GetFloorId() as u32 * HILL_TRAINERS_PER_FLOOR as u32;
    let bitId: u8 = crate::gl!(gObjectEvents[objectEventId].localId) - 1 + trainerIndexStart as u8;
    crate::gl!((crate::save_blocks::save2()).frontier.trainerFlags)
        & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[bitId] as u8
}
pub fn SetHillTrainerFlag() {
    let trainerIndexStart: u8 = GetFloorId() * HILL_TRAINERS_PER_FLOOR;
    let mut i: u8 = 0;
    while i < HILL_TRAINERS_PER_FLOOR {
        if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i])
            == gTrainerBattleOpponent_A.get()
        {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.trainerFlags |=
                    gBitTable[trainerIndexStart as i32 + i as i32] as u8
            );
            break;
        }
        i += 1;
    }
    if gBattleTypeFlags.get() & BATTLE_TYPE_TWO_OPPONENTS != 0 {
        for i in 0..HILL_TRAINERS_PER_FLOOR {
            if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i])
                == gTrainerBattleOpponent_B.get()
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerFlags |=
                        gBitTable[trainerIndexStart as i32 + i as i32] as u8
                );
                break;
            }
        }
    }
}
pub fn GetTrainerHillTrainerScript() -> crate::global::Link<u8> {
    crate::label!(TrainerHill_EventScript_TrainerBattle).link()
}
pub(crate) fn ShowTrainerHillPostBattleText() {
    CopyTrainerHillTrainerText(
        TRAINER_HILL_TEXT_AFTER,
        crate::ffi::gSpecialVar_LastTalked.get(),
    );
    ShowFieldMessageFromBuffer();
}
fn CreateNPCTrainerHillParty(trainerId: u16, firstMonId: u8) {
    if trainerId == 0 || trainerId > HILL_TRAINERS_PER_FLOOR as u16 {
        return;
    }
    let trId: u8 = trainerId as u8 - 1;
    SetUpDataStruct();
    let level: u8 = GetHighestLevelInPlayerParty() as u8;
    let floorId: i32 = GetFloorId() as i32;
    let mut i: i32 = firstMonId as i32;
    let mut partySlot: i32 = 0;
    while i < firstMonId as i32 + 3 {
        let id: u8 = sTrainerPartySlots[trId][partySlot];
        let mon: &crate::global::Global<Pokemon> = crate::gl!(&gEnemyParty[i]);
        CreateBattleTowerMon(
            mon,
            crate::gl!(&(sHillData.r()).floors[floorId].trainers[trId].mons[id]),
        );
        SetTrainerHillMonLevel(mon, level);
        i += 1;
        partySlot += 1;
    }
    FreeDataStruct();
}
pub fn FillHillTrainerParty() {
    ZeroEnemyPartyMons();
    CreateNPCTrainerHillParty(gTrainerBattleOpponent_A.get(), 0);
}
pub fn FillHillTrainersParties() {
    ZeroEnemyPartyMons();
    CreateNPCTrainerHillParty(gTrainerBattleOpponent_A.get(), 0);
    CreateNPCTrainerHillParty(gTrainerBattleOpponent_B.get(), 3);
}
pub fn GetTrainerHillAIFlags() -> u32 {
    7
}
pub fn GetTrainerEncounterMusicIdInTrainerHill(trainerId: u16) -> u8 {
    let mut facilityClass: u8 = 0;
    SetUpDataStruct();
    let trId: u8 = trainerId as u8 - 1;
    facilityClass = crate::gl!(
        (sHillData.r()).floors[crate::gl!((sHillData.r()).floorId)].trainers[trId].facilityClass
    );
    FreeDataStruct();
    for i in 0..54i32 {
        if sTrainerClassesAndMusic[i].trainerClass
            == (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToTrainerClass,
            ))[facilityClass]
        {
            return sTrainerClassesAndMusic[i].musicId;
        }
    }
    0
}
fn SetTrainerHillMonLevel(mon: &crate::global::Global<Pokemon>, mut level: u8) {
    let species: u16 = GetMonData3(mon, MON_DATA_SPECIES, crate::global::Link::NULL) as u16;
    let mut exp: u32 = (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
        &crate::data::pokemon::gExperienceTables,
    ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
        [species]
        .growthRate][level];
    SetMonData(mon, MON_DATA_EXP, crate::global::Loan::of(&mut exp).cast());
    SetMonData(mon, MON_DATA_LEVEL, {
        crate::global::Loan::of(&mut level).cast()
    });
    CalculateMonStats(mon);
}
pub fn GetNumFloorsInTrainerHillChallenge() -> u8 {
    SetUpDataStruct();
    let floors: u8 = crate::gl!((sHillData.r()).challenge.numFloors);
    FreeDataStruct();
    floors
}
pub(crate) fn SetAllTrainerFlags() {
    crate::gl!((crate::save_blocks::save2()).frontier.trainerFlags = 0xFF);
}
pub fn TryLoadTrainerHillEReaderPalette() {
    if OnTrainerHillEReaderChallengeFloor() == TRUE as u32 {
        LoadPalette(
            crate::global::Rom::of(&*sEReader_Pal).link().cast(),
            112,
            32,
        );
    }
}
pub(crate) fn GetGameSaved() {
    gSpecialVar_Result.set(crate::gl!((crate::save_blocks::save2()).frontier.savedGame()) as u16);
}
pub(crate) fn SetGameSaved() {
    crate::gl!((crate::save_blocks::save2()).frontier.set_savedGame(TRUE));
}
pub(crate) fn ClearGameSaved() {
    crate::gl!((crate::save_blocks::save2()).frontier.set_savedGame(FALSE));
}
pub fn OnTrainerHillEReaderChallengeFloor() -> u32 {
    if InTrainerHillChallenge() == 0 || GetCurrentTrainerHillMapId() == TRAINER_HILL_ENTRANCE {
        return FALSE as u32;
    }
    GetInEReaderMode();
    if gSpecialVar_Result.get() == FALSE as u16 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn GetChallengeWon() {
    if crate::gl!((crate::save_blocks::save1()).trainerHill.hasLost()) != 0 {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
}
pub(crate) fn TrainerHillSetMode() {
    crate::gl!(
        (crate::save_blocks::save1())
            .trainerHill
            .set_mode(crate::ffi::gSpecialVar_0x8005.get())
    );
    crate::gl!(
        (crate::save_blocks::save1()).trainerHill.bestTime = crate::gl!(
            (crate::save_blocks::save1()).trainerHillTimes[crate::ffi::gSpecialVar_0x8005.get()]
        )
    );
}
fn GetPrizeListId(allowTMs: u8) -> u8 {
    let mut modBy: u8 = 0;
    let mut prizeListId: u8 = 0;
    for i in 0..NUM_TRAINER_HILL_FLOORS {
        prizeListId ^= crate::gl!((sHillData.r()).floors[i].trainerNum1) & 0x1F;
        prizeListId ^= crate::gl!((sHillData.r()).floors[i].trainerNum2) & 0x1F;
    }
    if allowTMs != 0 {
        modBy = NUM_TRAINER_HILL_PRIZE_LISTS;
    } else {
        modBy = 5;
    }
    prizeListId = rem_i32(prizeListId as i32, modBy as i32) as u8;
    prizeListId
}
pub(crate) fn GetPrizeItemId() -> u16 {
    let mut trainerNumSum: i32 = 0;
    let mut id: i32 = 0;
    let mut i: u8 = 0;
    while i < NUM_TRAINER_HILL_FLOORS {
        trainerNumSum += crate::gl!((sHillData.r()).floors[i].trainerNum1) as i32;
        trainerNumSum += crate::gl!((sHillData.r()).floors[i].trainerNum2) as i32;
        i += 1;
    }
    let mut prizeListSetId: i32 = trainerNumSum / 256;
    prizeListSetId %= 2;
    if FlagGet(FLAG_SYS_GAME_CLEAR) != 0
        && crate::gl!((sHillData.r()).challenge.numTrainers) == NUM_TRAINER_HILL_TRAINERS as u8
    {
        i = GetPrizeListId(TRUE);
    } else {
        i = GetPrizeListId(FALSE);
    }
    if crate::gl!((crate::save_blocks::save1()).trainerHill.mode()) == HILL_MODE_EXPERT {
        i = ((i as i32 + 1) % 10) as u8;
    }
    let prizeList: crate::global::Loan<'_, u16> = *sPrizeListSets[prizeListSetId].at(i);
    let minutes: i32 = crate::gl!((crate::save_blocks::save1()).trainerHill.timer) as i32 / 3600;
    if minutes < 12 {
        id = 0;
    } else if minutes < 13 {
        id = 1;
    } else if minutes < 14 {
        id = 2;
    } else if minutes < 16 {
        id = 3;
    } else if minutes < 18 {
        id = 4;
    } else {
        id = 5;
    }
    *prizeList.at(id)
}
