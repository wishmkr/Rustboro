//! Translated from `src/record_mixing.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::battle_tower::{
    CalcEmeraldBattleTowerChecksum, EmeraldBattleTowerRecordToRuby, PutNewBattleTowerRecord,
    RubyBattleTowerRecordToEmerald,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::cable_club::{CreateTask_EnterCableClubSeat, CreateTask_ReestablishCableClubLink};
#[allow(unused_imports)]
use crate::consts::*;
use crate::daycare::InitDaycareMailRecordMixing;
use crate::event_data::{FlagSet, VarSet};
use crate::ffi::gSpecialVar_0x8005;
use crate::field_screen_effect::Task_ReturnToFieldRecordMixing;
use crate::fldeff_misc::{CreateRecordMixingLights, DestroyRecordMixingLights};
use crate::international_string_util::PadNameString;
use crate::item::{AddBagItem, CheckBagHasItem, CheckPCHasItem, GetPocketByItemId};
use crate::lilycove_lady::{
    GetLilycoveLadyId, QuizLadyClearQuestionForRecordMix, ResetLilycoveLadyForRecordMix,
};
use crate::link::{
    CheckShouldAdvanceLinkState, ClearLinkCallback_2, GetBlockReceivedStatus, GetLinkPlayerCount,
    GetLinkPlayerCount_2, GetLinkPlayerCountAsBitFlags, GetLinkPlayerTrainerId, GetMultiplayerId,
    GetSavedPlayerCount, IsLinkMaster, IsLinkTaskFinished, Link_AnyPartnersPlayingRubyOrSapphire,
    LinkDummy_Return2, ResetBlockReceivedFlag, SendBlockRequest, SetCloseLinkCallback,
    SetLinkStandbyCallback, SetLocalLinkPlayerId, gLinkPlayers, gReceivedRemoteLinkPlayers,
    gWirelessCommType,
};
use crate::link::{gBlockRecvBuffer, gBlockSendBuffer};
use crate::link_rfu_2::Rfu_SetLinkRecovery;
use crate::load_save::{ClearContinueGameWarpStatus2, SetContinueGameWarpStatusToDynamicWarp};
use crate::mauville_old_man::{
    ResetMauvilleOldManFlag, SanitizeMauvilleOldManForRuby, SanitizeReceivedEmeraldOldMan,
    SanitizeReceivedRubyOldMan,
};
use crate::menu::{ClearDialogWindowAndFrame, DrawDialogueFrame};
use crate::mystery_event_script::GetRecordMixingGift;
use crate::new_game::{CopyTrainerId, GetTrainerId};
use crate::overworld::SetLinkWaitingForScript;
use crate::random::{Random2, SeedRng, SeedRng2};
use crate::save::{Task_LinkFullSave, WriteSaveBlock1Sector, WriteSaveBlock2};
use crate::script::ScriptContext_Enable;
use crate::secret_base::{
    ClearJapaneseSecretBases, ReceiveSecretBasesData, SetPlayerSecretBaseParty,
};
use crate::sound::PlaySE;
use crate::string_util::gStringVar1;
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringLength};
use crate::string_util::{ConvertInternationalString, IsStringJapanese, StripExtCtrlCodes};
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::{task_data_ptr, task_get, task_set, task_set_func};
use crate::tv::{
    DeactivateAllNormalTVShows, ReceivePokeNewsData, ReceiveTvShowsData,
    SanitizeTVShowLocationsForRuby, SanitizeTVShowsForRuby,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::CopyWindowToVram;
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
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
// The C's names for task and sprite data slots.
const tCounter: usize = 0;
const tState: usize = 0;
const tSentRecord: usize = 2;
const tNumChunksSent: usize = 4;
const tMultiplayerId: usize = 5;
const tRecvRecords: usize = 5;
const tCopyTaskId: usize = 10;
// Data tables (translate with cdata.py): sPlayerIdxOrders_2Player sPlayerIdxOrders_3Player sPlayerIdxOrders_4Player sDaycareMailSwapIds_3Player sDaycareMailSwapIds_4Player

/// `union PlayerRecord`
#[repr(C)]
#[derive(Clone, Copy)]
pub union PlayerRecord {
    pub ruby: PlayerRecordRS,
    pub emerald: PlayerRecordEmerald,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PlayerRecord {}

unsafe impl Sync for PlayerRecord {}

/// `struct PlayerRecordRS`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerRecordRS {
    pub secretBases: CArray<SecretBase, 20>,
    pub tvShows: CArray<TVShow, 25>,
    pub pokeNews: CArray<PokeNews, 16>,
    pub oldMan: OldMan,
    pub dewfordTrends: CArray<DewfordTrend, 5>,
    pub daycareMail: RecordMixingDaycareMail,
    pub battleTowerRecord: RSBattleTowerRecord,
    pub giftItem: u16,
    pub filler: CArray<u16, 50>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PlayerRecordRS {}

unsafe impl Sync for PlayerRecordRS {}

/// `struct RecordMixingHallRecords`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordMixingHallRecords {
    pub hallRecords1P: CArray<CArray<CArray<RankingHall1P, 6>, 2>, 9>,
    pub hallRecords2P: CArray<CArray<RankingHall2P, 6>, 2>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RecordMixingHallRecords {}

unsafe impl Sync for RecordMixingHallRecords {}

/// `struct PlayerRecordEmerald`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerRecordEmerald {
    pub secretBases: CArray<SecretBase, 20>,
    pub tvShows: CArray<TVShow, 25>,
    pub pokeNews: CArray<PokeNews, 16>,
    pub oldMan: OldMan,
    pub dewfordTrends: CArray<DewfordTrend, 5>,
    pub daycareMail: RecordMixingDaycareMail,
    pub battleTowerRecord: EmeraldBattleTowerRecord,
    pub giftItem: u16,
    pub lilycoveLady: LilycoveLady,
    pub apprentices: CArray<Apprentice, 2>,
    pub hallRecords: PlayerHallRecords,
    pub filler_1434: CArray<u8, 16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PlayerRecordEmerald {}

unsafe impl Sync for PlayerRecordEmerald {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PlayerRecord>() == 5188);
    assert!(size_of::<PlayerRecordRS>() == 4656);
    assert!(offset_of!(PlayerRecordRS, secretBases) == 0);
    assert!(offset_of!(PlayerRecordRS, tvShows) == 3200);
    assert!(offset_of!(PlayerRecordRS, pokeNews) == 4100);
    assert!(offset_of!(PlayerRecordRS, oldMan) == 4164);
    assert!(offset_of!(PlayerRecordRS, dewfordTrends) == 4228);
    assert!(offset_of!(PlayerRecordRS, daycareMail) == 4268);
    assert!(offset_of!(PlayerRecordRS, battleTowerRecord) == 4388);
    assert!(offset_of!(PlayerRecordRS, giftItem) == 4552);
    assert!(offset_of!(PlayerRecordRS, filler) == 4554);
    assert!(size_of::<RecordMixingHallRecords>() == 2064);
    assert!(offset_of!(RecordMixingHallRecords, hallRecords1P) == 0);
    assert!(offset_of!(RecordMixingHallRecords, hallRecords2P) == 1728);
    assert!(size_of::<PlayerRecordEmerald>() == 5188);
    assert!(offset_of!(PlayerRecordEmerald, secretBases) == 0);
    assert!(offset_of!(PlayerRecordEmerald, tvShows) == 3200);
    assert!(offset_of!(PlayerRecordEmerald, pokeNews) == 4100);
    assert!(offset_of!(PlayerRecordEmerald, oldMan) == 4164);
    assert!(offset_of!(PlayerRecordEmerald, dewfordTrends) == 4228);
    assert!(offset_of!(PlayerRecordEmerald, daycareMail) == 4268);
    assert!(offset_of!(PlayerRecordEmerald, battleTowerRecord) == 4388);
    assert!(offset_of!(PlayerRecordEmerald, giftItem) == 4624);
    assert!(offset_of!(PlayerRecordEmerald, lilycoveLady) == 4628);
    assert!(offset_of!(PlayerRecordEmerald, apprentices) == 4692);
    assert!(offset_of!(PlayerRecordEmerald, hallRecords) == 4828);
    assert!(offset_of!(PlayerRecordEmerald, filler_1434) == 5172);
};

const BUFFER_CHUNK_SIZE: u32 = 200;
const DAYCARE_SLOT: i32 = 1;
const MULTIPLAYER_ID: i32 = 0;
const NUM_SWAP_COMBOS: i32 = 3;

static sDaycareMailSwapIds_3Player: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::record_mixing::sDaycareMailSwapIds_3Player).cast());
static sDaycareMailSwapIds_4Player: Table<CArray<CArray<u8, 4>, 3>> =
    Table((&raw const crate::data::record_mixing::sDaycareMailSwapIds_4Player).cast());
