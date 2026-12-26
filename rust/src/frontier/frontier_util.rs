//! Translated from `src/frontier_util.c` by tools/rustport/c2rs.py.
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
    clippy::explicit_counter_loop,
    clippy::if_same_then_else,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::type_complexity,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::DoSoftReset;
use crate::apprentice::BufferApprenticeChallengeText;
use crate::battle_dome::{GetDomeTrainerSelectedMons, TrainerIdToDomeTournamentId};
use crate::battle_main::{gBattleOutcome, gBattleScripting, gBattleTypeFlags};
use crate::battle_records::gRecordsWindowId;
use crate::battle_setup::gTrainerBattleOpponent_A;
use crate::battle_tower::{
    FrontierSpeechToString, GetFrontierTrainerName, SetFacilityPtrsGetLevel,
    ValidateEReaderTrainer, gFacilityTrainers,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, FlagSet, VarGet, VarSet};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_Result};
use crate::field_specials::FrontierGamblerSetWonOrLost;
use crate::international_string_util::{
    GetStringCenterAlignXOffset, GetStringRightAlignXOffset, TVShowConvertInternationalString,
};
use crate::link::gLinkPlayers;
use crate::load_save::gSaveBlock1Ptr;
use crate::load_save::{
    ClearContinueGameWarpStatus2, LoadPlayerParty, SetContinueGameWarpStatusToDynamicWarp,
};
use crate::menu::DrawStdWindowFrame;
use crate::new_game::CopyTrainerId;
use crate::new_game::SetTrainerId;
use crate::overworld::SetGameStat;
use crate::party_menu::ClearSelectedPartyOrder;
use crate::party_menu::gSelectedOrderFromParty;
use crate::pokedex::GetSetPokedexFlag;
use crate::pokemon::{
    CalculateMonStats, CreateMon, GetMonData2, GetMonData3, GetNatureFromPersonality,
    IsShinyOtIdPersonality, SetMonData, SetMonMoveSlot, SpeciesToNationalPokedexNum,
    ZeroEnemyPartyMons, gEnemyParty, gPlayerParty, gPlayerPartyCount,
};
use crate::random::Random;
use crate::record_mixing::GetPlayerHallRecords;
use crate::recorded_battle::{
    GetRecordedBattleApprenticeId, GetRecordedBattleEasyChatSpeech,
    GetRecordedBattleFronterBrainSymbol, GetRecordedBattleFrontierFacility,
    MoveRecordedBattleToSaveData,
};
use crate::save::TrySavingData;
use crate::script_pokemon_util::ReducePlayerPartyToSelectedMons;
use crate::string_util::{
    ConvertIntToDecimalStringN, StringAppend, StringCopy, StringExpandPlaceholders,
};
use crate::string_util::{IsStringJapanese, StripExtCtrlCodes};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::tv::{IncrementDailyBattlePoints, ShouldAirFrontierTVShow, TryPutFrontierTVShowOnAir};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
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
// Data tables (translate with cdata.py): sFrontierBrainStreakAppearances sFrontierBrainsMons sBattlePointAwards sBattledBrainBitFlags sFrontierUtilFuncs sFrontierResultsWindowTemplate sLinkContestResultsWindowTemplate sRankingHallRecordsWindowTemplate sFrontierBrainObjEventGfx gFrontierBannedSpecies sRecordsWindowChallengeTexts sLevelModeText sHallFacilityToRecordsText sFrontierBrainTrainerIds sFrontierBrainPlayerLostSilverTexts sFrontierBrainPlayerWonSilverTexts sFrontierBrainPlayerLostGoldTexts sFrontierBrainPlayerWonGoldTexts sFrontierBrainPlayerLostTexts sFrontierBrainPlayerWonTexts

/// `struct FrontierBrainMon`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FrontierBrainMon {
    pub species: u16,
    pub heldItem: u16,
    pub fixedIV: u8,
    pub nature: u8,
    pub evs: CArray<u8, 6>,
    pub moves: CArray<u16, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FrontierBrainMon {}

unsafe impl Sync for FrontierBrainMon {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<FrontierBrainMon>() == 20);
    assert!(offset_of!(FrontierBrainMon, species) == 0);
    assert!(offset_of!(FrontierBrainMon, heldItem) == 2);
    assert!(offset_of!(FrontierBrainMon, fixedIV) == 4);
    assert!(offset_of!(FrontierBrainMon, nature) == 5);
    assert!(offset_of!(FrontierBrainMon, evs) == 6);
    assert!(offset_of!(FrontierBrainMon, moves) == 12);
};

const FRONTIER_BRAIN_OTID: u32 = 61226;

static gFrontierBannedSpecies: Table<CArray<u16, 11>> =
    Table((&raw const crate::data::frontier_util::gFrontierBannedSpecies).cast());
static sBattlePointAwards: Table<CArray<CArray<CArray<u8, 4>, 7>, 30>> =
    Table((&raw const crate::data::frontier_util::sBattlePointAwards).cast());
static sBattledBrainBitFlags: Table<CArray<CArray<u16, 2>, 7>> =
    Table((&raw const crate::data::frontier_util::sBattledBrainBitFlags).cast());
static sFrontierBrainObjEventGfx: Table<CArray<CArray<u8, 2>, 7>> =
    Table((&raw const crate::data::frontier_util::sFrontierBrainObjEventGfx).cast());
static sFrontierBrainPlayerLostTexts: Table<
    CArray<crate::global::Link<crate::global::Link<u8>>, 2>,
> = Table((&raw const crate::data::frontier_util::sFrontierBrainPlayerLostTexts).cast());
static sFrontierBrainPlayerWonTexts: Table<
    CArray<crate::global::Link<crate::global::Link<u8>>, 2>,
> = Table((&raw const crate::data::frontier_util::sFrontierBrainPlayerWonTexts).cast());
static sFrontierBrainStreakAppearances: Table<CArray<CArray<u8, 4>, 7>> =
    Table((&raw const crate::data::frontier_util::sFrontierBrainStreakAppearances).cast());
static sFrontierBrainTrainerIds: Table<CArray<u16, 7>> =
    Table((&raw const crate::data::frontier_util::sFrontierBrainTrainerIds).cast());
static sFrontierBrainsMons: Table<CArray<CArray<CArray<FrontierBrainMon, 3>, 2>, 7>> =
    Table((&raw const crate::data::frontier_util::sFrontierBrainsMons).cast());
static sFrontierResultsWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::frontier_util::sFrontierResultsWindowTemplate).cast());
static sFrontierUtilFuncs: Table<CArray<Option<fn()>, 23>> =
    Table((&raw const crate::data::frontier_util::sFrontierUtilFuncs).cast());
static sHallFacilityToRecordsText: Table<CArray<crate::global::Link<u8>, 10>> =
    Table((&raw const crate::data::frontier_util::sHallFacilityToRecordsText).cast());
static sLevelModeText: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::frontier_util::sLevelModeText).cast());
static sLinkContestResultsWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::frontier_util::sLinkContestResultsWindowTemplate).cast());
static sRankingHallRecordsWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::frontier_util::sRankingHallRecordsWindowTemplate).cast());
static sRecordsWindowChallengeTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 10>> =
    Table((&raw const crate::data::frontier_util::sRecordsWindowChallengeTexts).cast());

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Link<u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}

