//! Translated from `src/recorded_battle.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gGameLanguage;
use crate::agb_main::gMain;
use crate::battle_anim_mons::GetBattlerSide;
use crate::battle_main::{
    CB2_InitBattle, CB2_QuitRecordedBattle, gActiveBattler, gBattleMons, gBattleOutcome,
    gBattleResources, gBattleStruct, gBattleTypeFlags, gBattlersCount, gDisableStructs,
};
use crate::battle_main::{gBattlerPartyIndexes, gChosenMoveByBattler};
use crate::battle_setup::{gPartnerTrainerId, gTrainerBattleOpponent_A, gTrainerBattleOpponent_B};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::VarGet;
use crate::ffi::gSpecialVar_Result;
use crate::frontier_util::GetFronterBrainSymbol;
use crate::link::{GetLinkPlayerCount, GetMultiplayerId, gLinkPlayers};
use crate::palette::{BeginNormalPaletteFade, ResetPaletteFadeControl};
use crate::pokemon::{
    GetMonData3, PlayMapChosenOrBattleBGM, SetMonData, ZeroEnemyPartyMons, ZeroPlayerPartyMons,
    gEnemyParty, gPlayerParty,
};
use crate::save::{TryReadSpecialSaveSector, TryWriteSpecialSaveSector};
use crate::sprite::{AnimateSprites, BuildOamBuffer};
use crate::string_util::StringCopy;
use crate::string_util::{ConvertInternationalString, StripExtCtrlCodes};
use crate::task::{DestroyTask, RunTasks};
use crate::task::{task_get, task_set};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::CalcByteArraySum;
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
// The C's names for task and sprite data slots.
const tFramesToWait: usize = 0;

/// `struct PlayerInfo`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerInfo {
    pub trainerId: u32,
    pub name: CArray<u8, 8>,
    pub gender: u8,
    pub battler: u16,
    pub language: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PlayerInfo {}

unsafe impl Sync for PlayerInfo {}

/// `struct RecordedBattleSave`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordedBattleSave {
    pub playerParty: CArray<Pokemon, 6>,
    pub opponentParty: CArray<Pokemon, 6>,
    pub playersName: CArray<CArray<u8, 8>, 4>,
    pub playersGender: CArray<u8, 4>,
    pub playersTrainerId: CArray<u32, 4>,
    pub playersLanguage: CArray<u8, 4>,
    pub rngSeed: u32,
    pub battleFlags: u32,
    pub playersBattlers: CArray<u8, 4>,
    pub opponentA: u16,
    pub opponentB: u16,
    pub partnerId: u16,
    pub multiplayerId: u16,
    pub lvlMode: u8,
    pub frontierFacility: u8,
    pub frontierBrainSymbol: u8,
    bits_1279: u8,
    pub AI_scripts: u32,
    pub recordMixFriendName: CArray<u8, 8>,
    pub recordMixFriendClass: u8,
    pub apprenticeId: u8,
    pub easyChatSpeech: CArray<u16, 6>,
    pub recordMixFriendLanguage: u8,
    pub apprenticeLanguage: u8,
    pub battleRecord: CArray<CArray<u8, 664>, 4>,
    pub checksum: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RecordedBattleSave {}