static sPlayerIdxOrders_2Player: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::record_mixing::sPlayerIdxOrders_2Player).cast());
static sPlayerIdxOrders_3Player: Table<CArray<CArray<u8, 3>, 2>> =
    Table((&raw const crate::data::record_mixing::sPlayerIdxOrders_3Player).cast());
static sPlayerIdxOrders_4Player: Table<CArray<CArray<u8, 4>, 9>> =
    Table((&raw const crate::data::record_mixing::sPlayerIdxOrders_4Player).cast());

pub(crate) static sReadyToReceive: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sSecretBasesSave: crate::global::Slot<SecretBase> = crate::global::Slot::new();
pub(crate) static sTvShowsSave: crate::global::Slot<TVShow> = crate::global::Slot::new();
pub(crate) static sPokeNewsSave: crate::global::Slot<PokeNews> = crate::global::Slot::new();
pub(crate) static sOldManSave: crate::global::Slot<OldMan> = crate::global::Slot::new();
pub(crate) static sDewfordTrendsSave: crate::global::Slot<DewfordTrend> =
    crate::global::Slot::new();
pub(crate) static sRecordMixMailSave: crate::global::Slot<RecordMixingDaycareMail> =
    crate::global::Slot::new();
pub(crate) static sBattleTowerSave: crate::global::Global<*mut c_void> =
    crate::global::Global::new(null_mut());
pub(crate) static sLilycoveLadySave: crate::global::Slot<LilycoveLady> = crate::global::Slot::new();
pub(crate) static sApprenticesSave: crate::global::Global<*mut c_void> =
    crate::global::Global::new(null_mut());
pub(crate) static sBattleTowerSave_Duplicate: crate::global::Global<*mut c_void> =
    crate::global::Global::new(null_mut());
pub(crate) static sRecordStructSize: crate::global::Global<u32> = crate::global::Global::new(0);
pub(crate) static sDaycareMailRandSum: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sPartnerHallRecords: crate::global::Global<
    CArray<crate::global::Link<PlayerHallRecords>, 3>,
> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sRecordMixMail: crate::global::Global<RecordMixingDaycareMail> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sReceivedRecords: crate::global::Slot<PlayerRecord> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSentRecord: crate::global::Slot<PlayerRecord> = crate::global::Slot::new();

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
/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `ReceiveDewfordTrendData` with this module's view of its types.
#[inline]
fn ReceiveDewfordTrendData(a0: crate::global::Loan<'_, DewfordTrend>, a1: u32, a2: u8) {
    crate::dewford_trend::ReceiveDewfordTrendData(a0.rom().cast(), a1 as _, a2);
}