#[unsafe(no_mangle)]
pub fn CallFrontierUtilFunc() {
    sFrontierUtilFuncs[crate::ffi::gSpecialVar_0x8004.get()].unwrap_or_else(|| crate::c::missing())(
    );
}
pub(crate) fn GetChallengeStatus() {
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0xFF);
    match crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) {
        0 => {}
        CHALLENGE_STATUS_SAVING => {
            FrontierGamblerSetWonOrLost(FALSE);
            VarSet(
                VAR_TEMP_CHALLENGE_STATUS,
                crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) as u16,
            );
        }
        CHALLENGE_STATUS_LOST => {
            FrontierGamblerSetWonOrLost(FALSE);
            VarSet(
                VAR_TEMP_CHALLENGE_STATUS,
                crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) as u16,
            );
        }
        CHALLENGE_STATUS_WON => {
            FrontierGamblerSetWonOrLost(TRUE);
            VarSet(
                VAR_TEMP_CHALLENGE_STATUS,
                crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) as u16,
            );
        }
        CHALLENGE_STATUS_PAUSED => {
            VarSet(
                VAR_TEMP_CHALLENGE_STATUS,
                crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) as u16,
            );
        }
        _ => {}
    }
}
pub(crate) fn GetFrontierData() {
    let facility: u8 = VarGet(VAR_FRONTIER_FACILITY) as u8;
    let mut hasSymbol: u8 = GetPlayerSymbolCountForFacility(facility);
    if hasSymbol == 2 {
        hasSymbol = 1;
    }
    match crate::ffi::gSpecialVar_0x8005.get() {
        FRONTIER_DATA_CHALLENGE_STATUS => {
            gSpecialVar_Result
                .set(crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) as u16);
        }
        FRONTIER_DATA_LVL_MODE => {
            gSpecialVar_Result
                .set(crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u16);
        }
        FRONTIER_DATA_BATTLE_NUM => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.curChallengeBattleNum
            ));
        }
        FRONTIER_DATA_PAUSED => {
            gSpecialVar_Result
                .set(crate::gl!((crate::save_blocks::save2()).frontier.challengePaused()) as u16);
        }
        FRONTIER_DATA_BATTLE_OUTCOME => {
            gSpecialVar_Result.set(gBattleOutcome.get() as u16);
            gBattleOutcome.set(0);
        }
        FRONTIER_DATA_RECORD_DISABLED => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.disableRecordBattle()
            ) as u16);
        }
        FRONTIER_DATA_HEARD_BRAIN_SPEECH => {
            gSpecialVar_Result.set(
                crate::gl!((crate::save_blocks::save2()).frontier.battledBrainFlags)
                    & sBattledBrainBitFlags[facility][hasSymbol],
            );
        }
        _ => {}
    }
}
pub(crate) fn SetFrontierData() {
    let mut i: i32 = 0;
    let facility: u8 = VarGet(VAR_FRONTIER_FACILITY) as u8;
    let mut hasSymbol: u8 = GetPlayerSymbolCountForFacility(facility);
    if hasSymbol == 2 {
        hasSymbol = 1;
    }
    match crate::ffi::gSpecialVar_0x8005.get() {
        FRONTIER_DATA_CHALLENGE_STATUS => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.challengeStatus =
                    gSpecialVar_0x8006.get() as u8
            );
        }
        FRONTIER_DATA_LVL_MODE => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_lvlMode(gSpecialVar_0x8006.get() as u8)
            );
        }
        FRONTIER_DATA_BATTLE_NUM => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.curChallengeBattleNum =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        FRONTIER_DATA_PAUSED => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_challengePaused(gSpecialVar_0x8006.get() as u8)
            );
        }
        FRONTIER_DATA_SELECTED_MON_ORDER => {
            i = 0;
            while i
                < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
                    3
                } else {
                    if 4 >= 2 { 4 } else { 2 }
                })
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.selectedPartyMons[i] =
                        crate::gl!(gSelectedOrderFromParty[i]) as u16
                );
                i += 1;
            }
        }
        FRONTIER_DATA_RECORD_DISABLED => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_disableRecordBattle(gSpecialVar_0x8006.get() as u8)
            );
        }
        FRONTIER_DATA_HEARD_BRAIN_SPEECH => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.battledBrainFlags |=
                    sBattledBrainBitFlags[facility][hasSymbol]
            );
        }
        _ => {}
    }
}
pub(crate) fn SetSelectedPartyOrder() {
    ClearSelectedPartyOrder();
    for i in 0..(gSpecialVar_0x8005.get() as i32) {
        crate::gl!(
            gSelectedOrderFromParty[i] =
                crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) as u8
        );
    }
    ReducePlayerPartyToSelectedMons();
}
pub(crate) fn DoSoftReset_() {
    DoSoftReset();
}
pub(crate) fn SetFrontierTrainers() {
    gFacilityTrainers.follow(crate::global::Link::<BattleFrontierTrainer>::table(
        &crate::data::battle_tower::gBattleFrontierTrainers,
    ));
}
pub(crate) fn SaveSelectedParty() {
    let mut i: u8 = 0;
    while (i as i32)
        < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
            3
        } else {
            if 4 >= 2 { 4 } else { 2 }
        })
    {
        let monId: u16 =
            crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) - 1;
        if monId < PARTY_SIZE as u16 {
            crate::gl!(
                (gSaveBlock1Ptr.r()).playerParty[crate::gl!(
                    (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                ) as i32
                    - 1] = crate::gl!(gPlayerParty[i])
            );
        }
        i += 1;
    }
}
pub(crate) fn ShowFacilityResultsWindow() {
    if gSpecialVar_0x8006.get() >= FRONTIER_MODE_COUNT {
        gSpecialVar_0x8006.set(0);
    }
    match crate::ffi::gSpecialVar_0x8005.get() {
        FRONTIER_FACILITY_TOWER => {
            ShowTowerResultsWindow(gSpecialVar_0x8006.get() as u8);
        }
        1 => {
            ShowDomeResultsWindow(gSpecialVar_0x8006.get() as u8);
        }
        2 => {
            ShowPalaceResultsWindow(gSpecialVar_0x8006.get() as u8);
        }
        5 => {
            ShowPikeResultsWindow();
        }
        4 => {
            ShowFactoryResultsWindow(gSpecialVar_0x8006.get() as u8);
        }
        3 => {
            ShowArenaResultsWindow();
        }
        6 => {
            ShowPyramidResultsWindow();
        }
        FACILITY_LINK_CONTEST => {
            ShowLinkContestResultsWindow();
        }
        _ => {}
    }
}
fn IsWinStreakActive(challenge: u32) -> u8 {
    if crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) & challenge != 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PrintAligned(str: crate::global::Link<u8>, mut y: i32) {
    let x: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, str.rom(), 224);
    y = y * 8 + 1;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x as u8,
        y as u8,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn PrintHyphens(mut y: i32) {
    let mut text: CArray<u8, 37> = zeroed();
    let mut i: i32 = 0;
    while i < 36 {
        text[i] = CHAR_HYPHEN;
        i += 1;
    }
    text[i] = EOS;
    y = y * 8 + 1;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(text.as_mut_ptr())
        },
        4,
        y as u8,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn TowerPrintStreak(str: crate::global::Link<u8>, mut num: u16, x1: u8, x2: u8, y: u8) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    if num > MAX_STREAK {
        num = MAX_STREAK;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_WinStreak),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn TowerPrintRecordStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let num: u16 = crate::gl!(
        (crate::save_blocks::save2()).frontier.towerRecordWinStreaks[battleMode][lvlMode]
    );
    TowerPrintStreak(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        num,
        x1,
        x2,
        y,
    );
}
fn TowerGetWinStreak(battleMode: u8, lvlMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TowerPrintPrevOrCurrentStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = TowerGetWinStreak(battleMode, lvlMode);
    match battleMode {
        1 => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_TOWER_DOUBLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_TOWER_DOUBLES_50);
            }
        }
        2 => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_TOWER_MULTIS_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_TOWER_MULTIS_50);
            }
        }
        3 => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_TOWER_LINK_MULTIS_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_TOWER_LINK_MULTIS_50);
            }
        }
        _ => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_TOWER_SINGLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_TOWER_SINGLES_50);
            }
        }
    }
    if isCurrent == TRUE {
        TowerPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            winStreak,
            x1,
            x2,
            y,
        );
    } else {
        TowerPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            winStreak,
            x1,
            x2,
            y,
        );
    }
}
fn ShowTowerResultsWindow(battleMode: u8) {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    if battleMode == FRONTIER_MODE_SINGLES as u8 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_SingleBattleRoomResults),
        );
    } else if battleMode == FRONTIER_MODE_DOUBLES as u8 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_DoubleBattleRoomResults),
        );
    } else if battleMode == FRONTIER_MODE_MULTIS as u8 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_MultiBattleRoomResults),
        );
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_LinkMultiBattleRoomResults),
        );
    }
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 2);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        16,
        49,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        16,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintHyphens(10);
    TowerPrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_50, 72, 132, 49);
    TowerPrintRecordStreak(battleMode, FRONTIER_LVL_50, 72, 132, 65);
    TowerPrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_OPEN, 72, 132, 97);
    TowerPrintRecordStreak(battleMode, FRONTIER_LVL_OPEN, 72, 132, 113);
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn DomeGetWinStreak(battleMode: u8, lvlMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PrintTwoStrings(
    str1: crate::global::Link<u8>,
    str2: crate::global::Loan<'_, u8>,
    num: u16,
    x1: u8,
    x2: u8,
    y: u8,
) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str1,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        str2.rom(),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn DomePrintPrevOrCurrentStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = DomeGetWinStreak(battleMode, lvlMode);
    match battleMode {
        1 => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_DOME_DOUBLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_DOME_DOUBLES_50);
            }
        }
        _ => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_DOME_SINGLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_DOME_SINGLES_50);
            }
        }
    }
    if isCurrent == TRUE {
        PrintTwoStrings(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            crate::global::Link::table(&crate::data::strings::gText_ClearStreak),
            winStreak,
            x1,
            x2,
            y,
        );
    } else {
        PrintTwoStrings(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            crate::global::Link::table(&crate::data::strings::gText_ClearStreak),
            winStreak,
            x1,
            x2,
            y,
        );
    }
}
fn ShowDomeResultsWindow(battleMode: u8) {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    if battleMode == FRONTIER_MODE_SINGLES as u8 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_SingleBattleTourneyResults),
        );
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_DoubleBattleTourneyResults),
        );
    }
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        8,
        33,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        8,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintHyphens(10);
    DomePrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_50, 64, 121, 33);
    PrintTwoStrings(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        crate::global::Link::table(&crate::data::strings::gText_ClearStreak),
        crate::gl!((crate::save_blocks::save2()).frontier.domeRecordWinStreaks[battleMode][0]),
        64,
        121,
        49,
    );
    PrintTwoStrings(
        crate::global::Link::table(&crate::data::strings::gText_Total),
        crate::global::Link::table(&crate::data::strings::gText_Championships),
        crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .domeTotalChampionships[battleMode][0]
        ),
        64,
        112,
        65,
    );
    DomePrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_OPEN, 64, 121, 97);
    PrintTwoStrings(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        crate::global::Link::table(&crate::data::strings::gText_ClearStreak),
        crate::gl!((crate::save_blocks::save2()).frontier.domeRecordWinStreaks[battleMode][1]),
        64,
        121,
        113,
    );
    PrintTwoStrings(
        crate::global::Link::table(&crate::data::strings::gText_Total),
        crate::global::Link::table(&crate::data::strings::gText_Championships),
        crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .domeTotalChampionships[battleMode][1]
        ),
        64,
        112,
        129,
    );
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn PalacePrintStreak(str: crate::global::Link<u8>, mut num: u16, x1: u8, x2: u8, y: u8) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    if num > MAX_STREAK {
        num = MAX_STREAK;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_WinStreak),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn PalacePrintRecordStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let num: u16 = crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .palaceRecordWinStreaks[battleMode][lvlMode]
    );
    PalacePrintStreak(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        num,
        x1,
        x2,
        y,
    );
}
fn PalaceGetWinStreak(battleMode: u8, lvlMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PalacePrintPrevOrCurrentStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = PalaceGetWinStreak(battleMode, lvlMode);
    match battleMode {
        1 => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_PALACE_DOUBLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_PALACE_DOUBLES_50);
            }
        }
        _ => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_PALACE_SINGLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_PALACE_SINGLES_50);
            }
        }
    }
    if isCurrent == TRUE {
        PalacePrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            winStreak,
            x1,
            x2,
            y,
        );
    } else {
        PalacePrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            winStreak,
            x1,
            x2,
            y,
        );
    }
}
fn ShowPalaceResultsWindow(battleMode: u8) {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    if battleMode == FRONTIER_MODE_SINGLES as u8 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_SingleBattleHallResults),
        );
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_DoubleBattleHallResults),
        );
    }
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 2);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        16,
        49,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        16,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintHyphens(10);
    PalacePrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_50, 72, 131, 49);
    PalacePrintRecordStreak(battleMode, FRONTIER_LVL_50, 72, 131, 65);
    PalacePrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_OPEN, 72, 131, 97);
    PalacePrintRecordStreak(battleMode, FRONTIER_LVL_OPEN, 72, 131, 113);
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn PikeGetWinStreak(lvlMode: u8) -> u16 {
    let winStreak: u16 = crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PikePrintCleared(
    str1: crate::global::Link<u8>,
    str2: crate::global::Loan<'_, u8>,
    num: u16,
    x1: u8,
    x2: u8,
    y: u8,
) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str1,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        str2.rom(),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn PikePrintPrevOrCurrentStreak(lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = PikeGetWinStreak(lvlMode);
    if lvlMode != FRONTIER_LVL_50 {
        isCurrent = IsWinStreakActive(STREAK_PIKE_OPEN);
    } else {
        isCurrent = IsWinStreakActive(STREAK_PIKE_50);
    }
    if isCurrent == TRUE {
        PrintTwoStrings(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            crate::global::Link::table(&crate::data::strings::gText_RoomsCleared),
            winStreak,
            x1,
            x2,
            y,
        );
    } else {
        PrintTwoStrings(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            crate::global::Link::table(&crate::data::strings::gText_RoomsCleared),
            winStreak,
            x1,
            x2,
            y,
        );
    }
}
fn ShowPikeResultsWindow() {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_BattleChoiceResults),
    );
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        8,
        33,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        8,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintHyphens(10);
    PikePrintPrevOrCurrentStreak(FRONTIER_LVL_50, 64, 114, 33);
    PikePrintCleared(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        crate::global::Link::table(&crate::data::strings::gText_RoomsCleared),
        crate::gl!((crate::save_blocks::save2()).frontier.pikeRecordStreaks[0]),
        64,
        114,
        49,
    );
    PikePrintCleared(
        crate::global::Link::table(&crate::data::strings::gText_Total),
        crate::global::Link::table(&crate::data::strings::gText_TimesCleared),
        crate::gl!((crate::save_blocks::save2()).frontier.pikeTotalStreaks[0]),
        64,
        114,
        65,
    );
    PikePrintPrevOrCurrentStreak(FRONTIER_LVL_OPEN, 64, 114, 97);
    PikePrintCleared(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        crate::global::Link::table(&crate::data::strings::gText_RoomsCleared),
        crate::gl!((crate::save_blocks::save2()).frontier.pikeRecordStreaks[1]),
        64,
        114,
        113,
    );
    PikePrintCleared(
        crate::global::Link::table(&crate::data::strings::gText_Total),
        crate::global::Link::table(&crate::data::strings::gText_TimesCleared),
        crate::gl!((crate::save_blocks::save2()).frontier.pikeTotalStreaks[1]),
        64,
        114,
        129,
    );
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn ArenaPrintStreak(str: crate::global::Link<u8>, mut num: u16, x1: u8, x2: u8, y: u8) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    if num > MAX_STREAK {
        num = MAX_STREAK;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_KOsInARow),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn ArenaPrintRecordStreak(lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let num: u16 = crate::gl!((crate::save_blocks::save2()).frontier.arenaRecordStreaks[lvlMode]);
    ArenaPrintStreak(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        num,
        x1,
        x2,
        y,
    );
}
fn ArenaGetWinStreak(lvlMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ArenaPrintPrevOrCurrentStreak(lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = ArenaGetWinStreak(lvlMode);
    if lvlMode != FRONTIER_LVL_50 {
        isCurrent = IsWinStreakActive(STREAK_ARENA_OPEN);
    } else {
        isCurrent = IsWinStreakActive(STREAK_ARENA_50);
    }
    if isCurrent == TRUE {
        ArenaPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            winStreak,
            x1,
            x2,
            y,
        );
    } else {
        ArenaPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            winStreak,
            x1,
            x2,
            y,
        );
    }
}
fn ShowArenaResultsWindow() {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    PrintHyphens(10);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_SetKOTourneyResults),
    );
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 2);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        16,
        49,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        16,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    ArenaPrintPrevOrCurrentStreak(FRONTIER_LVL_50, 72, 126, 49);
    ArenaPrintRecordStreak(FRONTIER_LVL_50, 72, 126, 65);
    ArenaPrintPrevOrCurrentStreak(FRONTIER_LVL_OPEN, 72, 126, 97);
    ArenaPrintRecordStreak(FRONTIER_LVL_OPEN, 72, 126, 113);
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn FactoryPrintStreak(
    str: crate::global::Link<u8>,
    mut num1: u16,
    num2: u16,
    x1: u8,
    x2: u8,
    x3: u8,
    y: u8,
) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    if num1 > MAX_STREAK {
        num1 = MAX_STREAK;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num1 as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_WinStreak),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num2 as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_TimesVar1),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x3,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn FactoryPrintRecordStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, x3: u8, y: u8) {
    let num1: u16 = crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .factoryRecordWinStreaks[battleMode][lvlMode]
    );
    let num2: u16 = crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .factoryRecordRentsCount[battleMode][lvlMode]
    );
    FactoryPrintStreak(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        num1,
        num2,
        x1,
        x2,
        x3,
        y,
    );
}
fn FactoryGetWinStreak(battleMode: u8, lvlMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn FactoryGetRentsCount(battleMode: u8, lvlMode: u8) -> u16 {
    let rents: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.factoryRentsCount[battleMode][lvlMode]);
    if rents > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return rents;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn FactoryPrintPrevOrCurrentStreak(battleMode: u8, lvlMode: u8, x1: u8, x2: u8, x3: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = FactoryGetWinStreak(battleMode, lvlMode);
    let rents: u16 = FactoryGetRentsCount(battleMode, lvlMode);
    match battleMode {
        1 => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_FACTORY_DOUBLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_FACTORY_DOUBLES_50);
            }
        }
        _ => {
            if lvlMode != FRONTIER_LVL_50 {
                isCurrent = IsWinStreakActive(STREAK_FACTORY_SINGLES_OPEN);
            } else {
                isCurrent = IsWinStreakActive(STREAK_FACTORY_SINGLES_50);
            }
        }
    }
    if isCurrent == TRUE {
        FactoryPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            winStreak,
            rents,
            x1,
            x2,
            x3,
            y,
        );
    } else {
        FactoryPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            winStreak,
            rents,
            x1,
            x2,
            x3,
            y,
        );
    }
}
fn ShowFactoryResultsWindow(battleMode: u8) {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    if battleMode == FRONTIER_MODE_SINGLES as u8 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_BattleSwapSingleResults),
        );
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_BattleSwapDoubleResults),
        );
    }
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        8,
        33,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_RentalSwap),
        152,
        33,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        8,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintHyphens(10);
    FactoryPrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_50, 8, 64, 158, 49);
    FactoryPrintRecordStreak(battleMode, FRONTIER_LVL_50, 8, 64, 158, 65);
    FactoryPrintPrevOrCurrentStreak(battleMode, FRONTIER_LVL_OPEN, 8, 64, 158, 113);
    FactoryPrintRecordStreak(battleMode, FRONTIER_LVL_OPEN, 8, 64, 158, 129);
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn PyramidPrintStreak(str: crate::global::Link<u8>, mut num: u16, x1: u8, x2: u8, y: u8) {
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x1,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
    if num > MAX_STREAK {
        num = MAX_STREAK;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_FloorsCleared),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x2,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn PyramidPrintRecordStreak(lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let num: u16 = crate::gl!((crate::save_blocks::save2()).frontier.pyramidRecordStreaks[lvlMode]);
    PyramidPrintStreak(
        crate::global::Link::table(&crate::data::strings::gText_Record),
        num,
        x1,
        x2,
        y,
    );
}
fn PyramidGetWinStreak(lvlMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PyramidPrintPrevOrCurrentStreak(lvlMode: u8, x1: u8, x2: u8, y: u8) {
    let mut isCurrent: u8 = 0;
    let winStreak: u16 = PyramidGetWinStreak(lvlMode);
    if lvlMode != FRONTIER_LVL_50 {
        isCurrent = IsWinStreakActive(STREAK_PYRAMID_OPEN);
    } else {
        isCurrent = IsWinStreakActive(STREAK_PYRAMID_50);
    }
    if isCurrent == TRUE {
        PyramidPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Current),
            winStreak,
            x1,
            x2,
            y,
        );
    } else {
        PyramidPrintStreak(
            crate::global::Link::table(&crate::data::strings::gText_Prev),
            winStreak,
            x1,
            x2,
            y,
        );
    }
}
fn ShowPyramidResultsWindow() {
    gRecordsWindowId.set(AddWindow(&*sFrontierResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_BattleQuestResults),
    );
    PrintAligned(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 2);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Lv502),
        8,
        49,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OpenLv),
        8,
        97,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintHyphens(10);
    PyramidPrintPrevOrCurrentStreak(FRONTIER_LVL_50, 64, 111, 49);
    PyramidPrintRecordStreak(FRONTIER_LVL_50, 64, 111, 65);
    PyramidPrintPrevOrCurrentStreak(FRONTIER_LVL_OPEN, 64, 111, 97);
    PyramidPrintRecordStreak(FRONTIER_LVL_OPEN, 64, 111, 113);
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
fn ShowLinkContestResultsWindow() {
    gRecordsWindowId.set(AddWindow(&*sLinkContestResultsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_LinkContestResults),
    );
    let mut x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        208,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    let mut str: crate::global::Loan<'_, u8> =
        { crate::global::Link::<u8>::table(&crate::data::strings::gText_1st) };
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str.rom(), 38) + 50;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x as u8,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::<u8>::table(&crate::data::strings::gText_2nd);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str.rom(), 38) + 88;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x as u8,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::<u8>::table(&crate::data::strings::gText_3rd);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str.rom(), 38) + 126;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x as u8,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::<u8>::table(&crate::data::strings::gText_4th);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str.rom(), 38) + 164;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        str,
        x as u8,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    x = 6;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Cool),
        x as u8,
        41,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Beauty),
        x as u8,
        57,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Cute),
        x as u8,
        73,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Smart),
        x as u8,
        89,
        TEXT_SKIP_DRAW,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Tough),
        x as u8,
        105,
        TEXT_SKIP_DRAW,
        None,
    );
    for i in 0..CONTEST_CATEGORIES_COUNT {
        for j in 0..CONTESTANT_COUNT {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::gl!((crate::save_blocks::save2()).contestLinkResults[i][j]) as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                4,
            );
            AddTextPrinterParameterized(
                gRecordsWindowId.get(),
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                j as u8 * 38 + 64,
                i as u8 * 16 + 41,
                TEXT_SKIP_DRAW,
                None,
            );
        }
    }
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
pub(crate) fn CheckPutFrontierTVShowOnAir() {
    let mut name: CArray<u8, 32> = zeroed();
    let lvlMode: i32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as i32;
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let battleMode: i32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as i32;
    match facility {
        0 => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
            ) > crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecordWinStreaks[battleMode][lvlMode]
            ) {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerRecordWinStreaks[battleMode]
                        [lvlMode] = crate::gl!(
                        (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
                    )
                );
                if battleMode == FRONTIER_MODE_LINK_MULTIS as i32 {
                    StringCopy(
                        crate::global::Loan::items(&mut name),
                        crate::global::View::of_cell(crate::gl!(
                            &gLinkPlayers[crate::gl!(gBattleScripting.multiplayerId) as i32 ^ 1]
                                .name[0]
                        )),
                    );
                    StripExtCtrlCodes(crate::global::Loan::items(&mut name));
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save2()).frontier.opponentNames[lvlMode][0]
                        )),
                        crate::global::Loan::items(&mut name).rom(),
                    );
                    SetTrainerId(
                        {
                            let gl_i0 = crate::gl!(gBattleScripting.multiplayerId) as i32 ^ 1;
                            crate::gl!(gLinkPlayers[gl_i0].trainerId)
                        },
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save2()).frontier.opponentTrainerIds[lvlMode][0]
                        )),
                    );
                }
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
                ) > 1
                    && ShouldAirFrontierTVShow() != 0
                {
                    match battleMode {
                        FRONTIER_MODE_SINGLES => {
                            TryPutFrontierTVShowOnAir(
                                crate::gl!(
                                    (crate::save_blocks::save2()).frontier.towerWinStreaks
                                        [battleMode][lvlMode]
                                ),
                                FRONTIER_SHOW_TOWER_SINGLES,
                            );
                        }
                        1 => {
                            TryPutFrontierTVShowOnAir(
                                crate::gl!(
                                    (crate::save_blocks::save2()).frontier.towerWinStreaks
                                        [battleMode][lvlMode]
                                ),
                                FRONTIER_SHOW_TOWER_DOUBLES,
                            );
                        }
                        2 => {
                            TryPutFrontierTVShowOnAir(
                                crate::gl!(
                                    (crate::save_blocks::save2()).frontier.towerWinStreaks
                                        [battleMode][lvlMode]
                                ),
                                FRONTIER_SHOW_TOWER_MULTIS,
                            );
                        }
                        3 => {
                            TryPutFrontierTVShowOnAir(
                                crate::gl!(
                                    (crate::save_blocks::save2()).frontier.towerWinStreaks
                                        [battleMode][lvlMode]
                                ),
                                FRONTIER_SHOW_TOWER_LINK_MULTIS,
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
        FRONTIER_FACILITY_DOME => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
            ) > crate::gl!(
                (crate::save_blocks::save2()).frontier.domeRecordWinStreaks[battleMode][lvlMode]
            ) {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeRecordWinStreaks[battleMode]
                        [lvlMode] = crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
                    )
                );
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
                ) > 1
                    && ShouldAirFrontierTVShow() != 0
                {
                    if battleMode == FRONTIER_MODE_SINGLES {
                        TryPutFrontierTVShowOnAir(
                            crate::gl!(
                                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode]
                                    [lvlMode]
                            ),
                            FRONTIER_SHOW_DOME_SINGLES,
                        );
                    } else {
                        TryPutFrontierTVShowOnAir(
                            crate::gl!(
                                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode]
                                    [lvlMode]
                            ),
                            FRONTIER_SHOW_DOME_DOUBLES,
                        );
                    }
                }
            }
        }
        FRONTIER_FACILITY_PALACE => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode]
            ) > crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .palaceRecordWinStreaks[battleMode][lvlMode]
            ) {
                crate::gl!(
                    (crate::save_blocks::save2())
                        .frontier
                        .palaceRecordWinStreaks[battleMode][lvlMode] = crate::gl!(
                        (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode]
                            [lvlMode]
                    )
                );
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode]
                ) > 1
                    && ShouldAirFrontierTVShow() != 0
                {
                    if battleMode == FRONTIER_MODE_SINGLES {
                        TryPutFrontierTVShowOnAir(
                            crate::gl!(
                                (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode]
                                    [lvlMode]
                            ),
                            FRONTIER_SHOW_PALACE_SINGLES,
                        );
                    } else {
                        TryPutFrontierTVShowOnAir(
                            crate::gl!(
                                (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode]
                                    [lvlMode]
                            ),
                            FRONTIER_SHOW_PALACE_DOUBLES,
                        );
                    }
                }
            }
        }
        FRONTIER_FACILITY_ARENA => {
            if crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode])
                > crate::gl!((crate::save_blocks::save2()).frontier.arenaRecordStreaks[lvlMode])
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.arenaRecordStreaks[lvlMode] =
                        crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode])
                );
                if crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode]) > 1
                    && ShouldAirFrontierTVShow() != 0
                {
                    TryPutFrontierTVShowOnAir(
                        crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode]),
                        FRONTIER_SHOW_ARENA,
                    );
                }
            }
        }
        FRONTIER_FACILITY_FACTORY => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode]
            ) > crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .factoryRecordWinStreaks[battleMode][lvlMode]
            ) {
                crate::gl!(
                    (crate::save_blocks::save2())
                        .frontier
                        .factoryRecordWinStreaks[battleMode][lvlMode] = crate::gl!(
                        (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode]
                            [lvlMode]
                    )
                );
                crate::gl!(
                    (crate::save_blocks::save2())
                        .frontier
                        .factoryRecordRentsCount[battleMode][lvlMode] = crate::gl!(
                        (crate::save_blocks::save2()).frontier.factoryRentsCount[battleMode]
                            [lvlMode]
                    )
                );
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode]
                ) > 1
                    && ShouldAirFrontierTVShow() != 0
                {
                    if battleMode == FRONTIER_MODE_SINGLES {
                        TryPutFrontierTVShowOnAir(
                            crate::gl!(
                                (crate::save_blocks::save2()).frontier.factoryWinStreaks
                                    [battleMode][lvlMode]
                            ),
                            FRONTIER_SHOW_FACTORY_SINGLES,
                        );
                    } else {
                        TryPutFrontierTVShowOnAir(
                            crate::gl!(
                                (crate::save_blocks::save2()).frontier.factoryWinStreaks
                                    [battleMode][lvlMode]
                            ),
                            FRONTIER_SHOW_FACTORY_DOUBLES,
                        );
                    }
                }
            }
        }
        FRONTIER_FACILITY_PIKE => {
            if crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode])
                > crate::gl!((crate::save_blocks::save2()).frontier.pikeRecordStreaks[lvlMode])
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.pikeRecordStreaks[lvlMode] =
                        crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode])
                );
                if crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode]) > 1
                    && ShouldAirFrontierTVShow() != 0
                {
                    TryPutFrontierTVShowOnAir(
                        crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode]),
                        FRONTIER_SHOW_PIKE,
                    );
                }
            }
        }
        FRONTIER_FACILITY_PYRAMID
            if crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
                > crate::gl!(
                    (crate::save_blocks::save2()).frontier.pyramidRecordStreaks[lvlMode]
                ) =>
        {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.pyramidRecordStreaks[lvlMode] =
                    crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
            );
            if crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]) > 1
                && ShouldAirFrontierTVShow() != 0
            {
                TryPutFrontierTVShowOnAir(
                    crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode]),
                    FRONTIER_SHOW_PYRAMID,
                );
            }
        }
        _ => {}
    }
}
pub(crate) fn Script_GetFrontierBrainStatus() {
    VarGet(VAR_FRONTIER_FACILITY);
    gSpecialVar_Result.set(GetFrontierBrainStatus() as u16);
}
pub fn GetFrontierBrainStatus() -> u8 {
    let mut status: i32 = FRONTIER_BRAIN_NOT_READY as i32;
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let battleMode: i32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as i32;
    let winStreakNoModifier: u16 = GetCurrentFacilityWinStreak() as u16;
    let winStreak: i32 =
        winStreakNoModifier as i32 + sFrontierBrainStreakAppearances[facility][3] as i32;
    if battleMode != FRONTIER_MODE_SINGLES {
        return FRONTIER_BRAIN_NOT_READY;
    }
    let symbolsCount: i32 = GetPlayerSymbolCountForFacility(facility as u8) as i32;
    match symbolsCount {
        0 | 1 => {
            if winStreak == sFrontierBrainStreakAppearances[facility][symbolsCount] as i32 {
                status = symbolsCount + 1;
            }
        }
        _ => {
            if winStreak == sFrontierBrainStreakAppearances[facility][0] as i32 {
                status = FRONTIER_BRAIN_STREAK as i32;
            } else if winStreak == sFrontierBrainStreakAppearances[facility][1] as i32 {
                status = FRONTIER_BRAIN_STREAK_LONG;
            } else if winStreak > sFrontierBrainStreakAppearances[facility][1] as i32
                && rem_i32(
                    winStreak - sFrontierBrainStreakAppearances[facility][1] as i32,
                    sFrontierBrainStreakAppearances[facility][2] as i32,
                ) == 0
            {
                status = FRONTIER_BRAIN_STREAK_LONG;
            }
        }
    }
    status as u8
}
pub fn CopyFrontierTrainerText(whichText: u8, mut trainerId: u16) {
    match whichText {
        FRONTIER_BEFORE_TEXT => {
            if trainerId == TRAINER_EREADER {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2())
                        .frontier
                        .ereaderTrainer
                        .greeting[0]
                )));
            } else if trainerId == TRAINER_FRONTIER_BRAIN {
                CopyFrontierBrainText(FALSE);
            } else if trainerId < FRONTIER_TRAINERS_COUNT {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(gFacilityTrainers.link().at(trainerId).r()).speechBefore[0]
                )));
            } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2()).frontier.towerRecords
                        [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                        .greeting[0]
                )));
            } else {
                BufferApprenticeChallengeText(
                    trainerId as u8 - TRAINER_RECORD_MIXING_APPRENTICE as u8,
                );
            }
        }
        FRONTIER_PLAYER_LOST_TEXT => {
            if trainerId == TRAINER_EREADER {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2())
                        .frontier
                        .ereaderTrainer
                        .farewellPlayerLost[0]
                )));
            } else if trainerId == TRAINER_FRONTIER_BRAIN {
                CopyFrontierBrainText(FALSE);
            } else if trainerId < FRONTIER_TRAINERS_COUNT {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(gFacilityTrainers.link().at(trainerId).r()).speechWin[0]
                )));
            } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
                if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                    FrontierSpeechToString(GetRecordedBattleEasyChatSpeech());
                } else {
                    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).frontier.towerRecords
                            [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                            .speechWon[0]
                    )));
                }
            } else {
                if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                    FrontierSpeechToString(GetRecordedBattleEasyChatSpeech());
                } else {
                    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).apprentices
                            [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                            .speechWon[0]
                    )));
                }
            }
        }
        FRONTIER_PLAYER_WON_TEXT => {
            if trainerId == TRAINER_EREADER {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2())
                        .frontier
                        .ereaderTrainer
                        .farewellPlayerWon[0]
                )));
            } else if trainerId == TRAINER_FRONTIER_BRAIN {
                CopyFrontierBrainText(TRUE);
            } else if trainerId < FRONTIER_TRAINERS_COUNT {
                FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                    &(gFacilityTrainers.link().at(trainerId).r()).speechLose[0]
                )));
            } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
                if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                    FrontierSpeechToString(GetRecordedBattleEasyChatSpeech());
                } else {
                    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).frontier.towerRecords
                            [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                            .speechLost[0]
                    )));
                }
            } else {
                if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                    trainerId = GetRecordedBattleApprenticeId() as u16;
                    FrontierSpeechToString(crate::global::Link::first(
                        &(*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                            &crate::data::apprentice::gApprentices,
                        ))[trainerId]
                            .speechLost,
                    ));
                } else {
                    trainerId = crate::gl!(
                        (crate::save_blocks::save2()).apprentices
                            [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                            .id()
                    ) as u16;
                    FrontierSpeechToString(crate::global::Link::first(
                        &(*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                            &crate::data::apprentice::gApprentices,
                        ))[trainerId]
                            .speechLost,
                    ));
                }
            }
        }
        _ => {}
    }
}
pub fn ResetWinStreaks() {
    crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags = 0);
    for battleMode in 0..(FRONTIER_MODE_COUNT as i32) {
        for lvlMode in 0..(FRONTIER_LVL_TENT as i32) {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode] = 0
            );
            if battleMode < FRONTIER_MODE_MULTIS as i32 {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode] = 0
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode] =
                        0
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode] =
                        0
                );
            }
            if battleMode == FRONTIER_MODE_SINGLES {
                crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode] = 0);
                crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode] = 0);
                crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode] = 0);
            }
        }
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) != 0 {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.challengeStatus = CHALLENGE_STATUS_SAVING
        );
    }
}
pub fn GetCurrentFacilityWinStreak() -> u32 {
    let lvlMode: i32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as i32;
    let battleMode: i32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as i32;
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    match facility {
        0 => {
            return crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
            ) as u32;
        }
        FRONTIER_FACILITY_DOME => {
            return crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
            ) as u32;
        }
        FRONTIER_FACILITY_PALACE => {
            return crate::gl!(
                (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode]
            ) as u32;
        }
        FRONTIER_FACILITY_ARENA => {
            return crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode])
                as u32;
        }
        FRONTIER_FACILITY_FACTORY => {
            return crate::gl!(
                (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode]
            ) as u32;
        }
        FRONTIER_FACILITY_PIKE => {
            return crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode])
                as u32;
        }
        FRONTIER_FACILITY_PYRAMID => {
            return crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
                as u32;
        }
        _ => {
            return 0;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ResetFrontierTrainerIds() {
    for i in 0..20i32 {
        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i] = 0xFFFF);
    }
}
pub(crate) fn IsTrainerFrontierBrain() {
    if gTrainerBattleOpponent_A.get() == TRAINER_FRONTIER_BRAIN {
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
pub fn GetPlayerSymbolCountForFacility(facility: u8) -> u8 {
    FlagGet(FLAG_SYS_TOWER_SILVER + facility as u16 * 2)
        + FlagGet(FLAG_SYS_TOWER_GOLD + facility as u16 * 2)
}
pub(crate) fn GiveBattlePoints() {
    let mut challengeNum: i32 = 0;
    let lvlMode: i32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as i32;
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let battleMode: i32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as i32;
    match facility {
        0 => {
            challengeNum = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
            ) as i32
                / 7;
        }
        FRONTIER_FACILITY_DOME => {
            challengeNum = crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
            ) as i32;
        }
        FRONTIER_FACILITY_PALACE => {
            challengeNum = crate::gl!(
                (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode]
            ) as i32
                / 7;
        }
        FRONTIER_FACILITY_ARENA => {
            challengeNum =
                crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode]) as i32
                    / 7;
        }
        FRONTIER_FACILITY_FACTORY => {
            challengeNum = crate::gl!(
                (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode]
            ) as i32
                / 7;
        }
        FRONTIER_FACILITY_PIKE => {
            challengeNum =
                crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode]) as i32
                    / 14;
        }
        FRONTIER_FACILITY_PYRAMID => {
            challengeNum =
                crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
                    as i32
                    / 7;
        }
        _ => {}
    }
    if challengeNum != 0 {
        challengeNum -= 1;
    }
    if challengeNum >= 30 {
        challengeNum = 29;
    }
    let mut points: i32 = sBattlePointAwards[challengeNum][facility][battleMode] as i32;
    if gTrainerBattleOpponent_A.get() == TRAINER_FRONTIER_BRAIN {
        points += 10;
    }
    crate::gl!((crate::save_blocks::save2()).frontier.battlePoints += points as u16);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        points,
        STR_CONV_MODE_LEFT_ALIGN,
        2,
    );
    if crate::gl!((crate::save_blocks::save2()).frontier.battlePoints) > MAX_BATTLE_FRONTIER_POINTS
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.battlePoints = MAX_BATTLE_FRONTIER_POINTS
        );
    }
    points = crate::gl!((crate::save_blocks::save2()).frontier.cardBattlePoints) as i32;
    points += sBattlePointAwards[challengeNum][facility][battleMode] as i32;
    IncrementDailyBattlePoints(sBattlePointAwards[challengeNum][facility][battleMode] as u16);
    if gTrainerBattleOpponent_A.get() == TRAINER_FRONTIER_BRAIN {
        points += 10;
        IncrementDailyBattlePoints(10);
    }
    if points > 0xFFFF {
        points = 0xFFFF;
    }
    crate::gl!((crate::save_blocks::save2()).frontier.cardBattlePoints = points as u16);
}
pub(crate) fn GetFacilitySymbolCount() {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    gSpecialVar_Result.set(GetPlayerSymbolCountForFacility(facility as u8) as u16);
}
pub(crate) fn GiveFacilitySymbol() {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    if GetPlayerSymbolCountForFacility(facility as u8) == 0 {
        FlagSet(FLAG_SYS_TOWER_SILVER + facility as u16 * 2);
    } else {
        FlagSet(FLAG_SYS_TOWER_GOLD + facility as u16 * 2);
    }
}
pub(crate) fn CheckBattleTypeFlag() {
    if gBattleTypeFlags.get() & gSpecialVar_0x8005.get() as u32 != 0 {
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
fn AppendCaughtBannedMonSpeciesName(species: u16, mut count: u8, numBannedMonsCaught: i32) -> u8 {
    if GetSetPokedexFlag(SpeciesToNationalPokedexNum(species), FLAG_GET_CAUGHT) != 0 {
        count += 1;
        match count {
            1 | 3 | 5 | 7 | 9 | 11 => {
                if numBannedMonsCaught == count as i32 {
                    StringAppend(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_SpaceAndSpace,
                        ),
                    );
                } else if numBannedMonsCaught > count as i32 {
                    StringAppend(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::battle_message::gText_CommaSpace),
                    );
                }
            }
            2 => {
                if count as i32 == numBannedMonsCaught {
                    StringAppend(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_SpaceAndSpace,
                        ),
                    );
                } else {
                    StringAppend(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::battle_message::gText_CommaSpace),
                    );
                }
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::battle_message::gText_NewLine),
                );
            }
            _ => {
                if count as i32 == numBannedMonsCaught {
                    StringAppend(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_SpaceAndSpace,
                        ),
                    );
                } else {
                    StringAppend(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::battle_message::gText_CommaSpace),
                    );
                }
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::battle_message::gText_LineBreak),
                );
            }
        }
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[species],
            ),
        );
    }
    count
}
fn AppendIfValid(
    species: u16,
    heldItem: u16,
    hp: u16,
    lvlMode: u8,
    monLevel: u8,
    speciesArray: crate::global::Loan<'_, u16>,
    itemsArray: crate::global::Loan<'_, u16>,
    mut count: crate::global::Loan<'_, u8>,
) {
    if species == SPECIES_EGG as u16 || species == SPECIES_NONE {
        return;
    }
    let mut i: i32 = 0;
    while gFrontierBannedSpecies[i] != 0xFFFF && gFrontierBannedSpecies[i] != species {
        i += 1;
    }
    if gFrontierBannedSpecies[i] != 0xFFFF {
        return;
    }
    if lvlMode == FRONTIER_LVL_50 && monLevel > FRONTIER_MAX_LEVEL_50 {
        return;
    }
    i = 0;
    while i < *count as i32 && *speciesArray.at(i) != species {
        i += 1;
    }
    if i != *count as i32 {
        return;
    }
    if heldItem != 0 {
        i = 0;
        while i < *count as i32 && *itemsArray.at(i) != heldItem {
            i += 1;
        }
        if i != *count as i32 {
            return;
        }
    }
    *speciesArray.at(*count) = species;
    *itemsArray.at(*count) = heldItem;
    *count += 1;
}
pub(crate) fn CheckPartyIneligibility() {
    let mut speciesArray: CArray<u16, 6> = zeroed();
    let mut itemArray: CArray<u16, 6> = zeroed();
    let mut monId: i32 = 0;
    let mut toChoose: i32 = 0;
    let mut count: u8 = 0;
    let battleMode: i32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as i32;
    match battleMode {
        FRONTIER_MODE_SINGLES => {
            toChoose = FRONTIER_PARTY_SIZE;
        }
        2 | 3 => {
            toChoose = FRONTIER_MULTI_PARTY_SIZE;
        }
        1 => {
            if VarGet(VAR_FRONTIER_FACILITY) == FRONTIER_FACILITY_TOWER {
                toChoose = FRONTIER_DOUBLES_PARTY_SIZE as i32;
            } else {
                toChoose = FRONTIER_PARTY_SIZE;
            }
        }
        _ => {}
    }
    let mut monIdLooper: i32 = 0;
    loop {
        monId = monIdLooper;
        count = 0;
        loop {
            let species: u16 =
                GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_SPECIES_OR_EGG) as u16;
            let heldItem: u16 =
                GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_HELD_ITEM) as u16;
            let level: u8 = GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_LEVEL) as u8;
            let hp: u16 = GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_HP) as u16;
            if VarGet(VAR_FRONTIER_FACILITY) == FRONTIER_FACILITY_PYRAMID as u16 {
                if heldItem == ITEM_NONE {
                    AppendIfValid(
                        species,
                        heldItem,
                        hp,
                        gSpecialVar_Result.get() as u8,
                        level,
                        crate::global::Loan::items(&mut speciesArray),
                        crate::global::Loan::items(&mut itemArray),
                        crate::global::Loan::of(&mut count),
                    );
                }
            } else {
                AppendIfValid(
                    species,
                    heldItem,
                    hp,
                    gSpecialVar_Result.get() as u8,
                    level,
                    crate::global::Loan::items(&mut speciesArray),
                    crate::global::Loan::items(&mut itemArray),
                    crate::global::Loan::of(&mut count),
                );
            }
            monId += 1;
            if monId >= PARTY_SIZE {
                monId = 0;
            }
            if monId == monIdLooper {
                break;
            }
        }
        monIdLooper += 1;
        if !(monIdLooper < PARTY_SIZE && (count as i32) < toChoose) {
            break;
        }
    }
    if (count as i32) < toChoose {
        let mut caughtBannedMons: i32 = 0;
        let mut species: i32 = gFrontierBannedSpecies[0] as i32;
        let mut i: i32 = 0;
        while species != 0xFFFF {
            if GetSetPokedexFlag(SpeciesToNationalPokedexNum(species as u16), FLAG_GET_CAUGHT) != 0
            {
                caughtBannedMons += 1;
            }
            i += 1;
            species = gFrontierBannedSpecies[i] as i32;
        }
        crate::gl!(gStringVar1[0] = EOS);
        gSpecialVar_0x8004.set(TRUE as u16);
        count = 0;
        i = 0;
        while gFrontierBannedSpecies[i] != 0xFFFF {
            count = AppendCaughtBannedMonSpeciesName(
                gFrontierBannedSpecies[i],
                count,
                caughtBannedMons,
            );
            i += 1;
        }
        if count == 0 {
            StringAppend(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::battle_message::gText_Space2),
            );
            StringAppend(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::battle_message::gText_Are),
            );
        } else {
            if count as i32 & 1 != 0 {
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::battle_message::gText_LineBreak),
                );
            } else {
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::battle_message::gText_Space2),
                );
            }
            StringAppend(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::battle_message::gText_Are2),
            );
        }
    } else {
        gSpecialVar_0x8004.set(FALSE as u16);
        crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .set_lvlMode(gSpecialVar_Result.get() as u8)
        );
    }
}
pub(crate) fn ValidateVisitingTrainer() {
    ValidateEReaderTrainer();
}
pub(crate) fn IncrementWinStreak() {
    let lvlMode: i32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as i32;
    let battleMode: i32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as i32;
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    match facility {
        0 => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
            ) < MAX_STREAK
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode] +=
                        1
                );
                if battleMode == FRONTIER_MODE_SINGLES {
                    SetGameStat(
                        GAME_STAT_BATTLE_TOWER_SINGLES_STREAK,
                        crate::gl!(
                            (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode]
                                [lvlMode]
                        ) as u32,
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.towerSinglesStreak = crate::gl!(
                            (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode]
                                [lvlMode]
                        )
                    );
                }
            }
        }
        FRONTIER_FACILITY_DOME => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
            ) < MAX_STREAK
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode] += 1
                );
            }
            if crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .domeTotalChampionships[battleMode][lvlMode]
            ) < MAX_STREAK
            {
                crate::gl!(
                    (crate::save_blocks::save2())
                        .frontier
                        .domeTotalChampionships[battleMode][lvlMode] += 1
                );
            }
        }
        FRONTIER_FACILITY_PALACE => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode]
            ) < MAX_STREAK
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.palaceWinStreaks[battleMode][lvlMode] +=
                        1
                );
            }
        }
        FRONTIER_FACILITY_ARENA => {
            if crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode])
                < MAX_STREAK
            {
                crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode] += 1);
            }
        }
        FRONTIER_FACILITY_FACTORY => {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode][lvlMode]
            ) < MAX_STREAK
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.factoryWinStreaks[battleMode]
                        [lvlMode] += 1
                );
            }
        }
        FRONTIER_FACILITY_PIKE => {
            if crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode])
                < MAX_STREAK
            {
                crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[lvlMode] += 1);
            }
        }
        FRONTIER_FACILITY_PYRAMID
            if crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode])
                < MAX_STREAK =>
        {
            crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[lvlMode] += 1);
        }
        _ => {}
    }
}
pub(crate) fn RestoreHeldItems() {
    let mut i: u8 = 0;
    while (i as i32)
        < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
            3
        } else {
            if 4 >= 2 { 4 } else { 2 }
        })
    {
        if crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) != 0 {
            let mut item: u16 = GetMonData3(
                crate::gl!(
                    &(crate::save_blocks::save1()).playerParty[crate::gl!(
                        (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                    ) as i32
                        - 1]
                ),
                MON_DATA_HELD_ITEM,
                crate::global::Link::NULL,
            ) as u16;
            SetMonData(
                crate::gl!(&gPlayerParty[i]),
                MON_DATA_HELD_ITEM,
                crate::global::Loan::of(&mut item).cast(),
            );
        }
        i += 1;
    }
}
pub(crate) fn SaveRecordBattle() {
    gSpecialVar_Result.set(MoveRecordedBattleToSaveData() as u16);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_disableRecordBattle(TRUE)
    );
}
pub(crate) fn BufferFrontierTrainerName() {
    match crate::ffi::gSpecialVar_0x8005.get() {
        0 => {
            GetFrontierTrainerName(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                gTrainerBattleOpponent_A.get(),
            );
        }
        1 => {
            GetFrontierTrainerName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                gTrainerBattleOpponent_A.get(),
            );
        }
        _ => {}
    }
}
pub(crate) fn ResetSketchedMoves() {
    let mut k: u8 = 0;
    let mut i: u8 = 0;
    while (i as i32)
        < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
            3
        } else {
            if 4 >= 2 { 4 } else { 2 }
        })
    {
        let monId: u16 =
            crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) - 1;
        if monId < PARTY_SIZE as u16 {
            for j in 0..(MAX_MON_MOVES as u8) {
                k = 0;
                while k < MAX_MON_MOVES as u8 {
                    if GetMonData3(
                        crate::gl!(
                            &(crate::save_blocks::save1()).playerParty[crate::gl!(
                                (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                            )
                                as i32
                                - 1]
                        ),
                        MON_DATA_MOVE1 + k as i32,
                        crate::global::Link::NULL,
                    ) == GetMonData3(
                        crate::gl!(&gPlayerParty[i]),
                        MON_DATA_MOVE1 + j as i32,
                        crate::global::Link::NULL,
                    ) {
                        break;
                    }
                    k += 1;
                }
                if k == MAX_MON_MOVES as u8 {
                    SetMonMoveSlot(crate::gl!(&gPlayerParty[i]), MOVE_SKETCH, j);
                }
            }
            crate::gl!(
                (gSaveBlock1Ptr.r()).playerParty[crate::gl!(
                    (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                ) as i32
                    - 1] = crate::gl!(gPlayerParty[i])
            );
        }
        i += 1;
    }
}
pub(crate) fn SetFacilityBrainObjectEvent() {
    SetFrontierBrainObjEventGfx(VarGet(VAR_FRONTIER_FACILITY) as u8);
}
fn Print1PRecord(
    position: i32,
    x: i32,
    y: i32,
    hallRecord: &crate::global::Global<RankingHall1P>,
    hallFacilityId: i32,
) {
    let mut text: CArray<u8, 32> = zeroed();
    let mut winStreak: u16 = 0;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 3>, 0>, _>(&crate::data::strings::gText_123Dot))
                [position],
        ),
        x as u8 * 8,
        8 * (y as u8 + 5 * position as u8) + 1,
        TEXT_SKIP_DRAW,
        None,
    );
    crate::gl!(hallRecord.name[7] = EOS);
    if crate::gl!(hallRecord.winStreak) != 0 {
        TVShowConvertInternationalString(
            crate::global::Loan::items(&mut text),
            crate::global::View::of_cell(crate::gl!(&hallRecord.name[0])),
            crate::gl!(hallRecord.language) as i32,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            (x as u8 + 2) * 8,
            8 * (y as u8 + 5 * position as u8) + 1,
            TEXT_SKIP_DRAW,
            None,
        );
        winStreak = crate::gl!(hallRecord.winStreak);
        if winStreak > MAX_STREAK {
            winStreak = MAX_STREAK;
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            winStreak as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            4,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sHallFacilityToRecordsText[hallFacilityId].rom(),
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                sHallFacilityToRecordsText[hallFacilityId].rom(),
                0xC8,
            ) as u8,
            8 * (y as u8 + 5 * position as u8) + 1,
            TEXT_SKIP_DRAW,
            None,
        );
    }
}
fn Print2PRecord(position: i32, x: i32, y: i32, hallRecord: &crate::global::Global<RankingHall2P>) {
    let mut text: CArray<u8, 32> = zeroed();
    let mut winStreak: u16 = 0;
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 3>, 0>, _>(&crate::data::strings::gText_123Dot))
                [position],
        ),
        x as u8 * 8,
        8 * (y as u8 + 5 * position as u8) + 1,
        TEXT_SKIP_DRAW,
        None,
    );
    if crate::gl!(hallRecord.winStreak) != 0 {
        crate::gl!(hallRecord.name1[7] = EOS);
        crate::gl!(hallRecord.name2[7] = EOS);
        TVShowConvertInternationalString(
            crate::global::Loan::items(&mut text),
            crate::global::View::of_cell(crate::gl!(&hallRecord.name1[0])),
            crate::gl!(hallRecord.language) as i32,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            (x as u8 + 2) * 8,
            8 * (y as u8 + 5 * position as u8 - 1) + 1,
            TEXT_SKIP_DRAW,
            None,
        );
        if IsStringJapanese(crate::global::Loan::to(crate::gl!(&hallRecord.name2[0]))) != 0 {
            TVShowConvertInternationalString(
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(text.as_mut_ptr())
                },
                crate::global::View::of_cell(crate::gl!(&hallRecord.name2[0])),
                LANGUAGE_JAPANESE as i32,
            );
        } else {
            StringCopy(
                unsafe {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    crate::global::Link::new(text.as_mut_ptr())
                },
                crate::global::View::of_cell(crate::gl!(&hallRecord.name2[0])),
            );
        }
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            (x as u8 + 4) * 8,
            8 * (y as u8 + 5 * position as u8 + 1) + 1,
            TEXT_SKIP_DRAW,
            None,
        );
        winStreak = crate::gl!(hallRecord.winStreak);
        if winStreak > MAX_STREAK {
            winStreak = MAX_STREAK;
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            winStreak as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            4,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sHallFacilityToRecordsText[9].rom(),
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                sHallFacilityToRecordsText[9].rom(),
                0xC8,
            ) as u8,
            8 * (y as u8 + 5 * position as u8) + 1,
            TEXT_SKIP_DRAW,
            None,
        );
    }
}
fn Fill1PRecords(dst: crate::global::Loan<'_, RankingHall1P>, hallFacilityId: i32, lvlMode: i32) {
    let mut record1P: CArray<RankingHall1P, 4> = zeroed();
    let playerHallRecords: crate::global::Loan<'_, PlayerHallRecords> = AllocZeroed(344).cast();
    GetPlayerHallRecords(playerHallRecords.r());
    let mut i: i32 = 0;
    while i < HALL_RECORDS_COUNT {
        record1P[i] =
            crate::gl!((crate::save_blocks::save2()).hallRecords1P[hallFacilityId][lvlMode][i]);
        i += 1;
    }
    record1P[3] = (*playerHallRecords).onePlayer[hallFacilityId][lvlMode];
    for i in 0..HALL_RECORDS_COUNT {
        let mut highestWinStreak: i32 = 0;
        let mut highestId: i32 = 0;
        for j in 0..4i32 {
            if record1P[j].winStreak as i32 > highestWinStreak {
                highestId = j;
                highestWinStreak = record1P[j].winStreak as i32;
            }
        }
        if record1P[3].winStreak as i32 >= highestWinStreak {
            highestId = HALL_RECORDS_COUNT;
        }
        *dst.at(i) = record1P[highestId];
        record1P[highestId].winStreak = 0;
    }
    Free(playerHallRecords.cast());
}
fn Fill2PRecords(dst: crate::global::Loan<'_, RankingHall2P>, lvlMode: i32) {
    let mut record2P: CArray<RankingHall2P, 4> = zeroed();
    let playerHallRecords: crate::global::Loan<'_, PlayerHallRecords> = AllocZeroed(344).cast();
    GetPlayerHallRecords(playerHallRecords.r());
    let mut i: i32 = 0;
    while i < HALL_RECORDS_COUNT {
        record2P[i] = crate::gl!((crate::save_blocks::save2()).hallRecords2P[lvlMode][i]);
        i += 1;
    }
    record2P[3] = (*playerHallRecords).twoPlayers[lvlMode];
    for i in 0..HALL_RECORDS_COUNT {
        let mut highestWinStreak: i32 = 0;
        let mut highestId: i32 = 0;
        for j in 0..HALL_RECORDS_COUNT {
            if record2P[j].winStreak as i32 > highestWinStreak {
                highestId = j;
                highestWinStreak = record2P[j].winStreak as i32;
            }
        }
        if record2P[3].winStreak as i32 >= highestWinStreak {
            highestId = HALL_RECORDS_COUNT;
        }
        *dst.at(i) = record2P[highestId];
        record2P[highestId].winStreak = 0;
    }
    Free(playerHallRecords.cast());
}
fn PrintHallRecords(hallFacilityId: i32, lvlMode: i32) {
    let mut records1P: CArray<RankingHall1P, 3> = zeroed();
    let mut records2P: CArray<RankingHall2P, 3> = zeroed();
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        sRecordsWindowChallengeTexts[hallFacilityId][0].rom(),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        sRecordsWindowChallengeTexts[hallFacilityId][1].rom(),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    let x: i32 = GetStringRightAlignXOffset(FONT_NORMAL as i32, sLevelModeText[lvlMode].rom(), 208);
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        sLevelModeText[lvlMode],
        x as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    if hallFacilityId == RANKING_HALL_TOWER_LINK {
        crate::gl!((crate::save_blocks::save2()).frontier.opponentNames[0][7] = EOS);
        crate::gl!((crate::save_blocks::save2()).frontier.opponentNames[1][7] = EOS);
        Fill2PRecords(crate::global::Loan::items(&mut records2P), lvlMode);
        for i in 0..HALL_RECORDS_COUNT {
            Print2PRecord(i, 1, 4, {
                /* SAFETY: a local, which `Print2PRecord` doesn't keep. */
                crate::global::cell(&raw mut records2P[i])
            });
        }
    } else {
        Fill1PRecords(
            crate::global::Loan::items(&mut records1P),
            hallFacilityId,
            lvlMode,
        );
        for i in 0..HALL_RECORDS_COUNT {
            Print1PRecord(
                i,
                1,
                4,
                {
                    /* SAFETY: a local, which `Print1PRecord` doesn't keep. */
                    crate::global::cell(&raw mut records1P[i])
                },
                hallFacilityId,
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn ShowRankingHallRecordsWindow() {
    gRecordsWindowId.set(AddWindow(&*sRankingHallRecordsWindowTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    PrintHallRecords(gSpecialVar_0x8005.get() as i32, FRONTIER_LVL_50 as i32);
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
#[unsafe(no_mangle)]
pub fn ScrollRankingHallRecordsWindow() {
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    PrintHallRecords(gSpecialVar_0x8005.get() as i32, FRONTIER_LVL_OPEN as i32);
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_GFX);
}
#[unsafe(no_mangle)]
pub fn ClearRankingHallRecords() {
    let mut emptyId: CArray<u8, 4> = CArray([0, 0, 0, 0]);
    for i in 0..HALL_FACILITIES_COUNT {
        for j in 0..FRONTIER_LVL_MODE_COUNT {
            for k in 0..HALL_RECORDS_COUNT {
                CopyTrainerId(
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).hallRecords1P[i][j][k].id[0]
                    )),
                    crate::global::Loan::items(&mut emptyId).rom(),
                );
                crate::gl!((crate::save_blocks::save2()).hallRecords1P[i][j][k].name[0] = EOS);
                crate::gl!((crate::save_blocks::save2()).hallRecords1P[i][j][k].winStreak = 0);
            }
        }
    }
    for j in 0..FRONTIER_LVL_MODE_COUNT {
        for k in 0..HALL_RECORDS_COUNT {
            CopyTrainerId(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2()).hallRecords2P[j][k].id1[0]
                )),
                crate::global::Loan::items(&mut emptyId).rom(),
            );
            CopyTrainerId(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2()).hallRecords2P[j][k].id2[0]
                )),
                crate::global::Loan::items(&mut emptyId).rom(),
            );
            crate::gl!((crate::save_blocks::save2()).hallRecords2P[j][k].name1[0] = EOS);
            crate::gl!((crate::save_blocks::save2()).hallRecords2P[j][k].name2[0] = EOS);
            crate::gl!((crate::save_blocks::save2()).hallRecords2P[j][k].winStreak = 0);
        }
    }
}
#[unsafe(no_mangle)]
pub fn SaveGameFrontier() {
    let monsParty: crate::global::Loan<'_, Pokemon> = AllocZeroed(600).cast();
    for i in 0..PARTY_SIZE {
        *monsParty.at(i) = crate::gl!(gPlayerParty[i]);
    }
    let i: i32 = gPlayerPartyCount.get() as i32;
    LoadPlayerParty();
    SetContinueGameWarpStatusToDynamicWarp();
    TrySavingData(SAVE_LINK);
    ClearContinueGameWarpStatus2();
    gPlayerPartyCount.set(i as u8);
    for i in 0..PARTY_SIZE {
        crate::gl!(gPlayerParty[i] = *monsParty.at(i));
    }
    Free(monsParty.cast());
}
pub fn GetFrontierBrainTrainerPicIndex() -> u8 {
    let mut facility: i32 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
        facility = GetRecordedBattleFrontierFacility() as i32;
    } else {
        facility = VarGet(VAR_FRONTIER_FACILITY) as i32;
    }
    (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [sFrontierBrainTrainerIds[facility]]
        .trainerPic
}
pub fn GetFrontierBrainTrainerClass() -> u8 {
    let mut facility: i32 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
        facility = GetRecordedBattleFrontierFacility() as i32;
    } else {
        facility = VarGet(VAR_FRONTIER_FACILITY) as i32;
    }
    (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [sFrontierBrainTrainerIds[facility]]
        .trainerClass
}
pub fn CopyFrontierBrainTrainerName(dst: crate::global::Loan<'_, u8>) {
    let mut facility: i32 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
        facility = GetRecordedBattleFrontierFacility() as i32;
    } else {
        facility = VarGet(VAR_FRONTIER_FACILITY) as i32;
    }
    let mut i: i32 = 0;
    while i < PLAYER_NAME_LENGTH {
        *dst.at(i) =
            (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
                [sFrontierBrainTrainerIds[facility]]
                .trainerName[i];
        i += 1;
    }
    *dst.at(i) = EOS;
}
pub fn IsFrontierBrainFemale() -> u8 {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    sFrontierBrainObjEventGfx[facility][1]
}
pub fn SetFrontierBrainObjEventGfx_2() {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    VarSet(
        VAR_OBJ_GFX_ID_0,
        sFrontierBrainObjEventGfx[facility][0] as u16,
    );
}
pub fn CreateFrontierBrainPokemon() {
    let mut j: i32 = 0;
    let mut selectedMonBits: i32 = 0;
    let mut friendship: u8 = 0;
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let symbol: i32 = GetFronterBrainSymbol();
    if facility == FRONTIER_FACILITY_DOME {
        selectedMonBits =
            GetDomeTrainerSelectedMons(TrainerIdToDomeTournamentId(TRAINER_FRONTIER_BRAIN) as u16);
    } else {
        selectedMonBits = 7;
    }
    ZeroEnemyPartyMons();
    let mut monPartyId: i32 = 0;
    let monLevel: i32 = SetFacilityPtrsGetLevel() as i32;
    for i in 0..FRONTIER_PARTY_SIZE {
        'l1: {
            if selectedMonBits & 1 == 0 {
                break 'l1;
            }
            loop {
                loop {
                    j = Random() as i32 | (Random() as i32) << 16;
                    if IsShinyOtIdPersonality(FRONTIER_BRAIN_OTID, j as u32) == 0 {
                        break;
                    }
                }
                if sFrontierBrainsMons[facility][symbol][i].nature
                    == GetNatureFromPersonality(j as u32)
                {
                    break;
                }
            }
            CreateMon(
                crate::gl!(&gEnemyParty[monPartyId]),
                sFrontierBrainsMons[facility][symbol][i].species,
                monLevel as u8,
                sFrontierBrainsMons[facility][symbol][i].fixedIV,
                TRUE,
                j as u32,
                OT_ID_PRESET,
                FRONTIER_BRAIN_OTID,
            );
            SetMonData(crate::gl!(&gEnemyParty[monPartyId]), MON_DATA_HELD_ITEM, {
                crate::global::Rom::of(&sFrontierBrainsMons[facility][symbol][i].heldItem)
                    .link()
                    .cast()
            });
            j = 0;
            while j < NUM_STATS {
                SetMonData(crate::gl!(&gEnemyParty[monPartyId]), MON_DATA_HP_EV + j, {
                    crate::global::Rom::of(&sFrontierBrainsMons[facility][symbol][i].evs[j])
                        .link()
                        .cast()
                });
                j += 1;
            }
            friendship = MAX_FRIENDSHIP;
            for j in 0..MAX_MON_MOVES {
                SetMonMoveSlot(
                    crate::gl!(&gEnemyParty[monPartyId]),
                    sFrontierBrainsMons[facility][symbol][i].moves[j],
                    j as u8,
                );
                if sFrontierBrainsMons[facility][symbol][i].moves[j] == MOVE_FRUSTRATION {
                    friendship = 0;
                }
            }
            SetMonData(
                crate::gl!(&gEnemyParty[monPartyId]),
                MON_DATA_FRIENDSHIP,
                crate::global::Loan::of(&mut friendship).cast(),
            );
            CalculateMonStats(crate::gl!(&gEnemyParty[monPartyId]));
            monPartyId += 1;
        }
        selectedMonBits >>= 1;
    }
}
pub fn GetFrontierBrainMonSpecies(monId: u8) -> u16 {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let symbol: i32 = GetFronterBrainSymbol();
    sFrontierBrainsMons[facility][symbol][monId].species
}
pub fn SetFrontierBrainObjEventGfx(facility: u8) {
    gTrainerBattleOpponent_A.set(TRAINER_FRONTIER_BRAIN);
    VarSet(
        VAR_OBJ_GFX_ID_0,
        sFrontierBrainObjEventGfx[facility][0] as u16,
    );
}
pub fn GetFrontierBrainMonMove(monId: u8, moveSlotId: u8) -> u16 {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let symbol: i32 = GetFronterBrainSymbol();
    sFrontierBrainsMons[facility][symbol][monId].moves[moveSlotId]
}
pub fn GetFrontierBrainMonNature(monId: u8) -> u8 {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let symbol: i32 = GetFronterBrainSymbol();
    sFrontierBrainsMons[facility][symbol][monId].nature
}
pub fn GetFrontierBrainMonEvs(monId: u8, evStatId: u8) -> u8 {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let symbol: i32 = GetFronterBrainSymbol();
    sFrontierBrainsMons[facility][symbol][monId].evs[evStatId]
}
pub fn GetFronterBrainSymbol() -> i32 {
    let facility: i32 = VarGet(VAR_FRONTIER_FACILITY) as i32;
    let mut symbol: i32 = GetPlayerSymbolCountForFacility(facility as u8) as i32;
    if symbol == 2 {
        let winStreak: u16 = GetCurrentFacilityWinStreak() as u16;
        if winStreak as i32 + sFrontierBrainStreakAppearances[facility][3] as i32
            == sFrontierBrainStreakAppearances[facility][0] as i32
        {
            symbol = 0;
        } else if winStreak as i32 + sFrontierBrainStreakAppearances[facility][3] as i32
            == sFrontierBrainStreakAppearances[facility][1] as i32
        {
            symbol = 1;
        } else if winStreak as i32 + sFrontierBrainStreakAppearances[facility][3] as i32
            > sFrontierBrainStreakAppearances[facility][1] as i32
            && rem_i32(
                winStreak as i32 + sFrontierBrainStreakAppearances[facility][3] as i32
                    - sFrontierBrainStreakAppearances[facility][1] as i32,
                sFrontierBrainStreakAppearances[facility][2] as i32,
            ) == 0
        {
            symbol = 1;
        }
    }
    symbol
}
fn CopyFrontierBrainText(playerWonText: u8) {
    let mut facility: i32 = 0;
    let mut symbol: i32 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
        facility = GetRecordedBattleFrontierFacility() as i32;
        symbol = GetRecordedBattleFronterBrainSymbol() as i32;
    } else {
        facility = VarGet(VAR_FRONTIER_FACILITY) as i32;
        symbol = GetFronterBrainSymbol();
    }
    match playerWonText {
        FALSE => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                (*sFrontierBrainPlayerLostTexts[symbol].at(facility)).rom(),
            );
        }
        TRUE => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                (*sFrontierBrainPlayerWonTexts[symbol].at(facility)).rom(),
            );
        }
        _ => {}
    }
}