impl RecordedBattleSave {
    #[inline(always)]
    pub fn battleScene(&self) -> u8 {
        ((self.bits_1279 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_battleScene(&mut self, v: u8) {
        self.bits_1279 = (self.bits_1279 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn textSpeed(&self) -> u8 {
        ((self.bits_1279 as u32 >> 1) & 0x7) as u8
    }
    #[inline(always)]
    pub fn set_textSpeed(&mut self, v: u8) {
        self.bits_1279 = (self.bits_1279 & !(0x7 << 1)) | ((v & 0x7) << 1);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for RecordedBattleSave {}

unsafe impl Sync for RecordedBattleSave {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PlayerInfo>() == 20);
    assert!(offset_of!(PlayerInfo, trainerId) == 0);
    assert!(offset_of!(PlayerInfo, name) == 4);
    assert!(offset_of!(PlayerInfo, gender) == 12);
    assert!(offset_of!(PlayerInfo, battler) == 14);
    assert!(offset_of!(PlayerInfo, language) == 16);
    assert!(size_of::<RecordedBattleSave>() == 3968);
    assert!(offset_of!(RecordedBattleSave, playerParty) == 0);
    assert!(offset_of!(RecordedBattleSave, opponentParty) == 600);
    assert!(offset_of!(RecordedBattleSave, playersName) == 1200);
    assert!(offset_of!(RecordedBattleSave, playersGender) == 1232);
    assert!(offset_of!(RecordedBattleSave, playersTrainerId) == 1236);
    assert!(offset_of!(RecordedBattleSave, playersLanguage) == 1252);
    assert!(offset_of!(RecordedBattleSave, rngSeed) == 1256);
    assert!(offset_of!(RecordedBattleSave, battleFlags) == 1260);
    assert!(offset_of!(RecordedBattleSave, playersBattlers) == 1264);
    assert!(offset_of!(RecordedBattleSave, opponentA) == 1268);
    assert!(offset_of!(RecordedBattleSave, opponentB) == 1270);
    assert!(offset_of!(RecordedBattleSave, partnerId) == 1272);
    assert!(offset_of!(RecordedBattleSave, multiplayerId) == 1274);
    assert!(offset_of!(RecordedBattleSave, lvlMode) == 1276);
    assert!(offset_of!(RecordedBattleSave, frontierFacility) == 1277);
    assert!(offset_of!(RecordedBattleSave, frontierBrainSymbol) == 1278);
    assert!(offset_of!(RecordedBattleSave, bits_1279) == 1279);
    assert!(offset_of!(RecordedBattleSave, AI_scripts) == 1280);
    assert!(offset_of!(RecordedBattleSave, recordMixFriendName) == 1284);
    assert!(offset_of!(RecordedBattleSave, recordMixFriendClass) == 1292);
    assert!(offset_of!(RecordedBattleSave, apprenticeId) == 1293);
    assert!(offset_of!(RecordedBattleSave, easyChatSpeech) == 1294);
    assert!(offset_of!(RecordedBattleSave, recordMixFriendLanguage) == 1306);
    assert!(offset_of!(RecordedBattleSave, apprenticeLanguage) == 1307);
    assert!(offset_of!(RecordedBattleSave, battleRecord) == 1308);
    assert!(offset_of!(RecordedBattleSave, checksum) == 3964);
};

const ACTION_MOVE_CHANGE: u8 = 6;
const BATTLER_RECORD_SIZE: i32 = 664;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gRecordedBattleRngSeed: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBattlePalaceMoveSelectionRngValue: crate::global::Global<u32> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleRecords: crate::global::Global<Aligned<CArray<CArray<u8, 664>, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattlerRecordSizes: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattlerPrevRecordSizes: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattlerSavedRecordSizes: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sRecordMode: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sLvlMode: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFrontierFacility: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFrontierBrainSymbol: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCallback2_AfterRecordedBattle: crate::global::Global<Option<fn()>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gRecordedBattleMultiplayerId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFrontierPassFlag: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleScene: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTextSpeed: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleFlags: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAI_Scripts: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavedPlayerParty: crate::global::Global<CArray<Pokemon, 6>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavedOpponentParty: crate::global::Global<CArray<Pokemon, 6>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlayerMonMoves: crate::global::Global<Aligned<CArray<CArray<u16, 4>, 2>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlayers: crate::global::Global<CArray<PlayerInfo, 4>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sIsPlaybackFinished: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sRecordMixFriendName: crate::global::Global<Aligned<CArray<u8, 8>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sRecordMixFriendClass: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sApprenticeId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sEasyChatSpeech: crate::global::Global<Aligned<CArray<u16, 6>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleOutcome: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sRecordMixFriendLanguage: crate::global::Global<u8> =
    crate::global::Global::new(0);
pub(crate) static sApprenticeLanguage: crate::global::Global<u8> = crate::global::Global::new(0);

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}

pub fn RecordedBattle_Init(mode: u8) {
    sRecordMode.set(mode);
    sIsPlaybackFinished.set(FALSE);
    for i in 0..(MAX_BATTLERS_COUNT as i32) {
        crate::gl!(sBattlerRecordSizes[i] = 0);
        crate::gl!(sBattlerPrevRecordSizes[i] = 0);
        crate::gl!(sBattlerSavedRecordSizes[i] = 0);
        if mode == B_RECORD_MODE_RECORDING {
            for j in 0..BATTLER_RECORD_SIZE {
                crate::gl!(sBattleRecords[i][j] = 0xFF);
            }
            sBattleFlags.set(gBattleTypeFlags.get());
            sAI_Scripts.set(crate::gl!(
                (crate::gl!((gBattleResources.r()).ai).r()).aiFlags
            ));
        }
    }
}
pub fn RecordedBattle_SetTrainerInfo() {
    if sRecordMode.get() == B_RECORD_MODE_RECORDING {
        gRecordedBattleRngSeed.set(
            crate::global::Loan::to(&crate::random::gRngValue)
                .cast::<u32>()
                .read(),
        );
        sFrontierFacility.set(VarGet(VAR_FRONTIER_FACILITY) as u8);
        sFrontierBrainSymbol.set(GetFronterBrainSymbol() as u8);
    } else if sRecordMode.get() == B_RECORD_MODE_PLAYBACK {
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::random::gRngValue.as_ptr().cast::<u32>()) = gRecordedBattleRngSeed.get()
        };
    }
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0 {
        let mut text: CArray<u8, 30> = zeroed();
        gRecordedBattleMultiplayerId.set(GetMultiplayerId());
        let linkPlayersCount: u8 = GetLinkPlayerCount();
        for i in 0..MAX_LINK_PLAYERS {
            crate::gl!(sPlayers[i].trainerId = crate::gl!(gLinkPlayers[i].trainerId));
            crate::gl!(sPlayers[i].gender = crate::gl!(gLinkPlayers[i].gender));
            crate::gl!(sPlayers[i].battler = crate::gl!(gLinkPlayers[i].id));
            crate::gl!(sPlayers[i].language = crate::gl!(gLinkPlayers[i].language));
            if i < linkPlayersCount as i32 {
                StringCopy(
                    crate::global::Loan::items(&mut text),
                    crate::global::View::of_cell(crate::gl!(&gLinkPlayers[i].name[0])),
                );
                StripExtCtrlCodes(crate::global::Loan::items(&mut text));
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&sPlayers[i].name[0])),
                    crate::global::Loan::items(&mut text).rom(),
                );
            } else {
                for j in 0..8i32 {
                    crate::gl!(sPlayers[i].name[j] = crate::gl!(gLinkPlayers[i].name[j]));
                }
            }
        }
    } else {
        crate::gl!(
            sPlayers[0].trainerId = crate::gl!((crate::save_blocks::save2()).playerTrainerId[0])
                as u32
                | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32) << 8
                | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32) << 16
                | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32) << 24
        );
        crate::gl!(sPlayers[0].gender = crate::gl!((crate::save_blocks::save2()).playerGender));
        crate::gl!(sPlayers[0].battler = 0);
        crate::gl!(sPlayers[0].language = gGameLanguage as u16);
        for i in 0..8i32 {
            crate::gl!(
                sPlayers[0].name[i] = crate::gl!((crate::save_blocks::save2()).playerName[i])
            );
        }
    }
}
pub fn RecordedBattle_SetBattlerAction(battler: u8, action: u8) {
    if crate::gl!(sBattlerRecordSizes[battler]) < BATTLER_RECORD_SIZE as u16
        && sRecordMode.get() != B_RECORD_MODE_PLAYBACK
    {
        crate::gl!(
            sBattleRecords[battler][{
                let t1 = crate::gl!(sBattlerRecordSizes[battler]);
                crate::gl!(sBattlerRecordSizes[battler] += 1);
                t1
            }] = action
        );
    }
}
pub fn RecordedBattle_ClearBattlerAction(battler: u8, bytesToClear: u8) {
    for i in 0..(bytesToClear as i32) {
        crate::gl!(sBattlerRecordSizes[battler] -= 1);
        crate::gl!(sBattleRecords[battler][crate::gl!(sBattlerRecordSizes[battler])] = 0xFF);
        if crate::gl!(sBattlerRecordSizes[battler]) == 0 {
            break;
        }
    }
}
pub fn RecordedBattle_GetBattlerAction(battler: u8) -> u8 {
    if crate::gl!(sBattlerRecordSizes[battler]) >= BATTLER_RECORD_SIZE as u16
        || crate::gl!(sBattleRecords[battler][crate::gl!(sBattlerRecordSizes[battler])]) == 0xFF
    {
        gSpecialVar_Result.set(
            ({
                gBattleOutcome.set(B_OUTCOME_PLAYER_TELEPORTED);
                gBattleOutcome.get()
            }) as u16,
        );
        ResetPaletteFadeControl();
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        SetMainCallback2(Some(CB2_QuitRecordedBattle));
        return B_ACTION_NONE;
    } else {
        return crate::gl!(
            sBattleRecords[battler][{
                let t1 = crate::gl!(sBattlerRecordSizes[battler]);
                crate::gl!(sBattlerRecordSizes[battler] += 1);
                t1
            }]
        );
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetRecordedBattleMode() -> u8 {
    sRecordMode.get()
}
pub fn RecordedBattle_BufferNewBattlerData(dst: crate::global::Loan<'_, u8>) -> u8 {
    let mut j: u8 = 0;
    let mut idx: u8 = 0;
    for i in 0..MAX_BATTLERS_COUNT {
        if crate::gl!(sBattlerRecordSizes[i]) != crate::gl!(sBattlerPrevRecordSizes[i]) {
            *dst.at({
                let t1 = idx;
                idx += 1;
                t1
            }) = i;
            *dst.at({
                let t2 = idx;
                idx += 1;
                t2
            }) = crate::gl!(sBattlerRecordSizes[i]) as u8
                - crate::gl!(sBattlerPrevRecordSizes[i]) as u8;
            j = 0;
            while (j as i32)
                < crate::gl!(sBattlerRecordSizes[i]) as i32
                    - crate::gl!(sBattlerPrevRecordSizes[i]) as i32
            {
                *dst.at({
                    let t3 = idx;
                    idx += 1;
                    t3
                }) = crate::gl!(
                    sBattleRecords[i][crate::gl!(sBattlerPrevRecordSizes[i]) as i32 + j as i32]
                );
                j += 1;
            }
            crate::gl!(sBattlerPrevRecordSizes[i] = crate::gl!(sBattlerRecordSizes[i]));
        }
    }
    idx
}
pub fn RecordedBattle_RecordAllBattlerData(src: crate::global::Loan<'_, u8>) {
    let mut idx: u8 = 2;
    let mut size: u8 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0 {
        return;
    }
    let mut i: i32 = 0;
    while i < GetLinkPlayerCount() as i32 {
        if crate::gl!(gLinkPlayers[i].version) as i32 & 0xFF != VERSION_EMERALD as i32 {
            return;
        }
        i += 1;
    }
    if gBattleTypeFlags.get() & BATTLE_TYPE_IS_MASTER == 0 {
        size = *src;
        while size != 0 {
            let battler: u8 = GetNextRecordedDataByte(
                src,
                crate::global::Loan::of(&mut idx),
                crate::global::Loan::of(&mut size),
            );
            let numActions: u8 = GetNextRecordedDataByte(
                src,
                crate::global::Loan::of(&mut idx),
                crate::global::Loan::of(&mut size),
            );
            for i in 0..(numActions as i32) {
                crate::gl!(
                    sBattleRecords[battler][{
                        let t1 = crate::gl!(sBattlerSavedRecordSizes[battler]);
                        crate::gl!(sBattlerSavedRecordSizes[battler] += 1);
                        t1
                    }] = GetNextRecordedDataByte(
                        src,
                        crate::global::Loan::of(&mut idx),
                        crate::global::Loan::of(&mut size),
                    )
                );
            }
        }
    }
}
fn GetNextRecordedDataByte(
    data: crate::global::Loan<'_, u8>,
    mut idx: crate::global::Loan<'_, u8>,
    mut size: crate::global::Loan<'_, u8>,
) -> u8 {
    *size -= 1;
    *data.at({
        let t1 = *idx;
        *idx += 1;
        t1
    })
}
pub fn CanCopyRecordedBattleSaveData() -> u32 {
    let dst: crate::global::Loan<'_, RecordedBattleSave> = AllocZeroed(3968).cast();
    let ret: u32 = CopyRecordedBattleFromSave(dst.r());
    Free(dst.cast());
    ret
}
fn IsRecordedBattleSaveValid(save: crate::global::Loan<'_, RecordedBattleSave>) -> u32 {
    if (*save).battleFlags == 0 {
        return FALSE as u32;
    }
    if (*save).battleFlags & BATTLE_TYPE_RECORDED_INVALID != 0 {
        return FALSE as u32;
    }
    if CalcByteArraySum(save.rom().cast(), 3964) != (*save).checksum {
        return FALSE as u32;
    }
    TRUE as u32
}
fn RecordedBattleToSave(
    battleSave: crate::global::Loan<'_, RecordedBattleSave>,
    mut saveSector: crate::global::Loan<'_, RecordedBattleSave>,
) -> u32 {
    crate::c::fill(saveSector.cast::<u8>(), 0, SECTOR_SIZE);
    crate::c::copy(saveSector.cast::<u8>(), battleSave.cast::<u8>(), 3968);
    (*saveSector).checksum = CalcByteArraySum(saveSector.rom().cast(), 3964);
    if TryWriteSpecialSaveSector(SECTOR_ID_RECORDED_BATTLE, saveSector.cast())
        != SAVE_STATUS_OK as u32
    {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn MoveRecordedBattleToSaveData() -> u32 {
    let mut ret: u32 = 0;
    let mut saveAttempts: u8 = 0;
    let mut battleSave: crate::global::Loan<'_, RecordedBattleSave> = AllocZeroed(3968).cast();
    let savSection: crate::global::Loan<'_, RecordedBattleSave> = AllocZeroed(SECTOR_SIZE).cast();
    for i in 0..PARTY_SIZE {
        (*battleSave).playerParty[i] = crate::gl!(sSavedPlayerParty[i]);
        (*battleSave).opponentParty[i] = crate::gl!(sSavedOpponentParty[i]);
    }
    let mut i: i32 = 0;
    while i < MAX_LINK_PLAYERS {
        for j in 0..8i32 {
            (*battleSave).playersName[i][j] = crate::gl!(sPlayers[i].name[j]);
        }
        (*battleSave).playersGender[i] = crate::gl!(sPlayers[i].gender);
        (*battleSave).playersLanguage[i] = crate::gl!(sPlayers[i].language) as u8;
        (*battleSave).playersBattlers[i] = crate::gl!(sPlayers[i].battler) as u8;
        (*battleSave).playersTrainerId[i] = crate::gl!(sPlayers[i].trainerId);
        i += 1;
    }
    (*battleSave).rngSeed = gRecordedBattleRngSeed.get();
    if sBattleFlags.get() & BATTLE_TYPE_LINK != 0 {
        (*battleSave).battleFlags = sBattleFlags.get() & 0xffffffdd | BATTLE_TYPE_RECORDED_LINK;
        if sBattleFlags.get() & BATTLE_TYPE_IS_MASTER != 0 {
            (*battleSave).battleFlags |= 0x80000000;
        } else if sBattleFlags.get() & BATTLE_TYPE_MULTI != 0 {
            match crate::gl!(sPlayers[0].battler) {
                0 | 2 => {
                    if {
                        let gl_i0 = gRecordedBattleMultiplayerId.get();
                        crate::gl!(sPlayers[gl_i0].battler)
                    } as i32
                        & 1
                        == 0
                    {
                        (*battleSave).battleFlags |= 0x80000000;
                    }
                }
                1 | 3
                    if {
                        let gl_i1 = gRecordedBattleMultiplayerId.get();
                        crate::gl!(sPlayers[gl_i1].battler)
                    } as i32
                        & 1
                        != 0 =>
                {
                    (*battleSave).battleFlags |= 0x80000000;
                }
                _ => {}
            }
        }
    } else {
        (*battleSave).battleFlags = sBattleFlags.get();
    }
    (*battleSave).opponentA = gTrainerBattleOpponent_A.get();
    (*battleSave).opponentB = gTrainerBattleOpponent_B.get();
    (*battleSave).partnerId = gPartnerTrainerId.get();
    (*battleSave).multiplayerId = gRecordedBattleMultiplayerId.get() as u16;
    (*battleSave).lvlMode = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    (*battleSave).frontierFacility = sFrontierFacility.get();
    (*battleSave).frontierBrainSymbol = sFrontierBrainSymbol.get();
    (*battleSave)
        .set_battleScene(crate::gl!((crate::save_blocks::save2()).optionsBattleSceneOff()) as u8);
    (*battleSave).set_textSpeed(crate::gl!((crate::save_blocks::save2()).optionsTextSpeed()) as u8);
    (*battleSave).AI_scripts = sAI_Scripts.get();
    if gTrainerBattleOpponent_A.get() >= TRAINER_RECORD_MIXING_FRIEND as u16
        && gTrainerBattleOpponent_A.get() < TRAINER_RECORD_MIXING_APPRENTICE as u16
    {
        i = 0;
        while i < 8 {
            (*battleSave).recordMixFriendName[i] = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .name[i]
            );
            i += 1;
        }
        (*battleSave).recordMixFriendClass = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .facilityClass
        );
        if sBattleOutcome.get() == B_OUTCOME_WON {
            for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
                (*battleSave).easyChatSpeech[i] = crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerRecords
                        [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                        .speechLost[i]
                );
            }
        } else {
            for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
                (*battleSave).easyChatSpeech[i] = crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerRecords
                        [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                        .speechWon[i]
                );
            }
        }
        (*battleSave).recordMixFriendLanguage = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .language
        );
    } else if gTrainerBattleOpponent_B.get() >= TRAINER_RECORD_MIXING_FRIEND as u16
        && gTrainerBattleOpponent_B.get() < TRAINER_RECORD_MIXING_APPRENTICE as u16
    {
        i = 0;
        while i < 8 {
            (*battleSave).recordMixFriendName[i] = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .name[i]
            );
            i += 1;
        }
        (*battleSave).recordMixFriendClass = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .facilityClass
        );
        if sBattleOutcome.get() == B_OUTCOME_WON {
            for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
                (*battleSave).easyChatSpeech[i] = crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerRecords
                        [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                        .speechLost[i]
                );
            }
        } else {
            for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
                (*battleSave).easyChatSpeech[i] = crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerRecords
                        [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                        .speechWon[i]
                );
            }
        }
        (*battleSave).recordMixFriendLanguage = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .language
        );
    } else if gPartnerTrainerId.get() >= TRAINER_RECORD_MIXING_FRIEND as u16
        && gPartnerTrainerId.get() < TRAINER_RECORD_MIXING_APPRENTICE as u16
    {
        for i in 0..8i32 {
            (*battleSave).recordMixFriendName[i] = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [gPartnerTrainerId.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .name[i]
            );
        }
        (*battleSave).recordMixFriendClass = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [gPartnerTrainerId.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .facilityClass
        );
        (*battleSave).recordMixFriendLanguage = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [gPartnerTrainerId.get() as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .language
        );
    }
    if gTrainerBattleOpponent_A.get() >= TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        (*battleSave).apprenticeId = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        );
        for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
            (*battleSave).easyChatSpeech[i] = crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .speechWon[i]
            );
        }
        (*battleSave).apprenticeLanguage = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [gTrainerBattleOpponent_A.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .language
        );
    } else if gTrainerBattleOpponent_B.get() >= TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        (*battleSave).apprenticeId = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        );
        for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
            (*battleSave).easyChatSpeech[i] = crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .speechWon[i]
            );
        }
        (*battleSave).apprenticeLanguage = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [gTrainerBattleOpponent_B.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .language
        );
    } else if gPartnerTrainerId.get() >= TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        (*battleSave).apprenticeId = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [gPartnerTrainerId.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        );
        (*battleSave).apprenticeLanguage = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [gPartnerTrainerId.get() as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .language
        );
    }
    for i in 0..(MAX_BATTLERS_COUNT as i32) {
        for j in 0..BATTLER_RECORD_SIZE {
            (*battleSave).battleRecord[i][j] = crate::gl!(sBattleRecords[i][j]);
        }
    }
    loop {
        ret = RecordedBattleToSave(battleSave, savSection);
        if ret == TRUE as u32 {
            break;
        }
        saveAttempts += 1;
        if saveAttempts >= 3 {
            break;
        }
    }
    Free(battleSave.cast());
    Free(savSection.cast());
    ret
}
fn TryCopyRecordedBattleSaveData(
    dst: crate::global::Loan<'_, RecordedBattleSave>,
    saveBuffer: crate::global::Loan<'_, SaveSector>,
) -> u32 {
    if TryReadSpecialSaveSector(SECTOR_ID_RECORDED_BATTLE, saveBuffer.cast())
        != SAVE_STATUS_OK as u32
    {
        return FALSE as u32;
    }
    crate::c::copy(dst.cast::<u8>(), saveBuffer.cast::<u8>(), 3968);
    if IsRecordedBattleSaveValid(dst) == 0 {
        return FALSE as u32;
    }
    TRUE as u32
}
fn CopyRecordedBattleFromSave(dst: &crate::global::Global<RecordedBattleSave>) -> u32 {
    let savBuffer: crate::global::Loan<'_, SaveSector> = AllocZeroed(SECTOR_SIZE).cast();
    let ret: u32 = TryCopyRecordedBattleSaveData(crate::global::Loan::to(dst), savBuffer);
    Free(savBuffer.cast());
    ret
}
pub(crate) fn CB2_RecordedBattleEnd() {
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_lvlMode(sLvlMode.get())
    );
    gBattleOutcome.set(0);
    gBattleTypeFlags.set(0);
    gTrainerBattleOpponent_A.set(0);
    gTrainerBattleOpponent_B.set(0);
    gPartnerTrainerId.set(0);
    RecordedBattle_RestoreSavedParties();
    SetMainCallback2(crate::gl!(sCallback2_AfterRecordedBattle));
}
pub(crate) fn Task_StartAfterCountdown(taskId: u8) {
    if ({
        task_set(taskId, tFramesToWait, task_get(taskId, tFramesToWait) - 1);
        task_get(taskId, tFramesToWait)
    }) == 0
    {
        crate::gl!(gMain.savedCallback = Some(CB2_RecordedBattleEnd));
        SetMainCallback2(Some(CB2_InitBattle));
        DestroyTask(taskId);
    }
}
fn SetVariablesForRecordedBattle(src: &crate::global::Global<RecordedBattleSave>) {
    let mut var: u8 = 0;
    ZeroPlayerPartyMons();
    ZeroEnemyPartyMons();
    for i in 0..PARTY_SIZE {
        crate::gl!(gPlayerParty[i] = crate::gl!(src.playerParty[i]));
        crate::gl!(gEnemyParty[i] = crate::gl!(src.opponentParty[i]));
    }
    let mut i: i32 = 0;
    while i < MAX_LINK_PLAYERS {
        var = 0;
        for j in 0..8i32 {
            crate::gl!(gLinkPlayers[i].name[j] = crate::gl!(src.playersName[i][j]));
            if crate::gl!(src.playersName[i][j]) == EOS {
                var = TRUE;
            }
        }
        crate::gl!(gLinkPlayers[i].gender = crate::gl!(src.playersGender[i]));
        crate::gl!(gLinkPlayers[i].language = crate::gl!(src.playersLanguage[i]) as u16);
        crate::gl!(gLinkPlayers[i].id = crate::gl!(src.playersBattlers[i]) as u16);
        crate::gl!(gLinkPlayers[i].trainerId = crate::gl!(src.playersTrainerId[i]));
        if var != 0 {
            ConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[i].name[0])),
                crate::gl!(gLinkPlayers[i].language) as u8,
            );
        }
        i += 1;
    }
    gRecordedBattleRngSeed.set(crate::gl!(src.rngSeed));
    gBattleTypeFlags.set(crate::gl!(src.battleFlags) | BATTLE_TYPE_RECORDED);
    gTrainerBattleOpponent_A.set(crate::gl!(src.opponentA));
    gTrainerBattleOpponent_B.set(crate::gl!(src.opponentB));
    gPartnerTrainerId.set(crate::gl!(src.partnerId));
    gRecordedBattleMultiplayerId.set(crate::gl!(src.multiplayerId) as u8);
    sLvlMode.set(crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()));
    sFrontierFacility.set(crate::gl!(src.frontierFacility));
    sFrontierBrainSymbol.set(crate::gl!(src.frontierBrainSymbol));
    sBattleScene.set(crate::gl!(src.battleScene()));
    sTextSpeed.set(crate::gl!(src.textSpeed()));
    sAI_Scripts.set(crate::gl!(src.AI_scripts));
    for i in 0..8i32 {
        crate::gl!(sRecordMixFriendName[i] = crate::gl!(src.recordMixFriendName[i]));
    }
    sRecordMixFriendClass.set(crate::gl!(src.recordMixFriendClass));
    sApprenticeId.set(crate::gl!(src.apprenticeId));
    sRecordMixFriendLanguage.set(crate::gl!(src.recordMixFriendLanguage));
    sApprenticeLanguage.set(crate::gl!(src.apprenticeLanguage));
    i = 0;
    while i < EASY_CHAT_BATTLE_WORDS_COUNT {
        crate::gl!(sEasyChatSpeech[i] = crate::gl!(src.easyChatSpeech[i]));
        i += 1;
    }
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_lvlMode(crate::gl!(src.lvlMode))
    );
    for i in 0..(MAX_BATTLERS_COUNT as i32) {
        for j in 0..BATTLER_RECORD_SIZE {
            crate::gl!(sBattleRecords[i][j] = crate::gl!(src.battleRecord[i][j]));
        }
    }
}
pub fn PlayRecordedBattle(CB2_After: Option<fn()>) {
    let battleSave: crate::global::Loan<'_, RecordedBattleSave> = AllocZeroed(3968).cast();
    if CopyRecordedBattleFromSave(battleSave.r()) == TRUE as u32 {
        RecordedBattle_SaveParties();
        SetVariablesForRecordedBattle(battleSave.r());
        let taskId: u8 = CreateTask(Some(Task_StartAfterCountdown), 1);
        task_set(taskId, tFramesToWait, 128);
        crate::gl!(sCallback2_AfterRecordedBattle = CB2_After);
        PlayMapChosenOrBattleBGM(FALSE as u16);
        SetMainCallback2(Some(CB2_RecordedBattle));
    }
    Free(battleSave.cast());
}
pub(crate) fn CB2_RecordedBattle() {
    AnimateSprites();
    BuildOamBuffer();
    RunTasks();
}
pub fn GetRecordedBattleFrontierFacility() -> u8 {
    sFrontierFacility.get()
}
pub fn GetRecordedBattleFronterBrainSymbol() -> u8 {
    sFrontierBrainSymbol.get()
}
pub fn RecordedBattle_SaveParties() {
    for i in 0..PARTY_SIZE {
        crate::gl!(sSavedPlayerParty[i] = crate::gl!(gPlayerParty[i]));
        crate::gl!(sSavedOpponentParty[i] = crate::gl!(gEnemyParty[i]));
    }
}
fn RecordedBattle_RestoreSavedParties() {
    for i in 0..PARTY_SIZE {
        crate::gl!(gPlayerParty[i] = crate::gl!(sSavedPlayerParty[i]));
        crate::gl!(gEnemyParty[i] = crate::gl!(sSavedOpponentParty[i]));
    }
}
pub fn GetActiveBattlerLinkPlayerGender() -> u8 {
    let mut i: i32 = 0;
    while i < MAX_LINK_PLAYERS {
        if crate::gl!(gLinkPlayers[i].id) == gActiveBattler.get() as u16 {
            break;
        }
        i += 1;
    }
    if i != MAX_LINK_PLAYERS {
        return crate::gl!(gLinkPlayers[i].gender);
    }
    0
}
pub fn RecordedBattle_ClearFrontierPassFlag() {
    sFrontierPassFlag.set(0);
}
pub fn RecordedBattle_SetFrontierPassFlagFromHword(flags: u16) {
    sFrontierPassFlag.set(sFrontierPassFlag.get() | (((flags as i32 & 32768) >> 15) as u8));
}
pub fn RecordedBattle_GetFrontierPassFlag() -> u8 {
    sFrontierPassFlag.get()
}
pub fn GetBattleSceneInRecordedBattle() -> u8 {
    sBattleScene.get()
}
pub fn GetTextSpeedInRecordedBattle() -> u8 {
    sTextSpeed.get()
}
pub fn RecordedBattle_CopyBattlerMoves() {
    if GetBattlerSide(gActiveBattler.get()) == B_SIDE_OPPONENT {
        return;
    }
    if gBattleTypeFlags.get() & 0x2000002 != 0 {
        return;
    }
    if sRecordMode.get() == B_RECORD_MODE_PLAYBACK {
        return;
    }
    for i in 0..MAX_MON_MOVES {
        {
            let gl_v = {
                let gl_i0 = gActiveBattler.get();
                crate::gl!(gBattleMons[gl_i0].moves[i])
            };
            let gl_i2 = gActiveBattler.get() as i32 / 2;
            crate::gl!(sPlayerMonMoves[gl_i2][i] = gl_v)
        };
    }
}
pub fn RecordedBattle_CheckMovesetChanges(mode: u8) {
    let mut j: i32 = 0;
    if gBattleTypeFlags.get() & 0x2000002 != 0 {
        return;
    }
    let mut battler: i32 = 0;
    while battler < gBattlersCount.get() as i32 {
        if GetBattlerSide(battler as u8) != B_SIDE_OPPONENT {
            if mode == B_RECORD_MODE_RECORDING {
                j = 0;
                while j < MAX_MON_MOVES {
                    if crate::gl!(gBattleMons[battler].moves[j]) != {
                        let gl_i3 = battler / 2;
                        crate::gl!(sPlayerMonMoves[gl_i3][j])
                    } {
                        break;
                    }
                    j += 1;
                }
                if j != MAX_MON_MOVES {
                    RecordedBattle_SetBattlerAction(battler as u8, ACTION_MOVE_CHANGE);
                    for j in 0..MAX_MON_MOVES {
                        for k in 0..MAX_MON_MOVES {
                            if crate::gl!(gBattleMons[battler].moves[j]) == {
                                let gl_i4 = battler / 2;
                                crate::gl!(sPlayerMonMoves[gl_i4][k])
                            } {
                                RecordedBattle_SetBattlerAction(battler as u8, k as u8);
                                break;
                            }
                        }
                    }
                }
            } else {
                if crate::gl!(sBattleRecords[battler][crate::gl!(sBattlerRecordSizes[battler])])
                    == ACTION_MOVE_CHANGE
                {
                    let mut ppBonuses: CArray<u8, 4> = zeroed();
                    let mut moveSlots: CArray<u8, 4> = zeroed();
                    let mut mimickedMoveSlots: CArray<u8, 4> = zeroed();
                    let mut movePP: ChooseMoveStruct = zeroed();
                    let mut ppBonusSet: u8 = 0;
                    RecordedBattle_GetBattlerAction(battler as u8);
                    for j in 0..MAX_MON_MOVES {
                        ppBonuses[j] = shr_i32(
                            crate::gl!(gBattleMons[battler].ppBonuses) as i32
                                & shl_i32(3, (j as u32) << 1),
                            (j as u32) << 1,
                        ) as u8;
                    }
                    for j in 0..MAX_MON_MOVES {
                        moveSlots[j] = RecordedBattle_GetBattlerAction(battler as u8);
                        movePP.moves[j] = {
                            let gl_i1 = moveSlots[j];
                            crate::gl!(gBattleMons[battler].moves[gl_i1])
                        };
                        movePP.currentPP[j] = {
                            let gl_i2 = moveSlots[j];
                            crate::gl!(gBattleMons[battler].pp[gl_i2])
                        };
                        movePP.maxPP[j] = ppBonuses[moveSlots[j]];
                        mimickedMoveSlots[j] = shr_u32(
                            crate::gl!(gDisableStructs[battler].mimickedMoves()) as u32
                                & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))
                                    [j],
                            j as u32,
                        ) as u8;
                    }
                    for j in 0..MAX_MON_MOVES {
                        crate::gl!(gBattleMons[battler].moves[j] = movePP.moves[j]);
                        crate::gl!(gBattleMons[battler].pp[j] = movePP.currentPP[j]);
                    }
                    crate::gl!(gBattleMons[battler].ppBonuses = 0);
                    crate::gl!(gDisableStructs[battler].set_mimickedMoves(0));
                    j = 0;
                    while j < MAX_MON_MOVES {
                        crate::gl!(
                            gBattleMons[battler].ppBonuses |=
                                shl_i32(movePP.maxPP[j] as i32, (j as u32) << 1) as u8
                        );
                        crate::gl!(gDisableStructs[battler].set_mimickedMoves(
                            crate::gl!(gDisableStructs[battler].mimickedMoves())
                                | shl_i32(mimickedMoveSlots[j] as i32, j as u32) as u8,
                        ));
                        j += 1;
                    }
                    if crate::gl!(gBattleMons[battler].status2) & STATUS2_TRANSFORMED == 0 {
                        for j in 0..MAX_MON_MOVES {
                            ppBonuses[j] = shr_u32(
                                GetMonData3(
                                    crate::gl!(
                                        &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
                                    ),
                                    MON_DATA_PP_BONUSES,
                                    crate::global::Link::NULL,
                                ) & shl_i32(3, (j as u32) << 1) as u32,
                                (j as u32) << 1,
                            ) as u8;
                        }
                        for j in 0..MAX_MON_MOVES {
                            movePP.moves[j] = GetMonData3(
                                crate::gl!(
                                    &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
                                ),
                                MON_DATA_MOVE1 + moveSlots[j] as i32,
                                crate::global::Link::NULL,
                            ) as u16;
                            movePP.currentPP[j] = GetMonData3(
                                crate::gl!(
                                    &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
                                ),
                                MON_DATA_PP1 + moveSlots[j] as i32,
                                crate::global::Link::NULL,
                            ) as u8;
                            movePP.maxPP[j] = ppBonuses[moveSlots[j]];
                        }
                        j = 0;
                        while j < MAX_MON_MOVES {
                            SetMonData(
                                crate::gl!(
                                    &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
                                ),
                                MON_DATA_MOVE1 + j,
                                crate::global::Loan::items(&mut movePP.moves).at(j).cast(),
                            );
                            SetMonData(
                                crate::gl!(
                                    &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
                                ),
                                MON_DATA_PP1 + j,
                                crate::global::Loan::items(&mut movePP.currentPP)
                                    .at(j)
                                    .cast(),
                            );
                            j += 1;
                        }
                        ppBonusSet = 0;
                        for j in 0..MAX_MON_MOVES {
                            ppBonusSet |= shl_i32(movePP.maxPP[j] as i32, (j as u32) << 1) as u8;
                        }
                        SetMonData(
                            crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                            MON_DATA_PP_BONUSES,
                            crate::global::Loan::of(&mut ppBonusSet).cast(),
                        );
                    }
                    crate::gl!(
                        gChosenMoveByBattler[battler] = crate::gl!(
                            gBattleMons[battler].moves[*crate::global::Loan::to(crate::gl!(
                                &(gBattleStruct.r()).chosenMovePositions[0]
                            ))
                            .at(battler)]
                        )
                    );
                }
            }
        }
        battler += 1;
    }
}
pub fn GetAiScriptsInRecordedBattle() -> u32 {
    sAI_Scripts.get()
}
pub fn RecordedBattle_SetPlaybackFinished() {
    sIsPlaybackFinished.set(TRUE);
}
pub fn RecordedBattle_CanStopPlayback() -> u8 {
    (sIsPlaybackFinished.get() == FALSE) as u8
}
pub fn GetRecordedBattleRecordMixFriendName(dst: crate::global::Loan<'_, u8>) {
    for i in 0..8i32 {
        *dst.at(i) = crate::gl!(sRecordMixFriendName[i]);
    }
    *dst.at(7) = EOS;
    ConvertInternationalString(dst, sRecordMixFriendLanguage.get());
}
pub fn GetRecordedBattleRecordMixFriendClass() -> u8 {
    sRecordMixFriendClass.get()
}
pub fn GetRecordedBattleApprenticeId() -> u8 {
    sApprenticeId.get()
}
pub fn GetRecordedBattleRecordMixFriendLanguage() -> u8 {
    sRecordMixFriendLanguage.get()
}
pub fn GetRecordedBattleApprenticeLanguage() -> u8 {
    sApprenticeLanguage.get()
}
pub fn RecordedBattle_SaveBattleOutcome() {
    sBattleOutcome.set(gBattleOutcome.get());
}
pub fn GetRecordedBattleEasyChatSpeech() -> crate::global::Link<u16> {
    crate::global::Loan::to(crate::gl!(&sEasyChatSpeech[0]))
}