#[unsafe(no_mangle)]
pub fn RecordMixingPlayerSpotTriggered() {
    CreateTask_EnterCableClubSeat(Some(Task_RecordMixing_Main));
}
fn SetSrcLookupPointers() {
    sSecretBasesSave.point_at(crate::gl!(&(crate::save_blocks::save1()).secretBases[0]));
    sTvShowsSave.point_at(crate::gl!(&(crate::save_blocks::save1()).tvShows[0]));
    sPokeNewsSave.point_at(crate::gl!(&(crate::save_blocks::save1()).pokeNews[0]));
    sOldManSave.point_at(crate::gl!(&(crate::save_blocks::save1()).oldMan));
    sDewfordTrendsSave.point_at(crate::gl!(&(crate::save_blocks::save1()).dewfordTrends[0]));
    sRecordMixMailSave.point_at(crate::gl!(&sRecordMixMail));
    crate::gl!(
        sBattleTowerSave =
            crate::gl!(&raw(crate::save_blocks::save2()).frontier.towerPlayer) as *mut c_void
    );
    sLilycoveLadySave.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady));
    crate::gl!(
        sApprenticesSave =
            crate::gl!(&raw(crate::save_blocks::save2()).apprentices[0]) as *mut c_void
    );
    crate::gl!(
        sBattleTowerSave_Duplicate =
            crate::gl!(&raw(crate::save_blocks::save2()).frontier.towerPlayer) as *mut c_void
    );
}
fn PrepareUnknownExchangePacket(dest: crate::global::Ref<PlayerRecordRS>) {
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.secretBases[0])).cast::<u8>(),
        sSecretBasesSave.link().cast::<u8>(),
        3200,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.tvShows[0])).cast::<u8>(),
        sTvShowsSave.link().cast::<u8>(),
        900,
    );
    SanitizeTVShowLocationsForRuby(crate::global::Loan::to(crate::gl!(&dest.tvShows[0])));
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.pokeNews[0])).cast::<u8>(),
        sPokeNewsSave.link().cast::<u8>(),
        64,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.oldMan)).cast::<u8>(),
        sOldManSave.link().cast::<u8>(),
        64,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.dewfordTrends[0])).cast::<u8>(),
        sDewfordTrendsSave.link().cast::<u8>(),
        40,
    );
    GetRecordMixingDaycareMail(crate::gl!(&dest.daycareMail));
    EmeraldBattleTowerRecordToRuby(
        crate::global::cell(crate::gl!(sBattleTowerSave) as *mut EmeraldBattleTowerRecord),
        crate::global::Loan::to(crate::gl!(&dest.battleTowerRecord)),
    );
    if GetMultiplayerId() == 0 {
        crate::gl!(dest.giftItem = GetRecordMixingGift());
    }
}
fn PrepareExchangePacketForRubySapphire(dest: crate::global::Ref<PlayerRecordRS>) {
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.secretBases[0])).cast::<u8>(),
        sSecretBasesSave.link().cast::<u8>(),
        3200,
    );
    ClearJapaneseSecretBases(crate::global::Loan::to(crate::gl!(&dest.secretBases[0])));
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.tvShows[0])).cast::<u8>(),
        sTvShowsSave.link().cast::<u8>(),
        900,
    );
    SanitizeTVShowsForRuby(crate::global::Loan::to(crate::gl!(&dest.tvShows[0])));
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.pokeNews[0])).cast::<u8>(),
        sPokeNewsSave.link().cast::<u8>(),
        64,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.oldMan)).cast::<u8>(),
        sOldManSave.link().cast::<u8>(),
        64,
    );
    SanitizeMauvilleOldManForRuby(crate::global::Loan::to(crate::gl!(&dest.oldMan)));
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&dest.dewfordTrends[0])).cast::<u8>(),
        sDewfordTrendsSave.link().cast::<u8>(),
        40,
    );
    GetRecordMixingDaycareMail(crate::gl!(&dest.daycareMail));
    SanitizeDaycareMailForRuby(crate::gl!(&dest.daycareMail));
    EmeraldBattleTowerRecordToRuby(
        crate::global::cell(crate::gl!(sBattleTowerSave) as *mut EmeraldBattleTowerRecord),
        crate::global::Loan::to(crate::gl!(&dest.battleTowerRecord)),
    );
    SanitizeRubyBattleTowerRecord(crate::gl!(&dest.battleTowerRecord));
    if GetMultiplayerId() == 0 {
        crate::gl!(dest.giftItem = GetRecordMixingGift());
    }
}
fn PrepareExchangePacket() {
    SetPlayerSecretBaseParty();
    DeactivateAllNormalTVShows();
    SetSrcLookupPointers();
    if Link_AnyPartnersPlayingRubyOrSapphire() != 0 {
        if LinkDummy_Return2() == 0 {
            PrepareUnknownExchangePacket(crate::gl!(&(sSentRecord.r()).ruby));
        } else {
            PrepareExchangePacketForRubySapphire(crate::gl!(&(sSentRecord.r()).ruby));
        }
    } else {
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.secretBases[0]))
                .cast::<u8>(),
            sSecretBasesSave.link().cast::<u8>(),
            3200,
        );
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.tvShows[0])).cast::<u8>(),
            sTvShowsSave.link().cast::<u8>(),
            900,
        );
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.pokeNews[0]))
                .cast::<u8>(),
            sPokeNewsSave.link().cast::<u8>(),
            64,
        );
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.oldMan)).cast::<u8>(),
            sOldManSave.link().cast::<u8>(),
            64,
        );
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.lilycoveLady))
                .cast::<u8>(),
            sLilycoveLadySave.link().cast::<u8>(),
            64,
        );
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.dewfordTrends[0]))
                .cast::<u8>(),
            sDewfordTrendsSave.link().cast::<u8>(),
            40,
        );
        GetRecordMixingDaycareMail(crate::gl!(&(sSentRecord.r()).emerald.daycareMail));
        memcpy(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.battleTowerRecord))
                .cast(),
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((crate::gl!(sBattleTowerSave) as *mut u8))
                }
            },
            236,
        );
        SanitizeEmeraldBattleTowerRecord(crate::gl!(&(sSentRecord.r()).emerald.battleTowerRecord));
        if GetMultiplayerId() == 0 {
            crate::gl!((sSentRecord.r()).emerald.giftItem = GetRecordMixingGift());
        }
        GetSavedApprentices(
            crate::global::Loan::to(crate::gl!(&(sSentRecord.r()).emerald.apprentices[0])),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(crate::gl!(sApprenticesSave) as *mut Apprentice)
            },
        );
        GetPlayerHallRecords(crate::gl!(&(sSentRecord.r()).emerald.hallRecords));
    }
}
fn ReceiveExchangePacket(multiplayerId: u32) {
    if Link_AnyPartnersPlayingRubyOrSapphire() != 0 {
        CalculateDaycareMailRandSum(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.tvShows[0])).cast(),
        );
        ReceiveSecretBasesData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.secretBases[0])).cast(),
            4656,
            multiplayerId as u8,
        );
        ReceiveDaycareMailData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.daycareMail)),
            4656,
            multiplayerId as u8,
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.tvShows[0])),
        );
        ReceiveBattleTowerData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.battleTowerRecord))
                .cast(),
            4656,
            multiplayerId as u8,
        );
        ReceiveTvShowsData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.tvShows[0])).cast(),
            4656,
            multiplayerId as u8,
        );
        ReceivePokeNewsData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.pokeNews[0])).cast(),
            4656,
            multiplayerId as u8,
        );
        ReceiveOldManData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.oldMan)),
            4656,
            multiplayerId as u8,
        );
        ReceiveDewfordTrendData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.dewfordTrends[0])),
            4656,
            multiplayerId as u8,
        );
        ReceiveGiftItem(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).ruby.giftItem)),
            multiplayerId as u8,
        );
    } else {
        CalculateDaycareMailRandSum(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.tvShows[0])).cast(),
        );
        ReceiveSecretBasesData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.secretBases[0]))
                .cast(),
            5188,
            multiplayerId as u8,
        );
        ReceiveTvShowsData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.tvShows[0])).cast(),
            5188,
            multiplayerId as u8,
        );
        ReceivePokeNewsData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.pokeNews[0])).cast(),
            5188,
            multiplayerId as u8,
        );
        ReceiveOldManData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.oldMan)),
            5188,
            multiplayerId as u8,
        );
        ReceiveDewfordTrendData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.dewfordTrends[0])),
            5188,
            multiplayerId as u8,
        );
        ReceiveDaycareMailData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.daycareMail)),
            5188,
            multiplayerId as u8,
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.tvShows[0])),
        );
        ReceiveBattleTowerData(
            crate::global::Loan::to(crate::gl!(
                &(sReceivedRecords.r()).emerald.battleTowerRecord
            ))
            .cast(),
            5188,
            multiplayerId as u8,
        );
        ReceiveGiftItem(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.giftItem)),
            multiplayerId as u8,
        );
        ReceiveLilycoveLadyData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.lilycoveLady)),
            5188,
            multiplayerId as u8,
        );
        ReceiveApprenticeData(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.apprentices[0])),
            5188,
            multiplayerId as u8 as u32,
        );
        ReceiveRankingHallRecords(
            crate::global::Loan::to(crate::gl!(&(sReceivedRecords.r()).emerald.hallRecords)),
            5188,
            multiplayerId as u8 as u32,
        );
    }
}
fn PrintTextOnRecordMixing(src: crate::global::Link<u8>) {
    DrawDialogueFrame(0, 0);
    AddTextPrinterParameterized(0, FONT_NORMAL, src, 0, 1, 0, None);
    CopyWindowToVram(0, COPYWIN_FULL);
}
pub(crate) fn Task_RecordMixing_SoundEffect(taskId: u8) {
    if ({
        task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
        task_get(taskId, tCounter)
    }) == 50
    {
        PlaySE(SE_M_ATTRACT);
        task_set(taskId, tCounter, 0);
    }
}
pub(crate) fn Task_RecordMixing_Main(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            sSentRecord.alloc(5188);
            sReceivedRecords.alloc(20752);
            SetLocalLinkPlayerId(gSpecialVar_0x8005.get() as u8);
            VarSet(VAR_TEMP_MIXED_RECORDS, 1);
            sReadyToReceive.set(FALSE);
            PrepareExchangePacket();
            CreateRecordMixingLights();
            *data = 1;
            *data.at(10) = CreateTask(Some(Task_MixingRecordsRecv), 80) as i16;
            *data.at(15) = CreateTask(Some(Task_RecordMixing_SoundEffect), 81) as i16;
        }
        1 => {
            if crate::gl!(gTasks[*data.at(10)].isActive) == 0 {
                *data = 2;
                FlagSet(FLAG_SYS_MIX_RECORD);
                DestroyRecordMixingLights();
                DestroyTask(*data.at(15) as u8);
            }
        }
        2 => {
            *data.at(10) = CreateTask(Some(Task_DoRecordMixing), 10) as i16;
            *data = 3;
            PlaySE(SE_M_BATON_PASS);
        }
        3 => {
            if crate::gl!(gTasks[*data.at(10)].isActive) == 0 {
                *data = 4;
                if gWirelessCommType.get() == 0 {
                    *data.at(10) = CreateTask_ReestablishCableClubLink() as i16;
                }
                PrintTextOnRecordMixing(crate::global::Link::table(
                    &crate::data::strings::gText_RecordMixingComplete,
                ));
                *data.at(8) = 0;
            }
        }
        4 => {
            if ({
                *data.at(8) += 1;
                *data.at(8)
            }) > 60
            {
                *data = 5;
            }
        }
        5 if crate::gl!(gTasks[*data.at(10)].isActive) == 0 => {
            Free(sReceivedRecords.link().cast());
            Free(sSentRecord.link().cast());
            SetLinkWaitingForScript();
            if gWirelessCommType.get() != 0 {
                CreateTask(Some(Task_ReturnToFieldRecordMixing), 10);
            }
            ClearDialogWindowAndFrame(0, TRUE);
            DestroyTask(taskId);
            ScriptContext_Enable();
        }
        _ => {}
    }
}
pub(crate) fn Task_MixingRecordsRecv(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            PrintTextOnRecordMixing(crate::global::Link::table(
                &crate::data::strings::gText_MixingRecords,
            ));
            crate::gl!(task.data[8] = 0x708);
            crate::gl!(task.data[0] = 400);
            ClearLinkCallback_2();
        }
        100 => {
            if ({
                crate::gl!(task.data[12] += 1);
                crate::gl!(task.data[12])
            }) > 20
            {
                crate::gl!(task.data[12] = 0);
                crate::gl!(task.data[0] = 101);
            }
        }
        101 => {
            let players: u8 = GetLinkPlayerCount_2();
            if IsLinkMaster() == TRUE {
                if players == GetSavedPlayerCount() {
                    PlaySE(SE_PIN);
                    crate::gl!(task.data[0] = 201);
                    crate::gl!(task.data[12] = 0);
                }
            } else {
                PlaySE(SE_BOO);
                crate::gl!(task.data[0] = 301);
            }
        }
        201 => {
            if GetSavedPlayerCount() == GetLinkPlayerCount_2()
                && ({
                    crate::gl!(task.data[12] += 1);
                    crate::gl!(task.data[12])
                }) as i32
                    > GetLinkPlayerCount_2() as i32 * 30
            {
                CheckShouldAdvanceLinkState();
                crate::gl!(task.data[0] = 1);
            }
        }
        301 => {
            if GetSavedPlayerCount() == GetLinkPlayerCount_2() {
                crate::gl!(task.data[0] = 1);
            }
        }
        400 => {
            if ({
                crate::gl!(task.data[12] += 1);
                crate::gl!(task.data[12])
            }) > 20
            {
                crate::gl!(task.data[0] = 1);
                crate::gl!(task.data[12] = 0);
            }
        }
        1 => {
            if gReceivedRemoteLinkPlayers.get() != 0 {
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    GetMultiplayerId_() as i32,
                    STR_CONV_MODE_LEADING_ZEROS,
                    2,
                );
                crate::gl!(task.data[0] = 5);
            }
        }
        2 => {
            let mut subTaskId: u8 = 0;
            crate::gl!(task.data[6] = GetLinkPlayerCount_2() as i16);
            crate::gl!(task.data[0] = 0);
            crate::gl!(task.data[5] = GetMultiplayerId_() as i16);
            crate::gl!(task.func = Some(Task_SendPacket));
            if Link_AnyPartnersPlayingRubyOrSapphire() != 0 {
                StorePtrInTaskData(
                    sSentRecord.link().cast(),
                    crate::global::Loan::to(crate::gl!(&task.data[tSentRecord])).cast(),
                );
                subTaskId = CreateTask(Some(Task_CopyReceiveBuffer), 80);
                crate::gl!(task.data[10] = subTaskId as i16);
                task_set(subTaskId, 0, taskId as i16);
                StorePtrInTaskData(
                    sReceivedRecords.link().cast(),
                    task_data_ptr(subTaskId, 5).cast(),
                );
                sRecordStructSize.set(4656);
            } else {
                StorePtrInTaskData(
                    sSentRecord.link().cast(),
                    crate::global::Loan::to(crate::gl!(&task.data[tSentRecord])).cast(),
                );
                subTaskId = CreateTask(Some(Task_CopyReceiveBuffer), 80);
                crate::gl!(task.data[10] = subTaskId as i16);
                task_set(subTaskId, 0, taskId as i16);
                StorePtrInTaskData(
                    sReceivedRecords.link().cast(),
                    task_data_ptr(subTaskId, 5).cast(),
                );
                sRecordStructSize.set(5188);
            }
        }
        5 if ({
            crate::gl!(task.data[10] += 1);
            crate::gl!(task.data[10])
        }) > 60 =>
        {
            crate::gl!(task.data[10] = 0);
            crate::gl!(task.data[0] = 2);
        }
        _ => {}
    }
}
pub(crate) fn Task_SendPacket(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            let recordData: crate::global::Loan<'_, u8> = LoadPtrFromTaskData(
                crate::global::Loan::to(crate::gl!(&task.data[tSentRecord])).cast(),
            )
            .cast::<u8>()
            .at(crate::gl!(task.data[tNumChunksSent]) as i32 * BUFFER_CHUNK_SIZE as i32)
            .cast();
            memcpy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                recordData.cast(),
                BUFFER_CHUNK_SIZE,
            );
            crate::gl!(task.data[tState] += 1);
        }
        1 => {
            if GetMultiplayerId() == 0 {
                SendBlockRequest(BLOCK_REQ_SIZE_200);
            }
            crate::gl!(task.data[tState] += 1);
        }
        2 => {}
        3 => {
            crate::gl!(task.data[tNumChunksSent] += 1);
            if crate::gl!(task.data[tNumChunksSent]) as u32 == sRecordStructSize.get() / 200 + 1 {
                crate::gl!(task.data[tState] += 1);
            } else {
                crate::gl!(task.data[tState] = 0);
            }
        }
        4 if crate::gl!(gTasks[crate::gl!(task.data[tCopyTaskId])].isActive) == 0 => {
            crate::gl!(task.func = Some(Task_SendPacket_SwitchToReceive));
        }
        _ => {}
    }
}
pub(crate) fn Task_CopyReceiveBuffer(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let status: u8 = GetBlockReceivedStatus();
    let mut handledPlayers: u8 = 0;
    if status == GetLinkPlayerCountAsBitFlags() {
        let mut i: u8 = 0;
        while i < GetLinkPlayerCount() {
            if shr_i32(status as i32, i as u32) & 1 != 0 {
                let dest: crate::global::Loan<'_, u8> = LoadPtrFromTaskData(
                    crate::global::Loan::to(crate::gl!(&task.data[tRecvRecords])).cast(),
                )
                .cast::<u8>()
                .at(crate::gl!(task.data[1 + i as i32]) as i32 * BUFFER_CHUNK_SIZE as i32)
                .cast::<u8>()
                .cast::<u8>()
                .at(sRecordStructSize.get() * i as u32)
                .cast();
                let src: crate::global::Loan<'_, u8> = GetPlayerRecvBuffer(i);
                if (crate::gl!(task.data[1 + i as i32]) as u32 + 1) * BUFFER_CHUNK_SIZE
                    > sRecordStructSize.get()
                {
                    memcpy(
                        dest.cast(),
                        src.cast(),
                        sRecordStructSize.get()
                            - crate::gl!(task.data[1 + i as i32]) as u32 * BUFFER_CHUNK_SIZE,
                    );
                } else {
                    memcpy(dest.cast(), src.cast(), BUFFER_CHUNK_SIZE);
                }
                ResetBlockReceivedFlag(i);
                crate::gl!(task.data[1 + i as i32] += 1);
                if crate::gl!(task.data[1 + i as i32]) as u32 == sRecordStructSize.get() / 200 + 1 {
                    handledPlayers += 1;
                }
            }
            i += 1;
        }
        task_set(
            crate::gl!(task.data[0]),
            0,
            task_get(crate::gl!(task.data[0]), 0) + 1,
        );
    }
    if handledPlayers == GetLinkPlayerCount() {
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_WaitReceivePacket(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gTasks[crate::gl!(task.data[tCopyTaskId])].isActive) == 0 {
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_ReceivePacket(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.func = Some(Task_WaitReceivePacket));
    if sReadyToReceive.get() == TRUE {
        ReceiveExchangePacket(crate::gl!(task.data[tMultiplayerId]) as u32);
    }
}
pub(crate) fn Task_SendPacket_SwitchToReceive(taskId: u8) {
    task_set_func(taskId, Some(Task_ReceivePacket));
    sReadyToReceive.set(TRUE);
}
fn LoadPtrFromTaskData(asShort: crate::global::Loan<'_, u16>) -> crate::global::Link<u8> {
    unsafe {
        crate::global::Link::new(
            ((*asShort as i32 | (*asShort.at(1) as i32) << 16) as usize as *mut c_void).cast(),
        )
    }
}
fn StorePtrInTaskData(
    records: crate::global::Loan<'_, u8>,
    mut asShort: crate::global::Loan<'_, u16>,
) {
    *asShort = records.addr() as u32 as u16;
    *asShort.at(1) = (records.addr() as u32 >> 16) as u16;
}
fn GetMultiplayerId_() -> u8 {
    GetMultiplayerId()
}
fn GetPlayerRecvBuffer(id: u8) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[id][0])).cast()
}
fn ShufflePlayerIndices(data: crate::global::Loan<'_, u32>) {
    let mut linkTrainerId: u32 = 0;
    let players: u32 = GetLinkPlayerCount() as u32;
    match players {
        2 => {
            for i in 0..2u32 {
                *data.at(i) = sPlayerIdxOrders_2Player[i] as u32;
            }
        }
        3 => {
            linkTrainerId = GetLinkPlayerTrainerId(0) % 2;
            for i in 0..3u32 {
                *data.at(i) = sPlayerIdxOrders_3Player[linkTrainerId][i] as u32;
            }
        }
        4 => {
            linkTrainerId = GetLinkPlayerTrainerId(0) % 9;
            for i in 0..4u32 {
                *data.at(i) = sPlayerIdxOrders_4Player[linkTrainerId][i] as u32;
            }
        }
        _ => {}
    }
}
fn ReceiveOldManData(records: crate::global::Loan<'_, OldMan>, recordSize: u32, multiplayerId: u8) {
    let mut version: u8 = 0;
    let mut language: u16 = 0;
    let mut mixIndices: CArray<u32, 4> = zeroed();
    ShufflePlayerIndices(crate::global::Loan::items(&mut mixIndices));
    let oldMan: crate::global::Loan<'_, OldMan> = records
        .cast::<u8>()
        .at(recordSize * mixIndices[multiplayerId])
        .cast::<OldMan>();
    version = ({
        let gl_i0 = mixIndices[multiplayerId];
        crate::gl!(gLinkPlayers[gl_i0].version)
    }) as u8;
    language = {
        let gl_i1 = mixIndices[multiplayerId];
        crate::gl!(gLinkPlayers[gl_i1].language)
    };
    if Link_AnyPartnersPlayingRubyOrSapphire() != 0 {
        SanitizeReceivedRubyOldMan(oldMan, version as u32, language as u32);
    } else {
        SanitizeReceivedEmeraldOldMan(oldMan, version as u32, language as u32);
    }
    memcpy(
        sOldManSave.link().cast(),
        {
            records
                .cast::<u8>()
                .at(recordSize * mixIndices[multiplayerId])
                .cast::<u8>()
        },
        64,
    );
    ResetMauvilleOldManFlag();
}
fn ReceiveBattleTowerData(
    records: crate::global::Loan<'_, u8>,
    recordSize: u32,
    multiplayerId: u8,
) {
    let mut battleTowerRecord: &crate::global::Global<EmeraldBattleTowerRecord> =
        crate::global::nothing();
    let mut btPokemon: &crate::global::Global<BattleTowerPokemon> = crate::global::nothing();
    let mut mixIndices: CArray<u32, 4> = zeroed();
    let mut i: i32 = 0;
    ShufflePlayerIndices(crate::global::Loan::items(&mut mixIndices));
    if Link_AnyPartnersPlayingRubyOrSapphire() != 0 {
        if RubyBattleTowerRecordToEmerald(
            records
                .cast::<u8>()
                .at(recordSize * mixIndices[multiplayerId])
                .cast::<u8>()
                .cast::<RSBattleTowerRecord>()
                .r(),
            records
                .cast::<u8>()
                .at(recordSize * multiplayerId as u32)
                .cast(),
        ) == TRUE as u32
        {
            battleTowerRecord = (records
                .cast::<u8>()
                .at(recordSize * multiplayerId as u32)
                .cast::<u8>()
                .cast::<EmeraldBattleTowerRecord>())
            .r();
            crate::gl!(
                battleTowerRecord.language = ({
                    let gl_i2 = mixIndices[multiplayerId];
                    crate::gl!(gLinkPlayers[gl_i2].language)
                }) as u8
            );
            CalcEmeraldBattleTowerChecksum(crate::global::Loan::to(battleTowerRecord));
        }
    } else {
        memcpy(
            records
                .cast::<u8>()
                .at(recordSize * multiplayerId as u32)
                .cast(),
            records
                .cast::<u8>()
                .at(recordSize * mixIndices[multiplayerId])
                .cast(),
            236,
        );
        battleTowerRecord = (records
            .cast::<u8>()
            .at(recordSize * multiplayerId as u32)
            .cast::<u8>()
            .cast::<EmeraldBattleTowerRecord>())
        .r();
        i = 0;
        while i
            < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
                3
            } else {
                if 4 >= 2 { 4 } else { 2 }
            })
        {
            btPokemon = crate::gl!(&battleTowerRecord.party[i]);
            if crate::gl!(btPokemon.species) != SPECIES_NONE
                && IsStringJapanese(crate::global::Loan::to(crate::gl!(&btPokemon.nickname[0])))
                    != 0
            {
                ConvertInternationalString(
                    crate::global::Loan::to(crate::gl!(&btPokemon.nickname[0])),
                    LANGUAGE_JAPANESE,
                );
            }
            i += 1;
        }
        CalcEmeraldBattleTowerChecksum(crate::global::Loan::to(battleTowerRecord));
    }
    PutNewBattleTowerRecord(
        (records
            .cast::<u8>()
            .at(recordSize * multiplayerId as u32)
            .cast::<u8>()
            .cast::<EmeraldBattleTowerRecord>())
        .r(),
    );
}
fn ReceiveLilycoveLadyData(
    records: crate::global::Loan<'_, LilycoveLady>,
    recordSize: u32,
    multiplayerId: u8,
) {
    let mut lilycoveLady: crate::global::Loan<'_, LilycoveLady> = crate::global::Link::NULL;
    let mut mixIndices: CArray<u32, 4> = zeroed();
    ShufflePlayerIndices(crate::global::Loan::items(&mut mixIndices));
    memcpy(
        {
            records
                .cast::<u8>()
                .at(recordSize * multiplayerId as u32)
                .cast::<u8>()
        },
        sLilycoveLadySave.link().cast(),
        64,
    );
    if GetLilycoveLadyId() == 0 {
        lilycoveLady = Alloc(64).cast();
        if lilycoveLady.is_null() {
            return;
        }
        crate::c::copy(
            lilycoveLady.cast::<u8>(),
            sLilycoveLadySave.link().cast::<u8>(),
            64,
        );
    } else {
        lilycoveLady = crate::global::Link::NULL;
    }
    memcpy(
        sLilycoveLadySave.link().cast(),
        {
            records
                .cast::<u8>()
                .at(recordSize * mixIndices[multiplayerId])
                .cast::<u8>()
        },
        64,
    );
    ResetLilycoveLadyForRecordMix();
    if !lilycoveLady.is_null() {
        QuizLadyClearQuestionForRecordMix(lilycoveLady);
        Free(lilycoveLady.cast());
    }
}
fn GetDaycareMailItemId(mail: &crate::global::Global<DaycareMail>) -> u8 {
    crate::gl!(mail.message.itemId) as u8
}
fn SwapDaycareMail(
    records: crate::global::Loan<'_, RecordMixingDaycareMail>,
    recordSize: u32,
    idxs: crate::global::Loan<'_, CArray<u8, 2>>,
    playerSlot1: u8,
    playerSlot2: u8,
) {
    let mut temp: DaycareMail = zeroed();
    let mixMail1: &crate::global::Global<RecordMixingDaycareMail> = crate::global::cell(
        (records.ptr() as *mut c_void as *mut u8).at(recordSize * (*idxs.at(playerSlot1))[0] as u32)
            as *mut c_void as *mut RecordMixingDaycareMail,
    );
    memcpy(
        crate::global::Loan::of(&mut temp).cast(),
        crate::global::Loan::to(crate::gl!(&mixMail1.mail[(*idxs.at(playerSlot1))[1]])).cast(),
        56,
    );
    let mixMail2: &crate::global::Global<RecordMixingDaycareMail> = crate::global::cell(
        (records.ptr() as *mut c_void as *mut u8).at(recordSize * (*idxs.at(playerSlot2))[0] as u32)
            as *mut c_void as *mut RecordMixingDaycareMail,
    );
    memcpy(
        crate::global::Loan::to(crate::gl!(&mixMail1.mail[(*idxs.at(playerSlot1))[1]])).cast(),
        crate::global::Loan::to(crate::gl!(&mixMail2.mail[(*idxs.at(playerSlot2))[1]])).cast(),
        56,
    );
    memcpy(
        crate::global::Loan::to(crate::gl!(&mixMail2.mail[(*idxs.at(playerSlot2))[1]])).cast(),
        crate::global::Loan::of(&mut temp).cast(),
        56,
    );
}
fn CalculateDaycareMailRandSum(src: crate::global::Loan<'_, u8>) {
    let mut sum: u8 = 0;
    for i in 0..256i32 {
        sum += *src.at(i);
    }
    sDaycareMailRandSum.set(sum);
}
fn GetDaycareMailRandSum() -> u8 {
    sDaycareMailRandSum.get()
}
fn ReceiveDaycareMailData(
    records: crate::global::Link<RecordMixingDaycareMail>,
    recordSize: u32,
    multiplayerId: u8,
    shows: crate::global::Loan<'_, TVShow>,
) {
    let mut j: u16 = 0;
    let mut mixMail: &crate::global::Global<RecordMixingDaycareMail> = crate::global::nothing();
    let mut playerSlot1: u8 = 0;
    let mut playerSlot2: u8 = 0;
    let mut ptr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut unusedArr1: CArray<u8, 4> = zeroed();
    let mut unusedArr2: CArray<u8, 4> = zeroed();
    let mut unusedMixMail: CArray<crate::global::Link<RecordMixingDaycareMail>, 4> = zeroed();
    let mut canHoldItem: CArray<CArray<u8, 2>, 4> = zeroed();
    let mut idxs: CArray<CArray<u8, 2>, 4> = zeroed();
    let oldSeed: u16 = Random2();
    SeedRng2(crate::gl!(gLinkPlayers[0].trainerId) as u16);
    let linkPlayerCount: u8 = GetLinkPlayerCount();
    for i in 0..(MAX_LINK_PLAYERS as u16) {
        unusedArr1[i] = 0xFF;
        unusedArr2[i] = 0;
        canHoldItem[i][0] = 0;
        canHoldItem[i][1] = FALSE;
    }
    let anyRS: u32 = Link_AnyPartnersPlayingRubyOrSapphire();
    let mut i: u16 = 0;
    while i < GetLinkPlayerCount() as u16 {
        let mut language: u32 = 0;
        let mut version: u32 = 0;
        mixMail = crate::global::cell(
            (records.ptr() as *mut c_void as *mut u8).at(i as u32 * recordSize) as *mut c_void
                as *mut RecordMixingDaycareMail,
        );
        language = crate::gl!(gLinkPlayers[i].language) as u32;
        version = crate::gl!(gLinkPlayers[i].version) as u32 & 0xFF;
        j = 0;
        while (j as u32) < crate::gl!(mixMail.numDaycareMons) {
            'l3: {
                let mut otNameLanguage: u16 = 0;
                let mut nicknameLanguage: u16 = 0;
                let daycareMail: &crate::global::Global<DaycareMail> = crate::gl!(&mixMail.mail[j]);
                if crate::gl!(daycareMail.message.itemId) == ITEM_NONE {
                    break 'l3;
                }
                if anyRS != 0 {
                    if StringLength(crate::global::View::of_cell(crate::gl!(
                        &daycareMail.otName[0]
                    ))) <= 5
                    {
                        otNameLanguage = LANGUAGE_JAPANESE as u16;
                    } else {
                        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
                            &daycareMail.otName[0]
                        )));
                        otNameLanguage = language as u16;
                    }
                    if crate::gl!(daycareMail.monName[0]) == EXT_CTRL_CODE_BEGIN
                        && crate::gl!(daycareMail.monName[1]) == EXT_CTRL_CODE_JPN
                    {
                        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
                            &daycareMail.monName[0]
                        )));
                        nicknameLanguage = LANGUAGE_JAPANESE as u16;
                    } else {
                        nicknameLanguage = language as u16;
                    }
                    if version == VERSION_RUBY as u32 || version == VERSION_SAPPHIRE as u32 {
                        crate::gl!(daycareMail.set_gameLanguage(otNameLanguage as u8));
                        crate::gl!(daycareMail.set_monLanguage(nicknameLanguage as u8));
                    }
                } else if language == LANGUAGE_JAPANESE as u32 {
                    if IsStringJapanese(crate::global::Loan::to(crate::gl!(&daycareMail.otName[0])))
                        != 0
                    {
                        crate::gl!(daycareMail.set_gameLanguage(LANGUAGE_JAPANESE));
                    } else {
                        crate::gl!(daycareMail.set_gameLanguage(GAME_LANGUAGE));
                    }
                    if IsStringJapanese(crate::global::Loan::to(crate::gl!(
                        &daycareMail.monName[0]
                    ))) != 0
                    {
                        crate::gl!(daycareMail.set_monLanguage(LANGUAGE_JAPANESE));
                    } else {
                        crate::gl!(daycareMail.set_monLanguage(GAME_LANGUAGE));
                    }
                }
            }
            j += 1;
        }
        i += 1;
    }
    let mut numDaycareCanHold: u8 = 0;
    for i in 0..(linkPlayerCount as u16) {
        'l5: {
            mixMail = crate::global::cell(
                (records.ptr() as *mut c_void as *mut u8).at(i as u32 * recordSize) as *mut c_void
                    as *mut RecordMixingDaycareMail,
            );
            if crate::gl!(mixMail.numDaycareMons) == 0 {
                break 'l5;
            }
            j = 0;
            while (j as u32) < crate::gl!(mixMail.numDaycareMons) {
                if crate::gl!(mixMail.cantHoldItem[j]) == 0 {
                    canHoldItem[i][j] = TRUE;
                }
                j += 1;
            }
        }
    }
    j = 0;
    i = 0;
    while i < linkPlayerCount as u16 {
        mixMail = crate::global::cell(
            (records.ptr() as *mut c_void as *mut u8).at(i as u32 * recordSize) as *mut c_void
                as *mut RecordMixingDaycareMail,
        );
        if canHoldItem[i][0] == 1 || canHoldItem[i][1] == 1 {
            numDaycareCanHold += 1;
        }
        if canHoldItem[i][0] == 1 && canHoldItem[i][1] == 0 {
            idxs[j][0] = i as u8;
            idxs[j][1] = 0;
            j += 1;
        } else if canHoldItem[i][0] == 0 && canHoldItem[i][1] == 1 {
            idxs[j][0] = i as u8;
            idxs[j][1] = 1;
            j += 1;
        } else if canHoldItem[i][0] == 1 && canHoldItem[i][1] == 1 {
            idxs[j][0] = i as u8;
            let itemId1: u32 = GetDaycareMailItemId(crate::gl!(&mixMail.mail[0])) as u32;
            let itemId2: u32 = GetDaycareMailItemId(crate::gl!(&mixMail.mail[1])) as u32;
            if itemId1 == 0 && itemId2 == 0 || itemId1 != 0 && itemId2 != 0 {
                idxs[j][1] = (Random2() as i32 % 2) as u8;
            } else if itemId1 != 0 && itemId2 == 0 {
                idxs[j][1] = 0;
            } else if itemId1 == 0 && itemId2 != 0 {
                idxs[j][1] = 1;
            }
            j += 1;
        }
        i += 1;
    }
    for i in 0..(MAX_LINK_PLAYERS as u16) {
        mixMail = (records.at(multiplayerId as u32 * recordSize)).r();
        unusedMixMail[i] = crate::global::Loan::to(mixMail);
    }
    let tableId: u8 = (GetDaycareMailRandSum() as i32 % 3) as u8;
    match numDaycareCanHold {
        2 => {
            SwapDaycareMail(
                records,
                recordSize,
                crate::global::Loan::items(&mut idxs),
                0,
                1,
            );
        }
        3 => {
            playerSlot1 = sDaycareMailSwapIds_3Player[tableId][0];
            playerSlot2 = sDaycareMailSwapIds_3Player[tableId][1];
            SwapDaycareMail(
                records,
                recordSize,
                crate::global::Loan::items(&mut idxs),
                playerSlot1,
                playerSlot2,
            );
        }
        4 => {
            ptr = crate::global::Loan::items(&mut idxs).cast();
            playerSlot1 = sDaycareMailSwapIds_4Player[tableId][0];
            playerSlot2 = sDaycareMailSwapIds_4Player[tableId][1];
            SwapDaycareMail(
                records,
                recordSize,
                ptr.cast::<CArray<u8, 2>>(),
                playerSlot1,
                playerSlot2,
            );
            playerSlot1 = sDaycareMailSwapIds_4Player[tableId][2];
            playerSlot2 = sDaycareMailSwapIds_4Player[tableId][3];
            SwapDaycareMail(
                records,
                recordSize,
                ptr.cast::<CArray<u8, 2>>(),
                playerSlot1,
                playerSlot2,
            );
        }
        _ => {}
    }
    mixMail = crate::global::cell(
        (records.ptr() as *mut c_void as *mut u8).at(multiplayerId as u32 * recordSize)
            as *mut c_void as *mut RecordMixingDaycareMail,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).daycare.mons[0].mail
        ))
        .cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&mixMail.mail[0])).cast::<u8>(),
        56,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).daycare.mons[1].mail
        ))
        .cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&mixMail.mail[1])).cast::<u8>(),
        56,
    );
    SeedRng(oldSeed);
}
fn ReceiveGiftItem(item: crate::global::Loan<'_, u16>, multiplayerId: u8) {
    if multiplayerId != 0 && *item != ITEM_NONE && GetPocketByItemId(*item) == POCKET_KEY_ITEMS {
        if CheckBagHasItem(*item, 1) == 0
            && CheckPCHasItem(*item, 1) == 0
            && AddBagItem(*item, 1) != 0
        {
            VarSet(VAR_TEMP_RECORD_MIX_GIFT_ITEM, *item);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::View::of_cell(crate::gl!(&gLinkPlayers[0].name[0])),
            );
            if *item == ITEM_EON_TICKET {
                FlagSet(FLAG_ENABLE_SHIP_SOUTHERN_ISLAND);
            }
        } else {
            VarSet(VAR_TEMP_RECORD_MIX_GIFT_ITEM, ITEM_NONE);
        }
    }
}
pub(crate) fn Task_DoRecordMixing(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            crate::gl!(task.data[tState] += 1);
        }
        1 => {
            if Link_AnyPartnersPlayingRubyOrSapphire() != 0 {
                crate::gl!(task.data[tState] += 1);
            } else {
                crate::gl!(task.data[tState] = 6);
            }
        }
        2 => {
            SetContinueGameWarpStatusToDynamicWarp();
            WriteSaveBlock2();
            crate::gl!(task.data[tState] += 1);
        }
        3 => {
            if WriteSaveBlock1Sector() != 0 {
                ClearContinueGameWarpStatus2();
                crate::gl!(task.data[tState] = 4);
                crate::gl!(task.data[1] = 0);
            }
        }
        4 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 10
            {
                SetCloseLinkCallback();
                crate::gl!(task.data[tState] += 1);
            }
        }
        5 => {
            if gReceivedRemoteLinkPlayers.get() == FALSE {
                DestroyTask(taskId);
            }
        }
        6 => {
            if Rfu_SetLinkRecovery(FALSE as u32) == 0 {
                CreateTask(Some(Task_LinkFullSave), 5);
                crate::gl!(task.data[tState] += 1);
            }
        }
        7 => {
            if FuncIsActiveTask(Some(Task_LinkFullSave)) == 0 {
                if gWirelessCommType.get() != 0 {
                    Rfu_SetLinkRecovery(TRUE as u32);
                    crate::gl!(task.data[tState] = 8);
                } else {
                    crate::gl!(task.data[tState] = 4);
                }
            }
        }
        8 => {
            SetLinkStandbyCallback();
            crate::gl!(task.data[tState] += 1);
        }
        9 if IsLinkTaskFinished() != 0 => {
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn GetSavedApprentices(
    mut dst: crate::global::Loan<'_, Apprentice>,
    src: crate::global::Loan<'_, Apprentice>,
) {
    let mut id: i32 = 0;
    (*dst).playerName[0] = EOS;
    (*dst.at(1)).playerName[0] = EOS;
    *dst = *src;
    let mut oldPlayerApprenticeSaveId: i32 = 0;
    let mut numOldPlayerApprentices: i32 = 0;
    let mut apprenticeSaveId: i32 = 0;
    let mut numMixApprentices: i32 = 0;
    for i in 0..2i32 {
        id = (i + crate::gl!((crate::save_blocks::save2()).playerApprentice.saveId()) as i32) % 3
            + 1;
        if (*src.at(id)).playerName[0] != EOS {
            if GetTrainerId(
                crate::global::Loan::to(crate::gl!(&(src.at(id).r()).playerId[0])).rom(),
            ) != GetTrainerId(crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save2()).playerTrainerId[0]
            ))) {
                numMixApprentices += 1;
                apprenticeSaveId = id;
            }
            if GetTrainerId(
                crate::global::Loan::to(crate::gl!(&(src.at(id).r()).playerId[0])).rom(),
            ) == GetTrainerId(crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save2()).playerTrainerId[0]
            ))) {
                numOldPlayerApprentices += 1;
                oldPlayerApprenticeSaveId = id;
            }
        }
    }
    if numMixApprentices == 0 && numOldPlayerApprentices != 0 {
        numMixApprentices = numOldPlayerApprentices;
        apprenticeSaveId = oldPlayerApprenticeSaveId;
    }
    match numMixApprentices {
        1 => {
            *dst.at(1) = *src.at(apprenticeSaveId);
        }
        2 => {
            if Random2() > 0x3333 {
                *dst.at(1) = *src.at(crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.saveId()
                ) as i32
                    + 1);
            } else {
                *dst.at(1) = *src.at((crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.saveId()
                ) as i32
                    + 1)
                    % 3
                    + 1);
            }
        }
        _ => {}
    }
}
pub fn GetPlayerHallRecords(dst: &crate::global::Global<PlayerHallRecords>) {
    let mut i: i32 = 0;
    while i < HALL_FACILITIES_COUNT {
        for j in 0..FRONTIER_LVL_MODE_COUNT {
            CopyTrainerId(
                crate::global::Loan::to(crate::gl!(&dst.onePlayer[i][j].id[0])),
                crate::global::View::of_cell(crate::gl!(
                    &(crate::save_blocks::save2()).playerTrainerId[0]
                )),
            );
            crate::gl!(dst.onePlayer[i][j].language = GAME_LANGUAGE);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&dst.onePlayer[i][j].name[0])),
                crate::global::View::of_cell(crate::gl!(
                    &(crate::save_blocks::save2()).playerName[0]
                )),
            );
        }
        i += 1;
    }
    for j in 0..FRONTIER_LVL_MODE_COUNT {
        crate::gl!(dst.twoPlayers[j].language = GAME_LANGUAGE);
        CopyTrainerId(
            crate::global::Loan::to(crate::gl!(&dst.twoPlayers[j].id1[0])),
            crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save2()).playerTrainerId[0]
            )),
        );
        CopyTrainerId(
            crate::global::Loan::to(crate::gl!(&dst.twoPlayers[j].id2[0])),
            crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save2()).frontier.opponentTrainerIds[j][0]
            )),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&dst.twoPlayers[j].name1[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&dst.twoPlayers[j].name2[0])),
            crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save2()).frontier.opponentNames[j][0]
            )),
        );
    }
    for i in 0..FRONTIER_LVL_MODE_COUNT {
        crate::gl!(
            dst.onePlayer[0][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.towerRecordWinStreaks[0][i])
        );
        crate::gl!(
            dst.onePlayer[1][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.towerRecordWinStreaks[1][i])
        );
        crate::gl!(
            dst.onePlayer[2][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.towerRecordWinStreaks[2][i])
        );
        crate::gl!(
            dst.onePlayer[3][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.domeRecordWinStreaks[0][i])
        );
        crate::gl!(
            dst.onePlayer[4][i].winStreak = crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .palaceRecordWinStreaks[0][i]
            )
        );
        crate::gl!(
            dst.onePlayer[5][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.arenaRecordStreaks[i])
        );
        crate::gl!(
            dst.onePlayer[6][i].winStreak = crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .factoryRecordWinStreaks[0][i]
            )
        );
        crate::gl!(
            dst.onePlayer[7][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.pikeRecordStreaks[i])
        );
        crate::gl!(
            dst.onePlayer[8][i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.pyramidRecordStreaks[i])
        );
        crate::gl!(
            dst.twoPlayers[i].winStreak =
                crate::gl!((crate::save_blocks::save2()).frontier.towerRecordWinStreaks[3][i])
        );
    }
}
fn IsApprenticeAlreadySaved(
    mixApprentice: &crate::global::Global<Apprentice>,
    apprentices: crate::global::Loan<'_, Apprentice>,
) -> u32 {
    for i in 0..APPRENTICE_COUNT {
        if GetTrainerId(crate::global::View::of_cell(crate::gl!(
            &mixApprentice.playerId[0]
        ))) == GetTrainerId(
            crate::global::Loan::to(crate::gl!(&(apprentices.at(i).r()).playerId[0])).rom(),
        ) && crate::gl!(mixApprentice.number) == (*apprentices.at(i)).number
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn ReceiveApprenticeData(
    records: crate::global::Loan<'_, Apprentice>,
    recordSize: u32,
    multiplayerId: u32,
) {
    let mut mixIndices: CArray<u32, 4> = zeroed();
    let mut apprenticeSaveId: u32 = 0;
    ShufflePlayerIndices(crate::global::Loan::items(&mut mixIndices));
    let mixApprentice: crate::global::Loan<'_, Apprentice> = records
        .cast::<u8>()
        .at(recordSize * mixIndices[multiplayerId])
        .cast::<Apprentice>();
    let mut numApprentices: i32 = 0;
    let mut apprenticeId: i32 = 0;
    let mut i: i32 = 0;
    while i < 2 {
        if (*mixApprentice.at(i)).playerName[0] != EOS
            && IsApprenticeAlreadySaved(
                (mixApprentice.at(i)).r(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).apprentices[0])),
            ) == 0
        {
            numApprentices += 1;
            apprenticeId = i;
        }
        i += 1;
    }
    match numApprentices {
        1 => {
            apprenticeSaveId =
                crate::gl!((crate::save_blocks::save2()).playerApprentice.saveId()) as u32 + 1;
            crate::gl!(
                (crate::save_blocks::save2()).apprentices[apprenticeSaveId] =
                    *mixApprentice.at(apprenticeId)
            );
            crate::gl!((crate::save_blocks::save2()).playerApprentice.set_saveId(
                ((crate::gl!((crate::save_blocks::save2()).playerApprentice.saveId()) as i32 + 1)
                    % 3) as u8,
            ));
        }
        2 => {
            for i in 0..2i32 {
                apprenticeSaveId = (((i ^ 1)
                    + crate::gl!((crate::save_blocks::save2()).playerApprentice.saveId()) as i32)
                    % 3) as u32
                    + 1;
                crate::gl!(
                    (crate::save_blocks::save2()).apprentices[apprenticeSaveId] =
                        *mixApprentice.at(i)
                );
            }
            crate::gl!((crate::save_blocks::save2()).playerApprentice.set_saveId(
                ((crate::gl!((crate::save_blocks::save2()).playerApprentice.saveId()) as i32 + 2)
                    % 3) as u8,
            ));
        }
        _ => {}
    }
}
fn GetNewHallRecords(
    dst: &crate::global::Global<RecordMixingHallRecords>,
    mut records: crate::global::Loan<'_, u8>,
    recordSize: u32,
    multiplayerId: u32,
    linkPlayerCount: i32,
) {
    let mut repeatTrainers: i32 = 0;
    let mut k: i32 = 0;
    let mut i: i32 = 0;
    while i < linkPlayerCount {
        if i as u32 != multiplayerId {
            {
                let gl_v = records.ptr().cast();
                let gl_i0 = {
                    let t1 = k;
                    k += 1;
                    t1
                };
                crate::gl!(
                    sPartnerHallRecords[gl_i0] = unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(gl_v)
                    }
                )
            };
        }
        if k == HALL_RECORDS_COUNT {
            break;
        }
        records = records.cast::<u8>().at(recordSize).cast();
        i += 1;
    }
    for i in 0..HALL_FACILITIES_COUNT {
        for j in 0..FRONTIER_LVL_MODE_COUNT {
            k = 0;
            while k < HALL_RECORDS_COUNT {
                crate::gl!(
                    dst.hallRecords1P[i][j][k] =
                        crate::gl!((crate::save_blocks::save2()).hallRecords1P[i][j][k])
                );
                k += 1;
            }
            for k in 0..(linkPlayerCount - 1) {
                repeatTrainers = 0;
                for l in 0..HALL_RECORDS_COUNT {
                    if GetTrainerId(crate::global::View::of_cell(crate::gl!(
                        &dst.hallRecords1P[i][j][l].id[0]
                    ))) == GetTrainerId(unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(
                            (*crate::gl!(sPartnerHallRecords[k])).onePlayer[i][j]
                                .id
                                .as_mut_ptr(),
                        )
                    }) {
                        repeatTrainers += 1;
                        if crate::gl!(dst.hallRecords1P[i][j][l].winStreak)
                            < (*crate::gl!(sPartnerHallRecords[k])).onePlayer[i][j].winStreak
                        {
                            crate::gl!(
                                dst.hallRecords1P[i][j][l] =
                                    (*crate::gl!(sPartnerHallRecords[k])).onePlayer[i][j]
                            );
                        }
                    }
                }
                if repeatTrainers == 0 {
                    crate::gl!(
                        dst.hallRecords1P[i][j][k + HALL_RECORDS_COUNT] =
                            (*crate::gl!(sPartnerHallRecords[k])).onePlayer[i][j]
                    );
                }
            }
        }
    }
    for j in 0..FRONTIER_LVL_MODE_COUNT {
        k = 0;
        while k < HALL_RECORDS_COUNT {
            crate::gl!(
                dst.hallRecords2P[j][k] =
                    crate::gl!((crate::save_blocks::save2()).hallRecords2P[j][k])
            );
            k += 1;
        }
        for k in 0..(linkPlayerCount - 1) {
            repeatTrainers = 0;
            for l in 0..HALL_RECORDS_COUNT {
                if GetTrainerId(crate::global::View::of_cell(crate::gl!(
                    &dst.hallRecords2P[j][l].id1[0]
                ))) == GetTrainerId(unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(
                        (*crate::gl!(sPartnerHallRecords[k])).twoPlayers[j]
                            .id1
                            .as_mut_ptr(),
                    )
                }) && GetTrainerId(crate::global::View::of_cell(crate::gl!(
                    &dst.hallRecords2P[j][l].id2[0]
                ))) == GetTrainerId(unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(
                        (*crate::gl!(sPartnerHallRecords[k])).twoPlayers[j]
                            .id2
                            .as_mut_ptr(),
                    )
                }) {
                    repeatTrainers += 1;
                    if crate::gl!(dst.hallRecords2P[j][l].winStreak)
                        < (*crate::gl!(sPartnerHallRecords[k])).twoPlayers[j].winStreak
                    {
                        crate::gl!(
                            dst.hallRecords2P[j][l] =
                                (*crate::gl!(sPartnerHallRecords[k])).twoPlayers[j]
                        );
                    }
                }
            }
            if repeatTrainers == 0 {
                crate::gl!(
                    dst.hallRecords2P[j][k + HALL_RECORDS_COUNT] =
                        (*crate::gl!(sPartnerHallRecords[k])).twoPlayers[j]
                );
            }
        }
    }
}
fn FillWinStreakRecords1P(
    playerRecords: crate::global::Loan<'_, RankingHall1P>,
    mixRecords: crate::global::Loan<'_, RankingHall1P>,
) {
    for i in 0..HALL_RECORDS_COUNT {
        let mut highestWinStreak: i32 = 0;
        let mut highestId: i32 = -1;
        for j in 0..6i32 {
            if (*mixRecords.at(j)).winStreak as i32 > highestWinStreak {
                highestId = j;
                highestWinStreak = (*mixRecords.at(j)).winStreak as i32;
            }
        }
        if highestId >= 0 {
            *playerRecords.at(i) = *mixRecords.at(highestId);
            (*mixRecords.at(highestId)).winStreak = 0;
        }
    }
}
fn FillWinStreakRecords2P(
    playerRecords: crate::global::Loan<'_, RankingHall2P>,
    mixRecords: crate::global::Loan<'_, RankingHall2P>,
) {
    for i in 0..HALL_RECORDS_COUNT {
        let mut highestWinStreak: i32 = 0;
        let mut highestId: i32 = -1;
        for j in 0..6i32 {
            if (*mixRecords.at(j)).winStreak as i32 > highestWinStreak {
                highestId = j;
                highestWinStreak = (*mixRecords.at(j)).winStreak as i32;
            }
        }
        if highestId >= 0 {
            *playerRecords.at(i) = *mixRecords.at(highestId);
            (*mixRecords.at(highestId)).winStreak = 0;
        }
    }
}
fn SaveHighestWinStreakRecords(mixHallRecords: &crate::global::Global<RecordMixingHallRecords>) {
    for i in 0..HALL_FACILITIES_COUNT {
        for j in 0..FRONTIER_LVL_MODE_COUNT {
            FillWinStreakRecords1P(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2()).hallRecords1P[i][j][0]
                )),
                crate::global::Loan::to(crate::gl!(&mixHallRecords.hallRecords1P[i][j][0])),
            );
        }
    }
    for j in 0..FRONTIER_LVL_MODE_COUNT {
        FillWinStreakRecords2P(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save2()).hallRecords2P[j][0]
            )),
            crate::global::Loan::to(crate::gl!(&mixHallRecords.hallRecords2P[j][0])),
        );
    }
}
fn ReceiveRankingHallRecords(
    records: crate::global::Loan<'_, PlayerHallRecords>,
    recordSize: u32,
    multiplayerId: u32,
) {
    let linkPlayerCount: u8 = GetLinkPlayerCount();
    let mixHallRecords: crate::global::Loan<'_, RecordMixingHallRecords> = AllocZeroed(2064).cast();
    GetNewHallRecords(
        mixHallRecords.r(),
        records.cast(),
        recordSize,
        multiplayerId,
        linkPlayerCount as i32,
    );
    SaveHighestWinStreakRecords(mixHallRecords.r());
    Free(mixHallRecords.cast());
}
fn GetRecordMixingDaycareMail(dst: &crate::global::Global<RecordMixingDaycareMail>) {
    crate::gl!(
        sRecordMixMail.mail[0] = crate::gl!((crate::save_blocks::save1()).daycare.mons[0].mail)
    );
    crate::gl!(
        sRecordMixMail.mail[1] = crate::gl!((crate::save_blocks::save1()).daycare.mons[1].mail)
    );
    InitDaycareMailRecordMixing(
        crate::gl!(&(crate::save_blocks::save1()).daycare),
        crate::gl!(&sRecordMixMail),
    );
    dst.set(*sRecordMixMailSave.link());
}
fn SanitizeDaycareMailForRuby(src: &crate::global::Global<RecordMixingDaycareMail>) {
    let mut i: i32 = 0;
    while (i as u32) < crate::gl!(src.numDaycareMons) {
        let mail: &crate::global::Global<DaycareMail> = crate::gl!(&src.mail[i]);
        if crate::gl!(mail.message.itemId) != ITEM_NONE {
            if crate::gl!(mail.gameLanguage()) != LANGUAGE_JAPANESE {
                PadNameString(
                    crate::global::Loan::to(crate::gl!(&mail.otName[0])),
                    EXT_CTRL_CODE_BEGIN,
                );
            }
            ConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&mail.monName[0])),
                crate::gl!(mail.monLanguage()),
            );
        }
        i += 1;
    }
}
fn SanitizeRubyBattleTowerRecord(src: &crate::global::Global<RSBattleTowerRecord>) {}
fn SanitizeEmeraldBattleTowerRecord(dst: &crate::global::Global<EmeraldBattleTowerRecord>) {
    let mut i: i32 = 0;
    while i
        < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
            3
        } else {
            if 4 >= 2 { 4 } else { 2 }
        })
    {
        let towerMon: &crate::global::Global<BattleTowerPokemon> = crate::gl!(&dst.party[i]);
        if crate::gl!(towerMon.species) != SPECIES_NONE {
            StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(&towerMon.nickname[0])));
        }
        i += 1;
    }
    CalcEmeraldBattleTowerChecksum(crate::global::Loan::to(dst));
}
