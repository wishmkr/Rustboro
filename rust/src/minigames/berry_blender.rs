//! Translated from `src/berry_blender.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetVBlankCallback, gSoftResetDisabled};
use crate::battle_records::gRecordsWindowId;
use crate::berry::GetBerryInfo;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0,
    ResetBgsAndClearDma3BusyFlags, SetBgAffine, ShowBg, UnsetBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::FlagGet;
use crate::ffi::gSpecialVar_0x8004;
use crate::gpu_regs::{SetGpuReg, SetGpuRegBits};
use crate::item::{IsBagPocketNonEmpty, RemoveBagItem};
use crate::item_menu::{ChooseBerryForMachine, gSpecialVar_ItemId};
use crate::item_menu_icons::CreateSpinningBerrySprite;
use crate::link::{
    ClearLinkCallback, GetBlockReceivedStatus, GetLinkPlayerCount, GetLinkPlayerCountAsBitFlags,
    GetMultiplayerId, IsLinkTaskFinished, ResetBlockReceivedFlags, SendBlock, SendBlockRequest,
    SetBerryBlenderLinkCallback, SetCloseLinkCallback, SetLinkDebugValues, SetLinkStandbyCallback,
    SetWirelessCommType0, gLinkPlayers, gLinkType, gReceivedRemoteLinkPlayers, gWirelessCommType,
};
use crate::link::{gBlockSendBuffer, gRecvCmds, gSendCmd};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::load_save::gSaveBlock1Ptr;
use crate::m4a::{
    gMPlayInfo_BGM, gMPlayInfo_SE2, m4aMPlayPitchControl, m4aMPlayStop, m4aMPlayTempoControl,
};
use crate::menu::{
    AddTextPrinterParameterized4, ClearDialogWindowAndFrameToTransparent,
    ClearStdWindowAndFrameToTransparent, CreateYesNoMenu, DrawDialogFrameWithCustomTileAndPalette,
    DrawStdFrameWithCustomTileAndPalette, DrawStdWindowFrame, GetPlayerTextSpeedDelay,
    Menu_LoadStdPalAt, Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::new_game::gEnableContestDebugging;
use crate::overworld::{CB2_ReturnToFieldContinueScriptPlayMapMusic, IncrementGameStat};
use crate::palette::{
    BeginFastPaletteFade, BeginNormalPaletteFade, LoadPalette, TransferPlttBuffer,
    UpdatePaletteFade, gPaletteFade,
};
use crate::pokeblock::{
    AddPokeblock, GetFirstFreePokeblockSlot, GetHighestPokeblocksFlavorLevel, GetPokeblocksFeel,
    GetPokeblocksFlavor,
};
use crate::random::Random;
use crate::save::{WriteSaveBlock1Sector, WriteSaveBlock2};
use crate::sound::{GetCurrentMapMusic, IsFanfareTaskInactive, PlayBGM, PlayFanfare, PlaySE};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::ConvertInternationalString;
use crate::string_util::gStringVar4;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_get, task_set};
use crate::text::{DeactivateAllTextPrinters, IsTextPrinterActive, RunTextPrinters};
use crate::text_window::{LoadMessageBoxGfx, LoadUserWindowBorderGfx};
use crate::tv::{IncrementDailyBerryBlender, Put3CheersForPokeblocksOnTheAir};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ConvertIntToDecimalStringN` with this module's view of its types.
#[inline]
fn ConvertIntToDecimalStringN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: i32,
    a2: i32,
    a3: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::ConvertIntToDecimalStringN(a0 as _, a1, a2, a3).cast()
}
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
}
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
/// `GetDecompressedDataSize` with this module's view of its types.
#[inline]
fn GetDecompressedDataSize(a0: crate::global::Loan<'_, u32>) -> u32 {
    crate::decompress::GetDecompressedDataSize(a0.rom().cast())
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCompare` with this module's view of its types.
#[inline]
fn StringCompare(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>) -> i32 {
    crate::string_util::StringCompare(a0.rom().cast(), a1.rom().cast())
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const sState: usize = 0;
const sTargetY: usize = 0;
const tDidInput: usize = 0;
const tTimer: usize = 0;
const sX: usize = 1;
const sYPos: usize = 1;
const tDelay: usize = 1;
const sDelay: usize = 2;
const sY: usize = 2;
const tPlayerId: usize = 2;
const sAnimId: usize = 3;
const sBounceSpeed: usize = 3;
const sYUpSpeed: usize = 4;
const sBounces: usize = 5;
const sXSpeed: usize = 6;
const sYDownSpeed: usize = 7;
// Data tables (translate with cdata.py): sBlenderCenter_Pal sBlenderCenter_Tilemap sBlenderOuter_Pal sUnused_Pal sEmpty_Pal sUnusedText_YesNo sUnusedText_2 sUnusedText_Space sUnusedText_Terminating sUnusedText_LinkPartnerNotFound sText_BerryBlenderStart sText_NewParagraph sText_WasMade sText_Mister sText_Laddie sText_Lassie sText_Master sText_Dude sText_Miss sBlenderOpponentsNames sText_PressAToStart sText_PleaseWaitAWhile sText_CommunicationStandby sText_WouldLikeToBlendAnotherBerry sText_RunOutOfBerriesForBlending sText_YourPokeblockCaseIsFull sText_HasNoBerriesToPut sText_ApostropheSPokeblockCaseIsFull sText_BlendingResults sText_BerryUsed sText_SpaceBerry sText_Time sText_Min sText_Sec sText_MaximumSpeed sText_RPM sText_Dot sText_NewLine sText_Space sText_Ranking sText_TheLevelIs sText_TheFeelIs sText_Dot2 sBgTemplates sWindowTemplates sYesNoWindowTemplate_ContinuePlaying sPlayerArrowQuadrant sPlayerArrowPos sPlayerIdMap sArrowStartPos sArrowStartPosIds sArrowHitRangeStart sLocalOpponentTasks sOam_PlayerArrow sAnim_PlayerArrow_TopLeft sAnim_PlayerArrow_TopRight sAnim_PlayerArrow_BottomLeft sAnim_PlayerArrow_BottomRight sAnim_PlayerArrow_TopLeft_Flash sAnim_PlayerArrow_TopRight_Flash sAnim_PlayerArrow_BottomLeft_Flash sAnim_PlayerArrow_BottomRight_Flash sAnim_PlayerArrow_TopLeft_Off sAnim_PlayerArrow_TopRight_Off sAnim_PlayerArrow_BottomLeft_Off sAnim_PlayerArrow_BottomRight_Off sAnims_PlayerArrow sSpriteSheet_PlayerArrow sSpritePal_BlenderMisc sSpritePal_PlayerArrow sSpriteTemplate_PlayerArrow sOam_ScoreSymbols sAnim_ScoreSymbols_Good sAnim_ScoreSymbols_Miss sAnim_ScoreSymbols_BestFlash sAnim_ScoreSymbols_BestStatic sAnims_ScoreSymbols sSpriteSheet_ScoreSymbols sSpriteTemplate_ScoreSymbols sOam_Particles sAnim_SparkleCrossToX sAnim_SparkleXToCross sAnim_SparkleFull sAnim_GreenArrow sAnim_GreenDot sAnims_Particles sSpriteSheet_Particles sSpriteTemplate_Particles sOam_CountdownNumbers sAnim_CountdownNumbers_3 sAnim_CountdownNumbers_2 sAnim_CountdownNumbers_1 sAnims_CountdownNumbers sSpriteSheet_CountdownNumbers sSpriteTemplate_CountdownNumbers sOam_Start sAnim_Start sAnims_Start sSpriteSheet_Start sSpriteTemplate_Start sBerrySpriteData sOpponentBerrySets sBerryMasterBerries sNumPlayersToSpeedDivisor sBlackPokeblockFlavorFlags sJPText_GoodTvReady sJPText_BadTvReady sJPText_Flavors sUnused sBlenderRecordWindowTemplate

/// `struct BerryBlender`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BerryBlender {
    pub mainState: u8,
    pub loadGfxState: u8,
    pub unused0: CArray<u8, 66>,
    pub unk0: u16,
    pub scoreIconIds: CArray<u8, 3>,
    pub arrowPos: u16,
    pub speed: i16,
    pub maxRPM: u16,
    pub playerArrowSpriteIds: CArray<u8, 4>,
    pub playerArrowSpriteIds2: CArray<u8, 4>,
    pub unused1: CArray<u8, 11>,
    pub gameEndState: u8,
    pub playerContinueResponses: CArray<u16, 4>,
    pub canceledPlayerCmd: u16,
    pub canceledPlayerId: u16,
    pub playAgainState: u16,
    pub slowdownTimer: u8,
    pub chosenItemId: CArray<u16, 4>,
    pub numPlayers: u8,
    pub unused2: CArray<u8, 16>,
    pub arrowIdToPlayerId: CArray<u16, 4>,
    pub playerIdToArrowId: CArray<u16, 4>,
    pub yesNoAnswer: u8,
    pub stringVar: CArray<u8, 100>,
    pub gameFrameTime: u32,
    pub framesToWait: i32,
    pub unk1: u32,
    pub unused3: CArray<u8, 4>,
    pub playerToThrowBerry: u8,
    pub progressBarValue: u16,
    pub maxProgressBarValue: u16,
    pub centerScale: u16,
    pub bg_X: u16,
    pub bg_Y: u16,
    pub opponentTaskIds: CArray<u8, 3>,
    pub perfectOpponents: u8,
    pub scores: CArray<CArray<u16, 3>, 4>,
    pub playerPlaces: CArray<u8, 4>,
    pub bgAffineSrc: BgAffineSrcData,
    pub savedMusic: u16,
    pub blendedBerries: CArray<BlenderBerry, 4>,
    pub smallBlock: TimeAndRPM,
    pub linkPlayAgainState: u32,
    pub ownRanking: u8,
    pub tvBlender: TvBlenderStruct,
    pub tilemapBuffers: CArray<CArray<u8, 2048>, 2>,
    pub textState: i16,
    pub tilesBuffer: crate::global::Link<u8>,
    pub gameBlock: BlenderGameBlock,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryBlender {}

unsafe impl Sync for BerryBlender {}

/// `struct BlenderBerry`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BlenderBerry {
    pub itemId: u16,
    pub name: CArray<u8, 7>,
    pub flavors: CArray<u8, 6>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BlenderBerry {}

unsafe impl Sync for BlenderBerry {}

/// `struct BlenderGameBlock`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlenderGameBlock {
    pub timeRPM: TimeAndRPM,
    pub scores: CArray<CArray<u16, 3>, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BlenderGameBlock {}

unsafe impl Sync for BlenderGameBlock {}

/// `struct TimeAndRPM`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeAndRPM {
    pub time: u32,
    pub maxRPM: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TimeAndRPM {}

unsafe impl Sync for TimeAndRPM {}

/// `struct TvBlenderStruct`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct TvBlenderStruct {
    pub name: CArray<u8, 11>,
    pub pokeblockFlavor: u8,
    pub pokeblockColor: u8,
    pub pokeblockSheen: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TvBlenderStruct {}

unsafe impl Sync for TvBlenderStruct {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<BerryBlender>() == 4576);
    assert!(offset_of!(BerryBlender, mainState) == 0);
    assert!(offset_of!(BerryBlender, loadGfxState) == 1);
    assert!(offset_of!(BerryBlender, unused0) == 2);
    assert!(offset_of!(BerryBlender, unk0) == 68);
    assert!(offset_of!(BerryBlender, scoreIconIds) == 70);
    assert!(offset_of!(BerryBlender, arrowPos) == 74);
    assert!(offset_of!(BerryBlender, speed) == 76);
    assert!(offset_of!(BerryBlender, maxRPM) == 78);
    assert!(offset_of!(BerryBlender, playerArrowSpriteIds) == 80);
    assert!(offset_of!(BerryBlender, playerArrowSpriteIds2) == 84);
    assert!(offset_of!(BerryBlender, unused1) == 88);
    assert!(offset_of!(BerryBlender, gameEndState) == 99);
    assert!(offset_of!(BerryBlender, playerContinueResponses) == 100);
    assert!(offset_of!(BerryBlender, canceledPlayerCmd) == 108);
    assert!(offset_of!(BerryBlender, canceledPlayerId) == 110);
    assert!(offset_of!(BerryBlender, playAgainState) == 112);
    assert!(offset_of!(BerryBlender, slowdownTimer) == 114);
    assert!(offset_of!(BerryBlender, chosenItemId) == 116);
    assert!(offset_of!(BerryBlender, numPlayers) == 124);
    assert!(offset_of!(BerryBlender, unused2) == 125);
    assert!(offset_of!(BerryBlender, arrowIdToPlayerId) == 142);
    assert!(offset_of!(BerryBlender, playerIdToArrowId) == 150);
    assert!(offset_of!(BerryBlender, yesNoAnswer) == 158);
    assert!(offset_of!(BerryBlender, stringVar) == 159);
    assert!(offset_of!(BerryBlender, gameFrameTime) == 260);
    assert!(offset_of!(BerryBlender, framesToWait) == 264);
    assert!(offset_of!(BerryBlender, unk1) == 268);
    assert!(offset_of!(BerryBlender, unused3) == 272);
    assert!(offset_of!(BerryBlender, playerToThrowBerry) == 276);
    assert!(offset_of!(BerryBlender, progressBarValue) == 278);
    assert!(offset_of!(BerryBlender, maxProgressBarValue) == 280);
    assert!(offset_of!(BerryBlender, centerScale) == 282);
    assert!(offset_of!(BerryBlender, bg_X) == 284);
    assert!(offset_of!(BerryBlender, bg_Y) == 286);
    assert!(offset_of!(BerryBlender, opponentTaskIds) == 288);
    assert!(offset_of!(BerryBlender, perfectOpponents) == 291);
    assert!(offset_of!(BerryBlender, scores) == 292);
    assert!(offset_of!(BerryBlender, playerPlaces) == 316);
    assert!(offset_of!(BerryBlender, bgAffineSrc) == 320);
    assert!(offset_of!(BerryBlender, savedMusic) == 340);
    assert!(offset_of!(BerryBlender, blendedBerries) == 344);
    assert!(offset_of!(BerryBlender, smallBlock) == 408);
    assert!(offset_of!(BerryBlender, linkPlayAgainState) == 416);
    assert!(offset_of!(BerryBlender, ownRanking) == 420);
    assert!(offset_of!(BerryBlender, tvBlender) == 424);
    assert!(offset_of!(BerryBlender, tilemapBuffers) == 440);
    assert!(offset_of!(BerryBlender, textState) == 4536);
    assert!(offset_of!(BerryBlender, tilesBuffer) == 4540);
    assert!(offset_of!(BerryBlender, gameBlock) == 4544);
    assert!(size_of::<BlenderBerry>() == 16);
    assert!(offset_of!(BlenderBerry, itemId) == 0);
    assert!(offset_of!(BlenderBerry, name) == 2);
    assert!(offset_of!(BlenderBerry, flavors) == 9);
    assert!(size_of::<BlenderGameBlock>() == 32);
    assert!(offset_of!(BlenderGameBlock, timeRPM) == 0);
    assert!(offset_of!(BlenderGameBlock, scores) == 8);
    assert!(size_of::<TimeAndRPM>() == 8);
    assert!(offset_of!(TimeAndRPM, time) == 0);
    assert!(offset_of!(TimeAndRPM, maxRPM) == 4);
    assert!(size_of::<TvBlenderStruct>() == 16);
    assert!(offset_of!(TvBlenderStruct, name) == 0);
    assert!(offset_of!(TvBlenderStruct, pokeblockFlavor) == 11);
    assert!(offset_of!(TvBlenderStruct, pokeblockColor) == 12);
    assert!(offset_of!(TvBlenderStruct, pokeblockSheen) == 13);
};

const ARROW_FALL_ROTATION: u16 = 22528;
const BLENDER_DUDE: i32 = 4;
const BLENDER_LADDIE: i32 = 1;
const BLENDER_LASSIE: i32 = 2;
const BLENDER_MASTER: i32 = 3;
const BLENDER_MAX_PLAYERS: i32 = 4;
const BLENDER_MISS: i32 = 5;
const BLENDER_MISTER: i32 = 0;
const CANT_PLAY_NO_BERRIES: u16 = 2;
const CANT_PLAY_NO_PKBLCK_SPACE: u16 = 3;
const MAX_ARROW_POS: i32 = 0x10000;
const MAX_PROGRESS_BAR: u16 = 1000;
const MIN_ARROW_SPEED: i16 = 128;
const NO_PLAYER: u16 = 255;
const NUM_SCORE_TYPES: i32 = 3;
const PLAY_AGAIN_NO: u16 = 1;
const PLAY_AGAIN_YES: u16 = 0;
const PROGRESS_BAR_EMPTY_BOTTOM: u16 = 33009;
const PROGRESS_BAR_EMPTY_TOP: u16 = 32993;
const PROGRESS_BAR_FILLED_BOTTOM: u16 = 33017;
const PROGRESS_BAR_FILLED_TOP: u16 = 33001;
const PROXIMITY_BEST: u8 = 2;
const PROXIMITY_GOOD: u8 = 1;
const PROXIMITY_MISS: u8 = 0;
const RPM_DIGIT: u16 = 32882;
const SCOREANIM_BEST_FLASH: u8 = 2;
const SCOREANIM_BEST_STATIC: u8 = 3;
const SCOREANIM_GOOD: u8 = 0;
const SCOREANIM_MISS: u8 = 1;
const SCORE_BEST: i32 = 0;
const SCORE_GOOD: i32 = 1;
const SCORE_MISS: i32 = 2;
const WIN_MSG: u8 = 4;
const WIN_RESULTS: u8 = 5;

static sArrowHitRangeStart: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::berry_blender::sArrowHitRangeStart).cast());
static sArrowStartPos: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::berry_blender::sArrowStartPos).cast());
static sArrowStartPosIds: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::berry_blender::sArrowStartPosIds).cast());
static sBerryMasterBerries: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::berry_blender::sBerryMasterBerries).cast());
static sBerrySpriteData: Table<CArray<CArray<i16, 5>, 4>> =
    Table((&raw const crate::data::berry_blender::sBerrySpriteData).cast());
static sBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::berry_blender::sBgTemplates).cast());
static sBlackPokeblockFlavorFlags: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::berry_blender::sBlackPokeblockFlavorFlags).cast());
static sBlenderCenter_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::berry_blender::sBlenderCenter_Pal).cast());
static sBlenderCenter_Tilemap: Table<CArray<u8, 1024>> =
    Table((&raw const crate::data::berry_blender::sBlenderCenter_Tilemap).cast());
static sBlenderOpponentsNames: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::berry_blender::sBlenderOpponentsNames).cast());
static sBlenderOuter_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::berry_blender::sBlenderOuter_Pal).cast());
static sBlenderRecordWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::berry_blender::sBlenderRecordWindowTemplate).cast());
static sLocalOpponentTasks: Table<CArray<Option<fn(u8)>, 3>> =
    Table((&raw const crate::data::berry_blender::sLocalOpponentTasks).cast());
static sNumPlayersToSpeedDivisor: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::berry_blender::sNumPlayersToSpeedDivisor).cast());
static sOpponentBerrySets: Table<CArray<CArray<u8, 3>, 10>> =
    Table((&raw const crate::data::berry_blender::sOpponentBerrySets).cast());
static sPlayerArrowPos: Table<CArray<CArray<u8, 2>, 4>> =
    Table((&raw const crate::data::berry_blender::sPlayerArrowPos).cast());
static sPlayerArrowQuadrant: Table<CArray<CArray<i8, 2>, 4>> =
    Table((&raw const crate::data::berry_blender::sPlayerArrowQuadrant).cast());
static sPlayerIdMap: Table<CArray<CArray<u8, 4>, 3>> =
    Table((&raw const crate::data::berry_blender::sPlayerIdMap).cast());
static sSpritePal_BlenderMisc: Table<SpritePalette> =
    Table((&raw const crate::data::berry_blender::sSpritePal_BlenderMisc).cast());
static sSpritePal_PlayerArrow: Table<SpritePalette> =
    Table((&raw const crate::data::berry_blender::sSpritePal_PlayerArrow).cast());
static sSpriteSheet_CountdownNumbers: Table<SpriteSheet> =
    Table((&raw const crate::data::berry_blender::sSpriteSheet_CountdownNumbers).cast());
static sSpriteSheet_Particles: Table<SpriteSheet> =
    Table((&raw const crate::data::berry_blender::sSpriteSheet_Particles).cast());
static sSpriteSheet_PlayerArrow: Table<SpriteSheet> =
    Table((&raw const crate::data::berry_blender::sSpriteSheet_PlayerArrow).cast());
static sSpriteSheet_ScoreSymbols: Table<SpriteSheet> =
    Table((&raw const crate::data::berry_blender::sSpriteSheet_ScoreSymbols).cast());
static sSpriteSheet_Start: Table<SpriteSheet> =
    Table((&raw const crate::data::berry_blender::sSpriteSheet_Start).cast());
static sSpriteTemplate_CountdownNumbers: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_blender::sSpriteTemplate_CountdownNumbers).cast());
static sSpriteTemplate_Particles: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_blender::sSpriteTemplate_Particles).cast());
static sSpriteTemplate_PlayerArrow: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_blender::sSpriteTemplate_PlayerArrow).cast());
static sSpriteTemplate_ScoreSymbols: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_blender::sSpriteTemplate_ScoreSymbols).cast());
static sSpriteTemplate_Start: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_blender::sSpriteTemplate_Start).cast());
static sText_ApostropheSPokeblockCaseIsFull: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::berry_blender::sText_ApostropheSPokeblockCaseIsFull).cast());
static sText_BerryBlenderStart: Table<CArray<u8, 97>> =
    Table((&raw const crate::data::berry_blender::sText_BerryBlenderStart).cast());
static sText_BlendingResults: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::berry_blender::sText_BlendingResults).cast());
static sText_CommunicationStandby: Table<CArray<u8, 23>> =
    Table((&raw const crate::data::berry_blender::sText_CommunicationStandby).cast());
static sText_Dot: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::berry_blender::sText_Dot).cast());
static sText_Dot2: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::berry_blender::sText_Dot2).cast());
static sText_HasNoBerriesToPut: Table<CArray<u8, 45>> =
    Table((&raw const crate::data::berry_blender::sText_HasNoBerriesToPut).cast());
static sText_MaximumSpeed: Table<CArray<u8, 14>> =
    Table((&raw const crate::data::berry_blender::sText_MaximumSpeed).cast());
static sText_Min: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::berry_blender::sText_Min).cast());
static sText_NewLine: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::berry_blender::sText_NewLine).cast());
static sText_NewParagraph: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::berry_blender::sText_NewParagraph).cast());
static sText_RPM: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::berry_blender::sText_RPM).cast());
static sText_Ranking: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::berry_blender::sText_Ranking).cast());
static sText_RunOutOfBerriesForBlending: Table<CArray<u8, 62>> =
    Table((&raw const crate::data::berry_blender::sText_RunOutOfBerriesForBlending).cast());
static sText_Sec: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::berry_blender::sText_Sec).cast());
static sText_SpaceBerry: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::berry_blender::sText_SpaceBerry).cast());
static sText_TheFeelIs: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::berry_blender::sText_TheFeelIs).cast());
static sText_TheLevelIs: Table<CArray<u8, 14>> =
    Table((&raw const crate::data::berry_blender::sText_TheLevelIs).cast());
static sText_Time: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::berry_blender::sText_Time).cast());
static sText_WasMade: Table<CArray<u8, 11>> =
    Table((&raw const crate::data::berry_blender::sText_WasMade).cast());
static sText_WouldLikeToBlendAnotherBerry: Table<CArray<u8, 39>> =
    Table((&raw const crate::data::berry_blender::sText_WouldLikeToBlendAnotherBerry).cast());
static sText_YourPokeblockCaseIsFull: Table<CArray<u8, 26>> =
    Table((&raw const crate::data::berry_blender::sText_YourPokeblockCaseIsFull).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 7>> =
    Table((&raw const crate::data::berry_blender::sWindowTemplates).cast());
static sYesNoWindowTemplate_ContinuePlaying: Table<WindowTemplate> =
    Table((&raw const crate::data::berry_blender::sYesNoWindowTemplate_ContinuePlaying).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBerryBlender: crate::global::Slot<BerryBlender> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDebug_PokeblockFactorFlavors: crate::global::Global<CArray<i32, 5>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDebug_PokeblockFactorFlavorsAfterRPM: crate::global::Global<CArray<i32, 5>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDebug_PokeblockFactorRPM: crate::global::Global<u32> =
    crate::global::Global::new(0);
pub(crate) static sPokeblockFlavors: crate::global::Global<Aligned<CArray<i16, 6>>> =
    crate::global::Global::new(Aligned(zeroed()));
pub(crate) static sPokeblockPresentFlavors: crate::global::Global<Aligned<CArray<i16, 6>>> =
    crate::global::Global::new(Aligned(zeroed()));
pub(crate) static sDebug_MaxRPMStage: crate::global::Global<i16> = crate::global::Global::new(0);
pub(crate) static sDebug_GameTimeStage: crate::global::Global<i16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gInGameOpponentsNo: crate::global::Global<u8> = crate::global::Global::new(0);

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

fn UpdateHitPitch() {
    m4aMPlayPitchControl(
        crate::gl!(&gMPlayInfo_SE2),
        TRACKS_ALL,
        2 * (crate::gl!((sBerryBlender.r()).speed) - MIN_ARROW_SPEED),
    );
}
pub(crate) fn VBlankCB_BerryBlender() {
    SetBgPos();
    SetBgAffine(
        2,
        crate::gl!((sBerryBlender.r()).bgAffineSrc.texX),
        crate::gl!((sBerryBlender.r()).bgAffineSrc.texY),
        crate::gl!((sBerryBlender.r()).bgAffineSrc.scrX),
        crate::gl!((sBerryBlender.r()).bgAffineSrc.scrY),
        crate::gl!((sBerryBlender.r()).bgAffineSrc.sx),
        crate::gl!((sBerryBlender.r()).bgAffineSrc.sy),
        crate::gl!((sBerryBlender.r()).bgAffineSrc.alpha),
    );
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn LoadBerryBlenderGfx() -> u8 {
    match crate::gl!((sBerryBlender.r()).loadGfxState) {
        0 => {
            crate::gl!(
                (sBerryBlender.r()).tilesBuffer = AllocZeroed(
                    GetDecompressedDataSize(crate::global::Link::table(
                        &crate::data::graphics::gBerryBlenderCenter_Gfx
                    ),) + 100,
                )
            );
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gBerryBlenderCenter_Gfx),
                crate::gl!((sBerryBlender.r()).tilesBuffer).cast(),
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        1 => {
            CopyToBgTilemapBuffer(
                2,
                crate::global::Rom::of(&*sBlenderCenter_Tilemap)
                    .link()
                    .cast(),
                0x400,
                0,
            );
            CopyBgTilemapBufferToVram(2);
            LoadPalette(
                crate::global::Rom::of(&*sBlenderCenter_Pal).link().cast(),
                0,
                256,
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        2 => {
            LoadBgTiles(
                2,
                crate::gl!((sBerryBlender.r()).tilesBuffer).cast(),
                GetDecompressedDataSize(crate::global::Link::table(
                    &crate::data::graphics::gBerryBlenderCenter_Gfx,
                )) as u16,
                0,
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        3 => {
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gBerryBlenderOuter_Gfx),
                crate::gl!((sBerryBlender.r()).tilesBuffer).cast(),
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        4 => {
            LoadBgTiles(
                1,
                crate::gl!((sBerryBlender.r()).tilesBuffer).cast(),
                GetDecompressedDataSize(crate::global::Link::table(
                    &crate::data::graphics::gBerryBlenderOuter_Gfx,
                )) as u16,
                0,
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        5 => {
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gBerryBlenderOuter_Tilemap),
                crate::gl!((sBerryBlender.r()).tilesBuffer).cast(),
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        6 => {
            CopyToBgTilemapBuffer(
                1,
                crate::gl!((sBerryBlender.r()).tilesBuffer).cast(),
                GetDecompressedDataSize(crate::global::Link::table(
                    &crate::data::graphics::gBerryBlenderOuter_Tilemap,
                )) as u16,
                0,
            );
            CopyBgTilemapBufferToVram(1);
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        7 => {
            LoadPalette(
                crate::global::Rom::of(&*sBlenderOuter_Pal).link().cast(),
                128,
                32,
            );
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        8 => {
            LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_PlayerArrow).link());
            LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Particles).link());
            LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_ScoreSymbols).link());
            crate::gl!((sBerryBlender.r()).loadGfxState += 1);
        }
        9 => {
            LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_CountdownNumbers).link());
            LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Start).link());
            LoadSpritePalette(crate::global::Rom::of(&*sSpritePal_PlayerArrow).link());
            LoadSpritePalette(crate::global::Rom::of(&*sSpritePal_BlenderMisc).link());
            Free(crate::gl!((sBerryBlender.r()).tilesBuffer).cast());
            crate::gl!((sBerryBlender.r()).loadGfxState = 0);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
fn DrawBlenderBg() {
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
    CopyBgTilemapBufferToVram(0);
    ShowBg(0);
    ShowBg(1);
    SetGpuRegBits(REG_OFFSET_DISPCNT, 4160);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
}
fn InitBerryBlenderWindows() {
    if InitWindows(crate::global::Rom::of(&sWindowTemplates[0])) != 0 {
        DeactivateAllTextPrinters();
        for i in 0..(WIN_RESULTS as i32) {
            FillWindowPixelBuffer(i as u8, 0);
        }
        FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
        Menu_LoadStdPalAt(224);
    }
}
#[unsafe(no_mangle)]
pub fn DoBerryBlending() {
    if sBerryBlender.link().is_null() {
        sBerryBlender.alloc_zeroed(4576);
    }
    crate::gl!((sBerryBlender.r()).gameEndState = 0);
    crate::gl!((sBerryBlender.r()).mainState = 0);
    crate::gl!((sBerryBlender.r()).gameEndState = 0);
    InitLocalPlayers(gSpecialVar_0x8004.get() as u8);
    SetMainCallback2(Some(CB2_LoadBerryBlender));
}
pub(crate) fn CB2_LoadBerryBlender() {
    match crate::gl!((sBerryBlender.r()).mainState) {
        0 => {
            SetGpuReg(0x0, 0);
            ResetSpriteData();
            FreeAllSpritePalettes();
            SetVBlankCallback(None);
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(1, crate::global::Link::first(&sBgTemplates), 3);
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).tilemapBuffers[0][0]))
                    .cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).tilemapBuffers[1][0]))
                    .cast(),
            );
            LoadUserWindowBorderGfx(0, 1, 208);
            LoadMessageBoxGfx(0, 0x14, 240);
            InitBerryBlenderWindows();
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).maxProgressBarValue = 0);
            crate::gl!((sBerryBlender.r()).progressBarValue = 0);
            crate::gl!((sBerryBlender.r()).centerScale = 80);
            crate::gl!((sBerryBlender.r()).bg_X = 0);
            crate::gl!((sBerryBlender.r()).bg_Y = 0);
            crate::gl!((sBerryBlender.r()).loadGfxState = 0);
            UpdateBlenderCenter();
        }
        1 => {
            if LoadBerryBlenderGfx() != 0 {
                for i in 0..BLENDER_MAX_PLAYERS {
                    crate::gl!(
                        (sBerryBlender.r()).playerArrowSpriteIds[i] = CreateSprite(
                            crate::global::Rom::of(&*sSpriteTemplate_PlayerArrow),
                            sPlayerArrowPos[i][0] as i16,
                            sPlayerArrowPos[i][1] as i16,
                            1,
                        )
                    );
                    StartSpriteAnim(
                        {
                            let gl_i0 = crate::gl!((sBerryBlender.r()).playerArrowSpriteIds[i]);
                            crate::gl!(&gSprites[gl_i0])
                        },
                        i as u8 + 8,
                    );
                }
                if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() != 0 {
                    LoadWirelessStatusIndicatorSpriteGfx();
                    CreateWirelessStatusIndicatorSprite(0, 0);
                }
                SetVBlankCallback(Some(VBlankCB_BerryBlender));
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        2 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            UpdateBlenderCenter();
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        3 => {
            DrawBlenderBg();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        4 => {
            if PrintMessage(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
                crate::global::Link::first(&sText_BerryBlenderStart),
                GetPlayerTextSpeedDelay() as i32,
            ) != 0
            {
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        5 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        6 if crate::gl!(gPaletteFade.active()) == 0 => {
            FreeAllWindowBuffers();
            UnsetBgTilemapBuffer(2);
            UnsetBgTilemapBuffer(1);
            SetVBlankCallback(None);
            ChooseBerryForMachine(Some(StartBlender));
            crate::gl!((sBerryBlender.r()).mainState = 0);
        }
        _ => {}
    }
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
pub(crate) fn SpriteCB_Berry(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sX] += crate::gl!(sprite.data[sXSpeed]));
    crate::gl!(sprite.data[sY] -= crate::gl!(sprite.data[sYUpSpeed]));
    crate::gl!(sprite.data[sY] += crate::gl!(sprite.data[sYDownSpeed]));
    crate::gl!(sprite.data[sTargetY] += crate::gl!(sprite.data[sYDownSpeed]));
    crate::gl!(sprite.data[sYUpSpeed] -= 1);
    if crate::gl!(sprite.data[sTargetY]) < crate::gl!(sprite.data[sY]) {
        crate::gl!(
            sprite.data[sBounceSpeed] = {
                crate::gl!(sprite.data[sYUpSpeed] = crate::gl!(sprite.data[sBounceSpeed]) - 1);
                crate::gl!(sprite.data[sYUpSpeed])
            }
        );
        if ({
            crate::gl!(sprite.data[sBounces] += 1);
            crate::gl!(sprite.data[sBounces])
        }) > 3
        {
            DestroySprite(sprite);
        } else {
            PlaySE(SE_BALL_TRAY_EXIT);
        }
    }
    crate::gl!(sprite.x = crate::gl!(sprite.data[sX]));
    crate::gl!(sprite.y = crate::gl!(sprite.data[sY]));
}
fn SetBerrySpriteData(
    sprite: &crate::global::Global<Sprite>,
    x: i16,
    y: i16,
    bounceSpeed: i16,
    xSpeed: i16,
    ySpeed: i16,
) {
    crate::gl!(sprite.data[sTargetY] = y);
    crate::gl!(sprite.data[sX] = x);
    crate::gl!(sprite.data[sY] = y);
    crate::gl!(sprite.data[sBounceSpeed] = bounceSpeed);
    crate::gl!(sprite.data[sYUpSpeed] = 10);
    crate::gl!(sprite.data[sBounces] = 0);
    crate::gl!(sprite.data[sXSpeed] = xSpeed);
    crate::gl!(sprite.data[sYDownSpeed] = ySpeed);
    crate::gl!(sprite.callback = Some(SpriteCB_Berry));
}
pub(crate) fn CreateBerrySprite(itemId: u16, playerId: u8) {
    let spriteId: u8 = CreateSpinningBerrySprite(
        itemId as u8 - ITEM_CHERI_BERRY as u8 + 1 - 1,
        0,
        80,
        playerId & 1,
    );
    SetBerrySpriteData(
        crate::gl!(&gSprites[spriteId]),
        sBerrySpriteData[playerId][0],
        sBerrySpriteData[playerId][1],
        sBerrySpriteData[playerId][2],
        sBerrySpriteData[playerId][3],
        sBerrySpriteData[playerId][4],
    );
}
fn ConvertItemToBlenderBerry(berry: &crate::global::Global<BlenderBerry>, itemId: u16) {
    let berryInfo: &crate::global::Global<Berry> =
        (GetBerryInfo(itemId as u8 - ITEM_CHERI_BERRY as u8 + 1)).r();
    crate::gl!(berry.itemId = itemId);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&berry.name[0])),
        crate::global::Loan::to(crate::gl!(&berryInfo.name[0])),
    );
    crate::gl!(berry.flavors[0] = crate::gl!(berryInfo.spicy));
    crate::gl!(berry.flavors[1] = crate::gl!(berryInfo.dry));
    crate::gl!(berry.flavors[2] = crate::gl!(berryInfo.sweet));
    crate::gl!(berry.flavors[3] = crate::gl!(berryInfo.bitter));
    crate::gl!(berry.flavors[4] = crate::gl!(berryInfo.sour));
    crate::gl!(berry.flavors[5] = crate::gl!(berryInfo.smoothness));
}
fn InitLocalPlayers(opponentsNum: u8) {
    match opponentsNum {
        0 => {
            gInGameOpponentsNo.set(0);
        }
        1 => {
            gInGameOpponentsNo.set(1);
            crate::gl!((sBerryBlender.r()).numPlayers = 2);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[0].name[0])),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            );
            if FlagGet(FLAG_HIDE_LILYCOVE_CONTEST_HALL_BLEND_MASTER) == 0 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                    sBlenderOpponentsNames[3],
                );
            } else {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                    sBlenderOpponentsNames[0],
                );
            }
            crate::gl!(gLinkPlayers[0].language = GAME_LANGUAGE as u16);
            crate::gl!(gLinkPlayers[1].language = GAME_LANGUAGE as u16);
        }
        2 => {
            gInGameOpponentsNo.set(2);
            crate::gl!((sBerryBlender.r()).numPlayers = 3);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[0].name[0])),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                sBlenderOpponentsNames[4],
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[2].name[0])),
                sBlenderOpponentsNames[2],
            );
            crate::gl!(gLinkPlayers[0].language = GAME_LANGUAGE as u16);
            crate::gl!(gLinkPlayers[1].language = GAME_LANGUAGE as u16);
            crate::gl!(gLinkPlayers[2].language = 2);
        }
        3 => {
            gInGameOpponentsNo.set(3);
            crate::gl!((sBerryBlender.r()).numPlayers = 4);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[0].name[0])),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                sBlenderOpponentsNames[5],
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[2].name[0])),
                sBlenderOpponentsNames[1],
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[3].name[0])),
                sBlenderOpponentsNames[2],
            );
            crate::gl!(gLinkPlayers[0].language = GAME_LANGUAGE as u16);
            crate::gl!(gLinkPlayers[1].language = GAME_LANGUAGE as u16);
            crate::gl!(gLinkPlayers[2].language = 2);
            crate::gl!(gLinkPlayers[3].language = GAME_LANGUAGE as u16);
        }
        _ => {}
    }
}
pub(crate) fn StartBlender() {
    SetGpuReg(0x0, 0);
    if sBerryBlender.link().is_null() {
        sBerryBlender.alloc_zeroed(4576);
    }
    crate::gl!((sBerryBlender.r()).mainState = 0);
    crate::gl!((sBerryBlender.r()).unk1 = 0);
    for i in 0..BLENDER_MAX_PLAYERS {
        crate::gl!((sBerryBlender.r()).chosenItemId[i] = ITEM_NONE);
    }
    InitLocalPlayers(gSpecialVar_0x8004.get() as u8);
    if gSpecialVar_0x8004.get() == 0 {
        SetMainCallback2(Some(CB2_StartBlenderLink));
    } else {
        SetMainCallback2(Some(CB2_StartBlenderLocal));
    }
}
pub(crate) fn CB2_StartBlenderLink() {
    let mut i: i32 = 0;
    match crate::gl!((sBerryBlender.r()).mainState) {
        0 => {
            InitBlenderBgs();
            gLinkType.set(LINKTYPE_BERRY_BLENDER);
            crate::gl!((sBerryBlender.r()).slowdownTimer = 0);
            for i in 0..BLENDER_MAX_PLAYERS {
                crate::gl!((sBerryBlender.r()).playerContinueResponses[i] = 0);
                for j in 0..NUM_SCORE_TYPES {
                    crate::gl!((sBerryBlender.r()).scores[i][j] = 0);
                }
            }
            crate::gl!((sBerryBlender.r()).playAgainState = 0);
            crate::gl!((sBerryBlender.r()).maxRPM = 0);
            crate::gl!((sBerryBlender.r()).loadGfxState = 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        1 => {
            if LoadBerryBlenderGfx() != 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
                UpdateBlenderCenter();
            }
        }
        2 => {
            for i in 0..BLENDER_MAX_PLAYERS {
                crate::gl!(
                    (sBerryBlender.r()).playerArrowSpriteIds2[i] = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_PlayerArrow),
                        sPlayerArrowPos[i][0] as i16,
                        sPlayerArrowPos[i][1] as i16,
                        1,
                    )
                );
                StartSpriteAnim(
                    {
                        let gl_i1 = crate::gl!((sBerryBlender.r()).playerArrowSpriteIds2[i]);
                        crate::gl!(&gSprites[gl_i1])
                    },
                    i as u8 + 8,
                );
            }
            if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
            }
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        3 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        4 => {
            DrawBlenderBg();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        5 => {
            PrintMessage(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
                crate::global::Link::first(&sText_CommunicationStandby),
                0,
            );
            crate::gl!((sBerryBlender.r()).mainState = 8);
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
        }
        8 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).playerToThrowBerry = 0);
            ConvertItemToBlenderBerry(
                crate::gl!(&(sBerryBlender.r()).blendedBerries[0]),
                gSpecialVar_ItemId.get(),
            );
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).blendedBerries[0]))
                    .cast::<u8>(),
                16,
            );
            SetLinkStandbyCallback();
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
        }
        9 => {
            if IsLinkTaskFinished() != 0 {
                ResetBlockReceivedFlags();
                if GetMultiplayerId() == 0 {
                    SendBlockRequest(BLOCK_REQ_SIZE_40);
                }
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        10 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 20
            {
                ClearDialogWindowAndFrameToTransparent(WIN_MSG, TRUE);
                if GetBlockReceivedStatus() == GetLinkPlayerCountAsBitFlags() {
                    i = 0;
                    while i < GetLinkPlayerCount() as i32 {
                        crate::c::copy(
                            crate::global::Loan::to(crate::gl!(
                                &(sBerryBlender.r()).blendedBerries[i]
                            ))
                            .cast::<u8>(),
                            crate::global::Loan::to(
                                crate::gl!(&@at crate::link::gBlockRecvBuffer;[i][0]),
                            )
                            .cast::<u8>(),
                            16,
                        );
                        crate::gl!(
                            (sBerryBlender.r()).chosenItemId[i] =
                                crate::gl!((sBerryBlender.r()).blendedBerries[i].itemId)
                        );
                        i += 1;
                    }
                    ResetBlockReceivedFlags();
                    crate::gl!((sBerryBlender.r()).mainState += 1);
                }
            }
        }
        11 => {
            crate::gl!((sBerryBlender.r()).numPlayers = GetLinkPlayerCount());
            for i in 0..BLENDER_MAX_PLAYERS {
                if crate::gl!((sBerryBlender.r()).playerToThrowBerry)
                    == sPlayerIdMap[crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2][i]
                {
                    CreateBerrySprite(
                        crate::gl!(
                            (sBerryBlender.r()).chosenItemId
                                [crate::gl!((sBerryBlender.r()).playerToThrowBerry)]
                        ),
                        i as u8,
                    );
                    break;
                }
            }
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).playerToThrowBerry += 1);
        }
        12 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 60
            {
                if crate::gl!((sBerryBlender.r()).playerToThrowBerry)
                    >= crate::gl!((sBerryBlender.r()).numPlayers)
                {
                    crate::gl!((sBerryBlender.r()).mainState += 1);
                    crate::gl!(
                        (sBerryBlender.r()).arrowPos = sArrowStartPos[sArrowStartPosIds
                            [crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2]]
                            - ARROW_FALL_ROTATION
                    );
                } else {
                    crate::gl!((sBerryBlender.r()).mainState -= 1);
                }
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
            }
        }
        13 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
                DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
                PlaySE(SE_FALL);
                ShowBg(2);
            }
        }
        14 => {
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
            crate::gl!((sBerryBlender.r()).arrowPos += 0x200);
            crate::gl!((sBerryBlender.r()).centerScale += 4);
            if crate::gl!((sBerryBlender.r()).centerScale) > 255 {
                SetGpuRegBits(REG_OFFSET_BG2CNT, 2);
                crate::gl!((sBerryBlender.r()).mainState += 1);
                crate::gl!((sBerryBlender.r()).centerScale = 256);
                crate::gl!(
                    (sBerryBlender.r()).arrowPos = sArrowStartPos
                        [sArrowStartPosIds[crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2]]
                );
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                PlaySE(SE_TRUCK_DOOR);
                SetPlayerIdMaps();
                PrintPlayerNames();
            }
            DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
        }
        15 => {
            if UpdateBlenderLandScreenShake() != 0 {
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
            DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
        }
        16 => {
            CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_CountdownNumbers),
                120,
                -16,
                3,
            );
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        17 => {}
        18 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        19 => {
            SetLinkStandbyCallback();
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        20 => {
            if IsLinkTaskFinished() != 0 {
                SetBerryBlenderLinkCallback();
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        21 => {
            crate::gl!((sBerryBlender.r()).speed = MIN_ARROW_SPEED);
            crate::gl!((sBerryBlender.r()).gameFrameTime = 0);
            SetMainCallback2(Some(CB2_PlayBlender));
            if GetCurrentMapMusic() != MUS_CYCLING {
                crate::gl!((sBerryBlender.r()).savedMusic = GetCurrentMapMusic());
            }
            PlayBGM(MUS_CYCLING);
        }
        _ => {}
    }
    Blender_DummiedOutFunc(
        crate::gl!((sBerryBlender.r()).bg_X) as i16,
        crate::gl!((sBerryBlender.r()).bg_Y) as i16,
    );
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
fn InitBlenderBgs() {
    SetGpuReg(0x0, 0);
    ResetSpriteData();
    FreeAllSpritePalettes();
    ResetTasks();
    SetVBlankCallback(Some(VBlankCB_BerryBlender));
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(1, crate::global::Link::first(&sBgTemplates), 3);
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).tilemapBuffers[0][0])).cast(),
    );
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).tilemapBuffers[1][0])).cast(),
    );
    LoadUserWindowBorderGfx(0, 1, 208);
    LoadMessageBoxGfx(0, 0x14, 240);
    InitBerryBlenderWindows();
    crate::gl!((sBerryBlender.r()).unk0 = 0);
    crate::gl!((sBerryBlender.r()).speed = 0);
    crate::gl!((sBerryBlender.r()).arrowPos = 0);
    crate::gl!((sBerryBlender.r()).maxRPM = 0);
    crate::gl!((sBerryBlender.r()).bg_X = 0);
    crate::gl!((sBerryBlender.r()).bg_Y = 0);
}
fn GetArrowProximity(arrowPos: u16, playerId: u8) -> u8 {
    let pos: u32 = (arrowPos as i32 / 256) as u32 + 24;
    let arrowId: u8 = crate::gl!((sBerryBlender.r()).playerIdToArrowId[playerId]) as u8;
    let hitRangeStart: u32 = sArrowHitRangeStart[arrowId] as u32;
    if pos >= hitRangeStart && pos < hitRangeStart + 48 {
        if pos >= hitRangeStart + 20 && pos < hitRangeStart + 28 {
            return PROXIMITY_BEST;
        } else {
            return PROXIMITY_GOOD;
        }
    }
    PROXIMITY_MISS
}
fn SetOpponentsBerryData(
    playerBerryItemId: u16,
    playersNum: u8,
    playerBerry: &crate::global::Global<BlenderBerry>,
) {
    let mut opponentSetId: u16 = 0;
    let mut opponentBerryId: u16 = 0;
    let mut berryMasterDiff: u16 = 0;
    let mut i: u16 = 0;
    if playerBerryItemId == ITEM_ENIGMA_BERRY {
        for i in 0..(FLAVOR_COUNT as u16) {
            if crate::gl!(playerBerry.flavors[opponentSetId]) > crate::gl!(playerBerry.flavors[i]) {
                opponentSetId = i;
            }
        }
        opponentSetId += 5;
    } else {
        opponentSetId = playerBerryItemId - ITEM_CHERI_BERRY + 1 - 1;
        if opponentSetId >= 5 {
            opponentSetId = (opponentSetId as i32 % 5) as u16 + 5;
        }
    }
    i = 0;
    while (i as i32) < playersNum as i32 - 1 {
        opponentBerryId = sOpponentBerrySets[opponentSetId][i] as u16;
        berryMasterDiff = playerBerryItemId - ITEM_CHERI_BERRY + 1 - 31;
        if FlagGet(FLAG_HIDE_LILYCOVE_CONTEST_HALL_BLEND_MASTER) == 0
            && gSpecialVar_0x8004.get() == 1
        {
            opponentSetId %= 5;
            opponentBerryId = sBerryMasterBerries[opponentSetId] as u16;
            if berryMasterDiff < 5 {
                opponentBerryId -= 5;
            }
        }
        SetPlayerBerryData(i as u8 + 1, opponentBerryId + ITEM_CHERI_BERRY);
        i += 1;
    }
}
fn SetPlayerIdMaps() {
    let mut i: i32 = 0;
    while i < BLENDER_MAX_PLAYERS {
        crate::gl!((sBerryBlender.r()).playerIdToArrowId[i] = NO_PLAYER);
        crate::gl!(
            (sBerryBlender.r()).arrowIdToPlayerId[i] =
                sPlayerIdMap[crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2][i] as u16
        );
        i += 1;
    }
    for j in 0..BLENDER_MAX_PLAYERS {
        for i in 0..BLENDER_MAX_PLAYERS {
            if crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i]) as i32 == j {
                crate::gl!((sBerryBlender.r()).playerIdToArrowId[j] = i as u16);
            }
        }
    }
}
fn PrintPlayerNames() {
    let mut xPos: i32 = 0;
    let mut playerId: u32 = 0;
    let mut text: CArray<u8, 20> = zeroed();
    if gReceivedRemoteLinkPlayers.get() != 0 {
        playerId = GetMultiplayerId() as u32;
    }
    for i in 0..BLENDER_MAX_PLAYERS {
        if crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i]) != NO_PLAYER {
            crate::gl!(
                (sBerryBlender.r()).playerArrowSpriteIds
                    [crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i])] =
                    crate::gl!((sBerryBlender.r()).playerArrowSpriteIds2[i])
            );
            StartSpriteAnim(
                {
                    let gl_i2 = crate::gl!(
                        (sBerryBlender.r()).playerArrowSpriteIds
                            [crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i])]
                    );
                    crate::gl!(&gSprites[gl_i2])
                },
                i as u8,
            );
            text[0] = EOS;
            StringCopy(
                unsafe {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    crate::global::Link::new(text.as_mut_ptr())
                },
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i])].name[0]
                )),
            );
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                unsafe {
                    /* SAFETY: a local, which `GetStringCenterAlignXOffset` doesn't keep. */
                    crate::global::Link::new(text.as_mut_ptr())
                },
                0x38,
            );
            if playerId == crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i]) as u32 {
                Blender_AddTextPrinter(
                    i as u8,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(text.as_mut_ptr())
                    },
                    xPos as u8,
                    1,
                    0,
                    2,
                );
            } else {
                Blender_AddTextPrinter(
                    i as u8,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(text.as_mut_ptr())
                    },
                    xPos as u8,
                    1,
                    0,
                    1,
                );
            }
            PutWindowTilemap(i as u8);
            CopyWindowToVram(i as u8, COPYWIN_FULL);
        }
    }
}
pub(crate) fn CB2_StartBlenderLocal() {
    let mut i: i32 = 0;
    match crate::gl!((sBerryBlender.r()).mainState) {
        0 => {
            SetWirelessCommType0();
            InitBlenderBgs();
            SetPlayerBerryData(0, gSpecialVar_ItemId.get());
            ConvertItemToBlenderBerry(
                crate::gl!(&(sBerryBlender.r()).blendedBerries[0]),
                gSpecialVar_ItemId.get(),
            );
            SetOpponentsBerryData(
                gSpecialVar_ItemId.get(),
                crate::gl!((sBerryBlender.r()).numPlayers),
                crate::gl!(&(sBerryBlender.r()).blendedBerries[0]),
            );
            for i in 0..BLENDER_MAX_PLAYERS {
                crate::gl!((sBerryBlender.r()).playerContinueResponses[i] = 0);
                for j in 0..NUM_SCORE_TYPES {
                    crate::gl!((sBerryBlender.r()).scores[i][j] = 0);
                }
            }
            crate::gl!((sBerryBlender.r()).playAgainState = 0);
            crate::gl!((sBerryBlender.r()).loadGfxState = 0);
            gLinkType.set(LINKTYPE_BERRY_BLENDER);
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        1 => {
            if LoadBerryBlenderGfx() != 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
                UpdateBlenderCenter();
            }
        }
        2 => {
            for i in 0..BLENDER_MAX_PLAYERS {
                crate::gl!(
                    (sBerryBlender.r()).playerArrowSpriteIds2[i] = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_PlayerArrow),
                        sPlayerArrowPos[i][0] as i16,
                        sPlayerArrowPos[i][1] as i16,
                        1,
                    )
                );
                StartSpriteAnim(
                    {
                        let gl_i3 = crate::gl!((sBerryBlender.r()).playerArrowSpriteIds2[i]);
                        crate::gl!(&gSprites[gl_i3])
                    },
                    i as u8 + 8,
                );
            }
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        3 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
        }
        4 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) == 2
            {
                DrawBlenderBg();
            }
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sBerryBlender.r()).mainState = 8);
            }
        }
        8 => {
            crate::gl!((sBerryBlender.r()).mainState = 11);
            crate::gl!((sBerryBlender.r()).playerToThrowBerry = 0);
        }
        11 => {
            for i in 0..BLENDER_MAX_PLAYERS {
                let playerId: u32 =
                    sPlayerIdMap[crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2][i] as u32;
                if crate::gl!((sBerryBlender.r()).playerToThrowBerry) as u32 == playerId {
                    CreateBerrySprite(
                        crate::gl!(
                            (sBerryBlender.r()).chosenItemId
                                [crate::gl!((sBerryBlender.r()).playerToThrowBerry)]
                        ),
                        i as u8,
                    );
                    break;
                }
            }
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).playerToThrowBerry += 1);
        }
        12 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 60
            {
                if crate::gl!((sBerryBlender.r()).playerToThrowBerry)
                    >= crate::gl!((sBerryBlender.r()).numPlayers)
                {
                    crate::gl!(
                        (sBerryBlender.r()).arrowPos = sArrowStartPos[sArrowStartPosIds
                            [crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2]]
                            - ARROW_FALL_ROTATION
                    );
                    crate::gl!((sBerryBlender.r()).mainState += 1);
                } else {
                    crate::gl!((sBerryBlender.r()).mainState -= 1);
                }
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
            }
        }
        13 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
            SetPlayerIdMaps();
            PlaySE(SE_FALL);
            DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
            ShowBg(2);
        }
        14 => {
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
            crate::gl!((sBerryBlender.r()).arrowPos += 0x200);
            crate::gl!((sBerryBlender.r()).centerScale += 4);
            if crate::gl!((sBerryBlender.r()).centerScale) > 255 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
                crate::gl!((sBerryBlender.r()).centerScale = 256);
                crate::gl!(
                    (sBerryBlender.r()).arrowPos = sArrowStartPos
                        [sArrowStartPosIds[crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2]]
                );
                SetGpuRegBits(REG_OFFSET_BG2CNT, 2);
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                PlaySE(SE_TRUCK_DOOR);
                PrintPlayerNames();
            }
            DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
        }
        15 => {
            if UpdateBlenderLandScreenShake() != 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
            DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
        }
        16 => {
            CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_CountdownNumbers),
                120,
                -16,
                3,
            );
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        17 => {}
        18 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        19 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        20 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        21 => {
            ResetLinkCmds();
            crate::gl!((sBerryBlender.r()).speed = MIN_ARROW_SPEED);
            crate::gl!((sBerryBlender.r()).gameFrameTime = 0);
            crate::gl!((sBerryBlender.r()).perfectOpponents = FALSE);
            crate::gl!((sBerryBlender.r()).slowdownTimer = 0);
            SetMainCallback2(Some(CB2_PlayBlender));
            if gSpecialVar_0x8004.get() == 1 {
                if FlagGet(FLAG_HIDE_LILYCOVE_CONTEST_HALL_BLEND_MASTER) == 0 {
                    crate::gl!(
                        (sBerryBlender.r()).opponentTaskIds[0] =
                            CreateTask(Some(Task_HandleBerryMaster), 10)
                    );
                } else {
                    crate::gl!(
                        (sBerryBlender.r()).opponentTaskIds[0] =
                            CreateTask(sLocalOpponentTasks[0], 10)
                    );
                }
            }
            if gSpecialVar_0x8004.get() > 1 {
                i = 0;
                while i < gSpecialVar_0x8004.get() as i32 {
                    crate::gl!(
                        (sBerryBlender.r()).opponentTaskIds[i] =
                            CreateTask(sLocalOpponentTasks[i], 10 + i as u8)
                    );
                    i += 1;
                }
            }
            if GetCurrentMapMusic() != MUS_CYCLING {
                crate::gl!((sBerryBlender.r()).savedMusic = GetCurrentMapMusic());
            }
            PlayBGM(MUS_CYCLING);
            PlaySE(SE_BERRY_BLENDER);
            UpdateHitPitch();
        }
        _ => {}
    }
    Blender_DummiedOutFunc(
        crate::gl!((sBerryBlender.r()).bg_X) as i16,
        crate::gl!((sBerryBlender.r()).bg_Y) as i16,
    );
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
fn ResetLinkCmds() {
    for i in 0..BLENDER_MAX_PLAYERS {
        crate::gl!(gSendCmd[0] = 0);
        crate::gl!(gSendCmd[2] = 0);
        crate::gl!(gRecvCmds[i][0] = 0);
        crate::gl!(gRecvCmds[i][2] = 0);
    }
}
pub(crate) fn Task_OpponentMiss(taskId: u8) {
    if ({
        task_set(taskId, tTimer, task_get(taskId, tTimer) + 1);
        task_get(taskId, tTimer)
    }) > task_get(taskId, tDelay)
    {
        {
            let gl_v = LINKCMD_BLENDER_SCORE_MISS;
            let gl_i0 = task_get(taskId, tPlayerId);
            crate::gl!(gRecvCmds[gl_i0][2] = gl_v)
        };
        DestroyTask(taskId);
    }
}
fn CreateOpponentMissTask(playerId: u8, delay: u8) {
    let taskId: u8 = CreateTask(Some(Task_OpponentMiss), 80);
    task_set(taskId, tDelay, delay as i16);
    task_set(taskId, tPlayerId, playerId as i16);
}
pub(crate) fn Task_HandleOpponent1(taskId: u8) {
    if GetArrowProximity(crate::gl!((sBerryBlender.r()).arrowPos), 1) == PROXIMITY_BEST {
        if task_get(taskId, tDidInput) == 0 {
            if crate::gl!((sBerryBlender.r()).perfectOpponents) == 0 {
                let rand: u8 = (Random() as i32 / 655) as u8;
                if crate::gl!((sBerryBlender.r()).speed) < 500 {
                    if rand > 75 {
                        crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_BEST);
                    } else {
                        crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_GOOD);
                    }
                    crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_GOOD);
                } else if crate::gl!((sBerryBlender.r()).speed) < 1500 {
                    if rand > 80 {
                        crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_BEST);
                    } else {
                        let value: u8 = rand - 21;
                        if value < 60 {
                            crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_GOOD);
                        } else if rand < 10 {
                            CreateOpponentMissTask(1, 5);
                        }
                    }
                } else if rand <= 90 {
                    let value: u8 = rand - 71;
                    if value < 20 {
                        crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_GOOD);
                    } else if rand < 30 {
                        CreateOpponentMissTask(1, 5);
                    }
                } else {
                    crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_BEST);
                }
            } else {
                crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_BEST);
            }
            task_set(taskId, tDidInput, TRUE as i16);
        }
    } else {
        task_set(taskId, tDidInput, FALSE as i16);
    }
}
pub(crate) fn Task_HandleOpponent2(taskId: u8) {
    let var1: u32 = (crate::gl!((sBerryBlender.r()).arrowPos) as u32 + 0x1800) & 0xFFFF;
    let arrowId: u8 = crate::gl!((sBerryBlender.r()).playerIdToArrowId[2]) as u8;
    if var1 >> 8 > sArrowHitRangeStart[arrowId] as u32 + 20
        && var1 >> 8 < sArrowHitRangeStart[arrowId] as u32 + 40
    {
        if task_get(taskId, tDidInput) == 0 {
            if crate::gl!((sBerryBlender.r()).perfectOpponents) == 0 {
                let rand: u8 = (Random() as i32 / 655) as u8;
                if crate::gl!((sBerryBlender.r()).speed) < 500 {
                    if rand > 66 {
                        crate::gl!(gRecvCmds[2][2] = LINKCMD_BLENDER_SCORE_BEST);
                    } else {
                        crate::gl!(gRecvCmds[2][2] = LINKCMD_BLENDER_SCORE_GOOD);
                    }
                } else {
                    if rand > 65 {
                        crate::gl!(gRecvCmds[2][2] = LINKCMD_BLENDER_SCORE_BEST);
                    }
                    if rand > 40 && rand <= 65 {
                        crate::gl!(gRecvCmds[2][2] = LINKCMD_BLENDER_SCORE_GOOD);
                    }
                    if rand < 10 {
                        CreateOpponentMissTask(2, 5);
                    }
                }
                task_set(taskId, tDidInput, TRUE as i16);
            } else {
                crate::gl!(gRecvCmds[2][2] = LINKCMD_BLENDER_SCORE_BEST);
                task_set(taskId, tDidInput, TRUE as i16);
            }
        }
    } else {
        task_set(taskId, tDidInput, FALSE as i16);
    }
}
pub(crate) fn Task_HandleOpponent3(taskId: u8) {
    let var1: u32 = (crate::gl!((sBerryBlender.r()).arrowPos) as u32 + 0x1800) & 0xFFFF;
    let arrowId: u8 = crate::gl!((sBerryBlender.r()).playerIdToArrowId[3]) as u8;
    if var1 >> 8 > sArrowHitRangeStart[arrowId] as u32 + 20
        && var1 >> 8 < sArrowHitRangeStart[arrowId] as u32 + 40
    {
        if task_get(taskId, 0) == 0 {
            if crate::gl!((sBerryBlender.r()).perfectOpponents) == 0 {
                let rand: u8 = (Random() as i32 / 655) as u8;
                if crate::gl!((sBerryBlender.r()).speed) < 500 {
                    if rand > 88 {
                        crate::gl!(gRecvCmds[3][2] = LINKCMD_BLENDER_SCORE_BEST);
                    } else {
                        crate::gl!(gRecvCmds[3][2] = LINKCMD_BLENDER_SCORE_GOOD);
                    }
                } else {
                    if rand > 60 {
                        crate::gl!(gRecvCmds[3][2] = LINKCMD_BLENDER_SCORE_BEST);
                    } else if rand > 55 && rand <= 60 {
                        crate::gl!(gRecvCmds[3][2] = LINKCMD_BLENDER_SCORE_GOOD);
                    }
                    if rand < 5 {
                        CreateOpponentMissTask(3, 5);
                    }
                }
                task_set(taskId, 0, TRUE as i16);
            } else {
                crate::gl!(gRecvCmds[3][2] = LINKCMD_BLENDER_SCORE_BEST);
                task_set(taskId, 0, TRUE as i16);
            }
        }
    } else {
        task_set(taskId, 0, FALSE as i16);
    }
}
pub(crate) fn Task_HandleBerryMaster(taskId: u8) {
    if GetArrowProximity(crate::gl!((sBerryBlender.r()).arrowPos), 1) == PROXIMITY_BEST {
        if task_get(taskId, tDidInput) == 0 {
            crate::gl!(gRecvCmds[1][2] = LINKCMD_BLENDER_SCORE_BEST);
            task_set(taskId, tDidInput, TRUE as i16);
        }
    } else {
        task_set(taskId, tDidInput, FALSE as i16);
    }
}
fn CreateScoreSymbolSprite(cmd: u16, arrowId: u8) {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ScoreSymbols),
        sPlayerArrowPos[arrowId][0] as i16 - 10 * sPlayerArrowQuadrant[arrowId][0] as i16,
        sPlayerArrowPos[arrowId][1] as i16 - 10 * sPlayerArrowQuadrant[arrowId][1] as i16,
        1,
    );
    if cmd == LINKCMD_BLENDER_SCORE_BEST {
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), SCOREANIM_BEST_FLASH);
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_ScoreSymbolBest));
        PlaySE(SE_ICE_STAIRS);
    } else if cmd == LINKCMD_BLENDER_SCORE_GOOD {
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), SCOREANIM_GOOD);
        PlaySE(SE_SUCCESS);
    } else if cmd == LINKCMD_BLENDER_SCORE_MISS {
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), SCOREANIM_MISS);
        PlaySE(SE_FAILURE);
    }
    CreateParticleSprites();
}
fn UpdateSpeedFromHit(cmd: u16) {
    UpdateHitPitch();
    match cmd {
        LINKCMD_BLENDER_SCORE_BEST => {
            if crate::gl!((sBerryBlender.r()).speed) < 1500 {
                crate::gl!(
                    (sBerryBlender.r()).speed += div_i32(
                        384,
                        sNumPlayersToSpeedDivisor[crate::gl!((sBerryBlender.r()).numPlayers)]
                            as i32,
                    ) as i16
                );
            } else {
                crate::gl!(
                    (sBerryBlender.r()).speed += div_i32(
                        128,
                        sNumPlayersToSpeedDivisor[crate::gl!((sBerryBlender.r()).numPlayers)]
                            as i32,
                    ) as i16
                );
                ShakeBgCoordForHit(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).bg_X)).cast(),
                    (crate::gl!((sBerryBlender.r()).speed) / 100) as u16 - 10,
                );
                ShakeBgCoordForHit(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).bg_Y)).cast(),
                    (crate::gl!((sBerryBlender.r()).speed) / 100) as u16 - 10,
                );
            }
        }
        LINKCMD_BLENDER_SCORE_GOOD => {
            if crate::gl!((sBerryBlender.r()).speed) < 1500 {
                crate::gl!(
                    (sBerryBlender.r()).speed += div_i32(
                        256,
                        sNumPlayersToSpeedDivisor[crate::gl!((sBerryBlender.r()).numPlayers)]
                            as i32,
                    ) as i16
                );
            }
        }
        LINKCMD_BLENDER_SCORE_MISS => {
            crate::gl!(
                (sBerryBlender.r()).speed -= div_i32(
                    256,
                    sNumPlayersToSpeedDivisor[crate::gl!((sBerryBlender.r()).numPlayers)] as i32,
                ) as i16
            );
            if crate::gl!((sBerryBlender.r()).speed) < MIN_ARROW_SPEED {
                crate::gl!((sBerryBlender.r()).speed = MIN_ARROW_SPEED);
            }
        }
        _ => {}
    }
}
fn CheckRecvCmdMatches(recvCmd: u16, linkCmd: u16, rfuCmd: u16) -> u32 {
    if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() != 0 {
        if recvCmd as i32 & RFUCMD_MASK == rfuCmd as i32 {
            return TRUE as u32;
        }
    } else {
        if recvCmd == linkCmd {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn UpdateOpponentScores() {
    let mut i: i32 = 0;
    if gSpecialVar_0x8004.get() != 0 {
        if crate::gl!(gSendCmd[2]) != 0 {
            crate::gl!(gRecvCmds[0][2] = crate::gl!(gSendCmd[2]));
            crate::gl!(gRecvCmds[0][0] = LINKCMD_BLENDER_SEND_KEYS);
            crate::gl!(gSendCmd[2] = 0);
        }
        for i in 1..BLENDER_MAX_PLAYERS {
            if crate::gl!(gRecvCmds[i][2]) != 0 {
                crate::gl!(gRecvCmds[i][0] = LINKCMD_BLENDER_SEND_KEYS);
            }
        }
    }
    i = 0;
    while i < crate::gl!((sBerryBlender.r()).numPlayers) as i32 {
        if CheckRecvCmdMatches(
            crate::gl!(gRecvCmds[i][0]),
            LINKCMD_BLENDER_SEND_KEYS,
            RFUCMD_BLENDER_SEND_KEYS,
        ) != 0
        {
            let arrowId: u32 = crate::gl!((sBerryBlender.r()).playerIdToArrowId[i]) as u32;
            if crate::gl!(gRecvCmds[i][2]) == LINKCMD_BLENDER_SCORE_BEST {
                UpdateSpeedFromHit(LINKCMD_BLENDER_SCORE_BEST);
                crate::gl!(
                    (sBerryBlender.r()).progressBarValue +=
                        (crate::gl!((sBerryBlender.r()).speed) / 55) as u16
                );
                if crate::gl!((sBerryBlender.r()).progressBarValue) >= MAX_PROGRESS_BAR {
                    crate::gl!((sBerryBlender.r()).progressBarValue = MAX_PROGRESS_BAR);
                }
                CreateScoreSymbolSprite(LINKCMD_BLENDER_SCORE_BEST, arrowId as u8);
                crate::gl!((sBerryBlender.r()).scores[i][0] += 1);
            } else if crate::gl!(gRecvCmds[i][2]) == LINKCMD_BLENDER_SCORE_GOOD {
                UpdateSpeedFromHit(LINKCMD_BLENDER_SCORE_GOOD);
                crate::gl!(
                    (sBerryBlender.r()).progressBarValue +=
                        (crate::gl!((sBerryBlender.r()).speed) / 70) as u16
                );
                CreateScoreSymbolSprite(LINKCMD_BLENDER_SCORE_GOOD, arrowId as u8);
                crate::gl!((sBerryBlender.r()).scores[i][1] += 1);
            } else if crate::gl!(gRecvCmds[i][2]) == LINKCMD_BLENDER_SCORE_MISS {
                CreateScoreSymbolSprite(LINKCMD_BLENDER_SCORE_MISS, arrowId as u8);
                UpdateSpeedFromHit(LINKCMD_BLENDER_SCORE_MISS);
                if crate::gl!((sBerryBlender.r()).scores[i][2]) < 999 {
                    crate::gl!((sBerryBlender.r()).scores[i][2] += 1);
                }
            }
            if crate::gl!(gRecvCmds[i][2]) == LINKCMD_BLENDER_SCORE_MISS
                || crate::gl!(gRecvCmds[2][i]) == LINKCMD_BLENDER_SCORE_BEST
                || crate::gl!(gRecvCmds[2][i]) == LINKCMD_BLENDER_SCORE_GOOD
            {
                if crate::gl!((sBerryBlender.r()).speed) > 1500 {
                    m4aMPlayTempoControl(
                        crate::gl!(&gMPlayInfo_BGM),
                        ((crate::gl!((sBerryBlender.r()).speed) as i32 - 750) / 20) as u16 + 256,
                    );
                } else {
                    m4aMPlayTempoControl(crate::gl!(&gMPlayInfo_BGM), 256);
                }
            }
        }
        i += 1;
    }
    if gSpecialVar_0x8004.get() != 0 {
        for i in 0..(crate::gl!((sBerryBlender.r()).numPlayers) as i32) {
            crate::gl!(gRecvCmds[i][0] = 0);
            crate::gl!(gRecvCmds[i][2] = 0);
        }
    }
}
pub(crate) fn HandlePlayerInput() {
    let mut pressedA: u8 = FALSE;
    let mut playerId: u8 = 0;
    if gReceivedRemoteLinkPlayers.get() != 0 {
        playerId = GetMultiplayerId();
    }
    let arrowId: u8 = crate::gl!((sBerryBlender.r()).playerIdToArrowId[playerId]) as u8;
    if crate::gl!((sBerryBlender.r()).gameEndState) == 0 {
        if crate::gl!((crate::save_blocks::save2()).optionsButtonMode)
            == OPTIONS_BUTTON_MODE_L_EQUALS_A
            && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        {
            if crate::gl!(gMain.heldKeysRaw) as i32 & 513 != 513 {
                pressedA = TRUE;
            }
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            pressedA = TRUE;
        }
        if pressedA != 0 {
            StartSpriteAnim(
                {
                    let gl_i4 = crate::gl!(
                        (sBerryBlender.r()).playerArrowSpriteIds
                            [crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[arrowId])]
                    );
                    crate::gl!(&gSprites[gl_i4])
                },
                arrowId + 4,
            );
            let proximity: u8 =
                GetArrowProximity(crate::gl!((sBerryBlender.r()).arrowPos), playerId);
            if proximity == PROXIMITY_BEST {
                crate::gl!(gSendCmd[2] = LINKCMD_BLENDER_SCORE_BEST);
            } else if proximity == PROXIMITY_GOOD {
                crate::gl!(gSendCmd[2] = LINKCMD_BLENDER_SCORE_GOOD);
            } else {
                crate::gl!(gSendCmd[2] = LINKCMD_BLENDER_SCORE_MISS);
            }
        }
    }
    if ({
        crate::gl!((sBerryBlender.r()).slowdownTimer += 1);
        crate::gl!((sBerryBlender.r()).slowdownTimer)
    }) > 5
    {
        if crate::gl!((sBerryBlender.r()).speed) > MIN_ARROW_SPEED {
            crate::gl!((sBerryBlender.r()).speed -= 1);
        }
        crate::gl!((sBerryBlender.r()).slowdownTimer = 0);
    }
    if gEnableContestDebugging.get() != 0 && crate::gl!(gMain.newKeys) as i32 & L_BUTTON != 0 {
        crate::gl!((sBerryBlender.r()).perfectOpponents ^= 1);
    }
}
pub(crate) fn CB2_PlayBlender() {
    UpdateBlenderCenter();
    if crate::gl!((sBerryBlender.r()).gameFrameTime) < 0x57e04 {
        crate::gl!((sBerryBlender.r()).gameFrameTime += 1);
    }
    HandlePlayerInput();
    SetLinkDebugValues(
        crate::gl!((sBerryBlender.r()).speed) as u16 as u32,
        crate::gl!((sBerryBlender.r()).progressBarValue) as u32,
    );
    UpdateOpponentScores();
    TryUpdateProgressBar(
        crate::gl!((sBerryBlender.r()).progressBarValue),
        MAX_PROGRESS_BAR,
    );
    UpdateRPM(crate::gl!((sBerryBlender.r()).speed) as u16);
    RestoreBgCoords();
    ProcessLinkPlayerCmds();
    if crate::gl!((sBerryBlender.r()).gameEndState) == 0
        && crate::gl!((sBerryBlender.r()).maxProgressBarValue) >= MAX_PROGRESS_BAR
    {
        crate::gl!((sBerryBlender.r()).progressBarValue = MAX_PROGRESS_BAR);
        crate::gl!((sBerryBlender.r()).gameEndState = 1);
        SetMainCallback2(Some(CB2_EndBlenderGame));
    }
    Blender_DummiedOutFunc(
        crate::gl!((sBerryBlender.r()).bg_X) as i16,
        crate::gl!((sBerryBlender.r()).bg_Y) as i16,
    );
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
fn Blender_DummiedOutFunc(bgX: i16, bgY: i16) {}
fn AreBlenderBerriesSame(berries: crate::global::Loan<'_, BlenderBerry>, a: u8, b: u8) -> u8 {
    if (*berries.at(a)).itemId != (*berries.at(b)).itemId
        || StringCompare(
            crate::global::Loan::to(crate::gl!(&(berries.at(a).r()).name[0])),
            crate::global::Loan::to(crate::gl!(&(berries.at(b).r()).name[0])),
        ) == 0
            && ((*berries.at(a)).flavors[0] == (*berries.at(b)).flavors[0]
                && (*berries.at(a)).flavors[1] == (*berries.at(b)).flavors[1]
                && (*berries.at(a)).flavors[2] == (*berries.at(b)).flavors[2]
                && (*berries.at(a)).flavors[3] == (*berries.at(b)).flavors[3]
                && (*berries.at(a)).flavors[4] == (*berries.at(b)).flavors[4]
                && (*berries.at(a)).flavors[5] == (*berries.at(b)).flavors[5])
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CalculatePokeblockColor(
    berries: crate::global::Loan<'_, BlenderBerry>,
    _flavors: crate::global::Loan<'_, i16>,
    numPlayers: u8,
    negativeFlavors: u8,
) -> u32 {
    let mut flavors: CArray<i16, 6> = zeroed();
    for i in 0..6i32 {
        flavors[i] = *_flavors.at(i);
    }
    let mut j: i32 = 0;
    let mut i: i32 = 0;
    while i < FLAVOR_COUNT {
        if flavors[i] == 0 {
            j += 1;
        }
        i += 1;
    }
    if j == FLAVOR_COUNT || negativeFlavors > 3 {
        return PBLOCK_CLR_BLACK;
    }
    for i in 0..(numPlayers as i32) {
        for j in 0..(numPlayers as i32) {
            if (*berries.at(i)).itemId == (*berries.at(j)).itemId
                && i != j
                && ((*berries.at(i)).itemId != ITEM_ENIGMA_BERRY
                    || AreBlenderBerriesSame(berries, i as u8, j as u8) != 0)
            {
                return PBLOCK_CLR_BLACK;
            }
        }
    }
    let mut numFlavors: u8 = 0;
    for i in 0..FLAVOR_COUNT {
        if flavors[i] > 0 {
            numFlavors += 1;
        }
    }
    if numFlavors > 3 {
        return PBLOCK_CLR_WHITE;
    }
    if numFlavors == 3 {
        return PBLOCK_CLR_GRAY;
    }
    i = 0;
    while i < FLAVOR_COUNT {
        if flavors[i] > 50 {
            return PBLOCK_CLR_GOLD;
        }
        i += 1;
    }
    if numFlavors == 1 && flavors[0] > 0 {
        return PBLOCK_CLR_RED;
    }
    if numFlavors == 1 && flavors[1] > 0 {
        return PBLOCK_CLR_BLUE;
    }
    if numFlavors == 1 && flavors[2] > 0 {
        return PBLOCK_CLR_PINK;
    }
    if numFlavors == 1 && flavors[3] > 0 {
        return PBLOCK_CLR_GREEN;
    }
    if numFlavors == 1 && flavors[4] > 0 {
        return PBLOCK_CLR_YELLOW;
    }
    if numFlavors == 2 {
        let mut idx: i32 = 0;
        for i in 0..FLAVOR_COUNT {
            if flavors[i] > 0 {
                {
                    let gl_v = i as i16;
                    let gl_i1 = {
                        let t1 = idx;
                        idx += 1;
                        t1
                    };
                    crate::gl!(sPokeblockPresentFlavors[gl_i1] = gl_v)
                };
            }
        }
        if flavors[crate::gl!(sPokeblockPresentFlavors[0])]
            >= flavors[crate::gl!(sPokeblockPresentFlavors[1])]
        {
            if crate::gl!(sPokeblockPresentFlavors[0]) == 0 {
                return (crate::gl!(sPokeblockPresentFlavors[1]) as u32) << 16 | PBLOCK_CLR_PURPLE;
            }
            if crate::gl!(sPokeblockPresentFlavors[0]) == FLAVOR_DRY as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[1]) as u32) << 16 | PBLOCK_CLR_INDIGO;
            }
            if crate::gl!(sPokeblockPresentFlavors[0]) == FLAVOR_SWEET as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[1]) as u32) << 16 | PBLOCK_CLR_BROWN;
            }
            if crate::gl!(sPokeblockPresentFlavors[0]) == FLAVOR_BITTER as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[1]) as u32) << 16
                    | PBLOCK_CLR_LITE_BLUE;
            }
            if crate::gl!(sPokeblockPresentFlavors[0]) == FLAVOR_SOUR as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[1]) as u32) << 16 | PBLOCK_CLR_OLIVE;
            }
        } else {
            if crate::gl!(sPokeblockPresentFlavors[1]) == FLAVOR_SPICY as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[0]) as u32) << 16 | PBLOCK_CLR_PURPLE;
            }
            if crate::gl!(sPokeblockPresentFlavors[1]) == 1 {
                return (crate::gl!(sPokeblockPresentFlavors[0]) as u32) << 16 | PBLOCK_CLR_INDIGO;
            }
            if crate::gl!(sPokeblockPresentFlavors[1]) == FLAVOR_SWEET as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[0]) as u32) << 16 | PBLOCK_CLR_BROWN;
            }
            if crate::gl!(sPokeblockPresentFlavors[1]) == FLAVOR_BITTER as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[0]) as u32) << 16
                    | PBLOCK_CLR_LITE_BLUE;
            }
            if crate::gl!(sPokeblockPresentFlavors[1]) == FLAVOR_SOUR as i16 {
                return (crate::gl!(sPokeblockPresentFlavors[0]) as u32) << 16 | PBLOCK_CLR_OLIVE;
            }
        }
    }
    PBLOCK_CLR_NONE as u32
}
fn Debug_SetMaxRPMStage(value: i16) {
    sDebug_MaxRPMStage.set(value);
}
fn Debug_GetMaxRPMStage() -> i16 {
    sDebug_MaxRPMStage.get()
}
fn Debug_SetGameTimeStage(value: i16) {
    sDebug_GameTimeStage.set(value);
}
fn Debug_GetGameTimeStage() -> i16 {
    sDebug_GameTimeStage.get()
}
fn CalculatePokeblock(
    berries: crate::global::Loan<'_, BlenderBerry>,
    pokeblock: &crate::global::Global<Pokeblock>,
    numPlayers: u8,
    flavors: crate::global::Loan<'_, u8>,
    maxRPM: u16,
) {
    for i in 0..6i32 {
        crate::gl!(sPokeblockFlavors[i] = 0);
    }
    let mut i: i32 = 0;
    while i < numPlayers as i32 {
        for j in 0..6i32 {
            crate::gl!(sPokeblockFlavors[j] += (*berries.at(i)).flavors[j] as i16);
        }
        i += 1;
    }
    let mut multiuseVar: i32 = crate::gl!(sPokeblockFlavors[0]) as i32;
    crate::gl!(sPokeblockFlavors[0] -= crate::gl!(sPokeblockFlavors[1]));
    crate::gl!(sPokeblockFlavors[1] -= crate::gl!(sPokeblockFlavors[2]));
    crate::gl!(sPokeblockFlavors[2] -= crate::gl!(sPokeblockFlavors[3]));
    crate::gl!(sPokeblockFlavors[3] -= crate::gl!(sPokeblockFlavors[4]));
    crate::gl!(sPokeblockFlavors[4] -= multiuseVar as i16);
    multiuseVar = 0;
    for i in 0..FLAVOR_COUNT {
        if crate::gl!(sPokeblockFlavors[i]) < 0 {
            crate::gl!(sPokeblockFlavors[i] = 0);
            multiuseVar += 1;
        }
    }
    let numNegatives: u8 = multiuseVar as u8;
    for i in 0..FLAVOR_COUNT {
        if crate::gl!(sPokeblockFlavors[i]) > 0 {
            if (crate::gl!(sPokeblockFlavors[i]) as i32) < multiuseVar {
                crate::gl!(sPokeblockFlavors[i] = 0);
            } else {
                crate::gl!(sPokeblockFlavors[i] -= multiuseVar as i16);
            }
        }
    }
    for i in 0..FLAVOR_COUNT {
        crate::gl!(sDebug_PokeblockFactorFlavors[i] = crate::gl!(sPokeblockFlavors[i]) as i32);
    }
    sDebug_PokeblockFactorRPM.set(
        ({
            multiuseVar = maxRPM as i32 / 333 + 100;
            multiuseVar
        }) as u32,
    );
    for i in 0..FLAVOR_COUNT {
        let mut flavor: i32 = crate::gl!(sPokeblockFlavors[i]) as i32;
        flavor = flavor * multiuseVar / 10;
        let remainder: i32 = flavor % 10;
        flavor /= 10;
        if remainder > 4 {
            flavor += 1;
        }
        crate::gl!(sPokeblockFlavors[i] = flavor as i16);
    }
    i = 0;
    while i < FLAVOR_COUNT {
        crate::gl!(
            sDebug_PokeblockFactorFlavorsAfterRPM[i] = crate::gl!(sPokeblockFlavors[i]) as i32
        );
        i += 1;
    }
    crate::gl!(
        pokeblock.color = CalculatePokeblockColor(
            berries,
            crate::global::Loan::to(crate::gl!(&sPokeblockFlavors[0])),
            numPlayers,
            numNegatives,
        ) as u8
    );
    crate::gl!(
        sPokeblockFlavors[5] = div_i32(crate::gl!(sPokeblockFlavors[5]) as i32, numPlayers as i32)
            as i16
            - numPlayers as i16
    );
    if crate::gl!(sPokeblockFlavors[5]) < 0 {
        crate::gl!(sPokeblockFlavors[5] = 0);
    }
    if crate::gl!(pokeblock.color) == PBLOCK_CLR_BLACK as u8 {
        multiuseVar = (Random() % 10) as i32;
        for i in 0..FLAVOR_COUNT {
            if shr_i32(sBlackPokeblockFlavorFlags[multiuseVar] as i32, i as u32) & 1 != 0 {
                crate::gl!(sPokeblockFlavors[i] = 2);
            } else {
                crate::gl!(sPokeblockFlavors[i] = 0);
            }
        }
    }
    for i in 0..6i32 {
        if crate::gl!(sPokeblockFlavors[i]) > 255 {
            crate::gl!(sPokeblockFlavors[i] = 255);
        }
    }
    crate::gl!(pokeblock.spicy = crate::gl!(sPokeblockFlavors[0]) as u8);
    crate::gl!(pokeblock.dry = crate::gl!(sPokeblockFlavors[1]) as u8);
    crate::gl!(pokeblock.sweet = crate::gl!(sPokeblockFlavors[2]) as u8);
    crate::gl!(pokeblock.bitter = crate::gl!(sPokeblockFlavors[3]) as u8);
    crate::gl!(pokeblock.sour = crate::gl!(sPokeblockFlavors[4]) as u8);
    crate::gl!(pokeblock.feel = crate::gl!(sPokeblockFlavors[5]) as u8);
    for i in 0..6i32 {
        *flavors.at(i) = crate::gl!(sPokeblockFlavors[i]) as u8;
    }
}
fn Debug_CalculatePokeblock(
    berries: &crate::global::Global<BlenderBerry>,
    pokeblock: &crate::global::Global<Pokeblock>,
    numPlayers: u8,
    flavors: crate::global::Loan<'_, u8>,
    maxRPM: u16,
) {
    CalculatePokeblock(
        crate::global::Loan::to(berries),
        pokeblock,
        numPlayers,
        flavors,
        maxRPM,
    );
}
fn Debug_SetStageVars() {
    let frames: u32 = crate::gl!((sBerryBlender.r()).gameFrameTime) as u16 as u32;
    let maxRPM: u16 = crate::gl!((sBerryBlender.r()).maxRPM);
    let mut stage: i16 = 0;
    if frames < 900 {
        stage = 5;
    } else if frames as u16 as i32 - 900 < 600 {
        stage = 4;
    } else if frames as u16 as i32 - 1500 < 600 {
        stage = 3;
    } else if frames as u16 as i32 - 2100 < 900 {
        stage = 2;
    } else if frames as u16 as i32 - 3300 < 300 {
        stage = 1;
    }
    Debug_SetGameTimeStage(stage);
    stage = 0;
    if maxRPM <= 64 {
        if (50..100).contains(&maxRPM) {
            stage = -1;
        } else if (100..150).contains(&maxRPM) {
            stage = -2;
        } else if (150..200).contains(&maxRPM) {
            stage = -3;
        } else if (200..250).contains(&maxRPM) {
            stage = -4;
        } else if (250..300).contains(&maxRPM) {
            stage = -5;
        } else if (350..400).contains(&maxRPM) {
            stage = -6;
        } else if (400..450).contains(&maxRPM) {
            stage = -7;
        } else if (500..550).contains(&maxRPM) {
            stage = -8;
        } else if (550..600).contains(&maxRPM) {
            stage = -9;
        } else if maxRPM >= 600 {
            stage = -10;
        }
    }
    Debug_SetMaxRPMStage(stage);
}
fn SendContinuePromptResponse(mut cmd: crate::global::Loan<'_, u16>) {
    if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() != 0 {
        *cmd = RFUCMD_SEND_PACKET as u16;
    } else {
        *cmd = LINKCMD_SEND_PACKET;
    }
}
pub(crate) fn CB2_EndBlenderGame() {
    let mut i: u8 = 0;
    if crate::gl!((sBerryBlender.r()).gameEndState) < 3 {
        UpdateBlenderCenter();
    }
    GetMultiplayerId();
    match crate::gl!((sBerryBlender.r()).gameEndState) {
        1 => {
            m4aMPlayTempoControl(crate::gl!(&gMPlayInfo_BGM), 256);
            i = 0;
            while (i as u16) < gSpecialVar_0x8004.get() {
                DestroyTask(crate::gl!((sBerryBlender.r()).opponentTaskIds[i]));
                i += 1;
            }
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
        }
        2 => {
            crate::gl!((sBerryBlender.r()).speed -= 32);
            if crate::gl!((sBerryBlender.r()).speed) <= 0 {
                ClearLinkCallback();
                crate::gl!((sBerryBlender.r()).speed = 0);
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    crate::gl!((sBerryBlender.r()).gameEndState += 1);
                } else {
                    crate::gl!((sBerryBlender.r()).gameEndState = 5);
                }
                crate::gl!((sBerryBlender.r()).mainState = 0);
                m4aMPlayStop(crate::gl!(&gMPlayInfo_SE2));
            }
            UpdateHitPitch();
        }
        3 => {
            if GetMultiplayerId() != 0 {
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            } else if IsLinkTaskFinished() != 0 {
                if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() != 0 {
                    crate::gl!(
                        (sBerryBlender.r()).gameBlock.timeRPM.time =
                            crate::gl!((sBerryBlender.r()).gameFrameTime)
                    );
                    crate::gl!(
                        (sBerryBlender.r()).gameBlock.timeRPM.maxRPM =
                            crate::gl!((sBerryBlender.r()).maxRPM)
                    );
                    for i in 0..(BLENDER_MAX_PLAYERS as u8) {
                        for j in 0..(NUM_SCORE_TYPES as u8) {
                            crate::gl!(
                                (sBerryBlender.r()).gameBlock.scores[i][j] =
                                    crate::gl!((sBerryBlender.r()).scores[i][j])
                            );
                        }
                    }
                    if SendBlock(
                        0,
                        crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).gameBlock)).cast(),
                        32,
                    ) != 0
                    {
                        crate::gl!((sBerryBlender.r()).gameEndState += 1);
                    }
                } else {
                    crate::gl!(
                        (sBerryBlender.r()).smallBlock.time =
                            crate::gl!((sBerryBlender.r()).gameFrameTime)
                    );
                    crate::gl!(
                        (sBerryBlender.r()).smallBlock.maxRPM =
                            crate::gl!((sBerryBlender.r()).maxRPM)
                    );
                    if SendBlock(
                        0,
                        crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).smallBlock)).cast(),
                        40,
                    ) != 0
                    {
                        crate::gl!((sBerryBlender.r()).gameEndState += 1);
                    }
                }
            }
        }
        4 => {
            if GetBlockReceivedStatus() != 0 {
                ResetBlockReceivedFlags();
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
                if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() != 0 {
                    let receivedBlock: &crate::global::Global<BlenderGameBlock> =
                        crate::global::Loan::to(crate::gl!(&@at crate::link::gBlockRecvBuffer;))
                            .seen();
                    crate::gl!(
                        (sBerryBlender.r()).maxRPM = crate::gl!(receivedBlock.timeRPM.maxRPM)
                    );
                    crate::gl!(
                        (sBerryBlender.r()).gameFrameTime = crate::gl!(receivedBlock.timeRPM.time)
                    );
                    for i in 0..(BLENDER_MAX_PLAYERS as u8) {
                        for j in 0..(NUM_SCORE_TYPES as u8) {
                            crate::gl!(
                                (sBerryBlender.r()).scores[i][j] =
                                    crate::gl!(receivedBlock.scores[i][j])
                            );
                        }
                    }
                } else {
                    let receivedBlock: &crate::global::Global<TimeAndRPM> =
                        crate::global::Loan::to(crate::gl!(&@at crate::link::gBlockRecvBuffer;))
                            .seen();
                    crate::gl!((sBerryBlender.r()).maxRPM = crate::gl!(receivedBlock.maxRPM));
                    crate::gl!((sBerryBlender.r()).gameFrameTime = crate::gl!(receivedBlock.time));
                }
            }
        }
        5 => {
            if PrintBlendingRanking() != 0 {
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        6 => {
            if PrintBlendingResults() != 0 {
                if gInGameOpponentsNo.get() == 0 {
                    IncrementGameStat(GAME_STAT_POKEBLOCKS_WITH_FRIENDS);
                } else {
                    IncrementGameStat(GAME_STAT_POKEBLOCKS);
                }
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        7 => {
            if PrintMessage(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
                crate::global::Link::first(&sText_WouldLikeToBlendAnotherBerry),
                GetPlayerTextSpeedDelay() as i32,
            ) != 0
            {
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        9 => {
            crate::gl!((sBerryBlender.r()).yesNoAnswer = 0);
            CreateYesNoMenu(
                crate::global::Rom::of(&*sYesNoWindowTemplate_ContinuePlaying)
                    .link()
                    .r(),
                1,
                0xD,
                0,
            );
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
        }
        10 => match Menu_ProcessInputNoWrapClearOnChoose() {
            1 | MENU_B_PRESSED => {
                crate::gl!((sBerryBlender.r()).yesNoAnswer = 1);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
                for i in 0..(BLENDER_MAX_PLAYERS as u8) {
                    if crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i]) != NO_PLAYER {
                        PutWindowTilemap(i);
                        CopyWindowToVram(i, COPYWIN_FULL);
                    }
                }
            }
            0 => {
                crate::gl!((sBerryBlender.r()).yesNoAnswer = 0);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
                for i in 0..(BLENDER_MAX_PLAYERS as u8) {
                    if crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i]) != NO_PLAYER {
                        PutWindowTilemap(i);
                        CopyWindowToVram(i, COPYWIN_FULL);
                    }
                }
            }
            _ => {}
        },
        11 => {
            SendContinuePromptResponse(crate::global::Loan::to(
                crate::gl!(&@at crate::link::gSendCmd;[0]),
            ));
            if crate::gl!((sBerryBlender.r()).yesNoAnswer) == 0 {
                if IsBagPocketNonEmpty(POCKET_BERRIES) == FALSE {
                    crate::gl!((sBerryBlender.r()).playAgainState = CANT_PLAY_NO_BERRIES);
                    crate::gl!(gSendCmd[1] = LINKCMD_BLENDER_NO_BERRIES);
                } else if GetFirstFreePokeblockSlot() == -1 {
                    crate::gl!((sBerryBlender.r()).playAgainState = CANT_PLAY_NO_PKBLCK_SPACE);
                    crate::gl!(gSendCmd[1] = LINKCMD_BLENDER_NO_PBLOCK_SPACE);
                } else {
                    crate::gl!((sBerryBlender.r()).playAgainState = PLAY_AGAIN_YES);
                    crate::gl!(gSendCmd[1] = LINKCMD_BLENDER_PLAY_AGAIN);
                }
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            } else {
                crate::gl!((sBerryBlender.r()).playAgainState = PLAY_AGAIN_NO);
                crate::gl!(gSendCmd[1] = LINKCMD_CONT_BLOCK);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        12 => {
            if gInGameOpponentsNo.get() != 0 {
                SetMainCallback2(Some(CB2_CheckPlayAgainLocal));
                crate::gl!((sBerryBlender.r()).gameEndState = 0);
                crate::gl!((sBerryBlender.r()).mainState = 0);
            } else {
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        8 => {
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
        }
        13 if PrintMessage(
            crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
            crate::global::Link::first(&sText_CommunicationStandby),
            GetPlayerTextSpeedDelay() as i32,
        ) != 0 =>
        {
            SetMainCallback2(Some(CB2_CheckPlayAgainLink));
            crate::gl!((sBerryBlender.r()).gameEndState = 0);
            crate::gl!((sBerryBlender.r()).mainState = 0);
        }
        _ => {}
    }
    RestoreBgCoords();
    UpdateRPM(crate::gl!((sBerryBlender.r()).speed) as u16);
    ProcessLinkPlayerCmds();
    Blender_DummiedOutFunc(
        crate::gl!((sBerryBlender.r()).bg_X) as i16,
        crate::gl!((sBerryBlender.r()).bg_Y) as i16,
    );
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
fn LinkPlayAgainHandleSaving() -> u8 {
    match crate::gl!((sBerryBlender.r()).linkPlayAgainState) {
        0 => {
            SetLinkStandbyCallback();
            crate::gl!((sBerryBlender.r()).linkPlayAgainState = 1);
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
        }
        1 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sBerryBlender.r()).linkPlayAgainState += 1);
                gSoftResetDisabled.set(TRUE);
            }
        }
        2 => {
            WriteSaveBlock2();
            crate::gl!((sBerryBlender.r()).linkPlayAgainState += 1);
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
        }
        3 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) == 10
            {
                SetLinkStandbyCallback();
                crate::gl!((sBerryBlender.r()).linkPlayAgainState += 1);
            }
        }
        4 => {
            if IsLinkTaskFinished() != 0 {
                if WriteSaveBlock1Sector() != 0 {
                    crate::gl!((sBerryBlender.r()).linkPlayAgainState = 5);
                } else {
                    crate::gl!((sBerryBlender.r()).framesToWait = 0);
                    crate::gl!((sBerryBlender.r()).linkPlayAgainState = 3);
                }
            }
        }
        5 => {
            crate::gl!((sBerryBlender.r()).linkPlayAgainState += 1);
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
        }
        6 if ({
            crate::gl!((sBerryBlender.r()).framesToWait += 1);
            crate::gl!((sBerryBlender.r()).framesToWait)
        }) > 5 =>
        {
            gSoftResetDisabled.set(FALSE);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn CB2_CheckPlayAgainLink() {
    match crate::gl!((sBerryBlender.r()).gameEndState) {
        0 => {
            if crate::gl!((sBerryBlender.r()).playerContinueResponses[0]) == LINKCMD_SEND_LINK_TYPE
            {
                crate::gl!((sBerryBlender.r()).gameEndState = 5);
            } else if crate::gl!((sBerryBlender.r()).playerContinueResponses[0])
                == LINKCMD_BLENDER_STOP
            {
                if crate::gl!((sBerryBlender.r()).canceledPlayerCmd) == LINKCMD_BLENDER_NO_BERRIES {
                    crate::gl!((sBerryBlender.r()).gameEndState = 2);
                } else if crate::gl!((sBerryBlender.r()).canceledPlayerCmd)
                    == LINKCMD_BLENDER_NO_PBLOCK_SPACE
                {
                    crate::gl!((sBerryBlender.r()).gameEndState = 1);
                } else {
                    crate::gl!((sBerryBlender.r()).gameEndState = 5);
                }
            }
        }
        1 => {
            crate::gl!((sBerryBlender.r()).gameEndState = 3);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[crate::gl!((sBerryBlender.r()).canceledPlayerId)].name[0]
                )),
            );
            StringAppend(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::first(&sText_ApostropheSPokeblockCaseIsFull),
            );
        }
        2 => {
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[crate::gl!((sBerryBlender.r()).canceledPlayerId)].name[0]
                )),
            );
            StringAppend(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::first(&sText_HasNoBerriesToPut),
            );
        }
        3 => {
            if PrintMessage(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                GetPlayerTextSpeedDelay() as i32,
            ) != 0
            {
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        4 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 60
            {
                crate::gl!((sBerryBlender.r()).gameEndState = 5);
            }
        }
        5 => {
            PrintMessage(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
                crate::global::Link::table(&crate::data::strings::gText_SavingDontTurnOff2),
                0,
            );
            SetLinkStandbyCallback();
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
        }
        6 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
                crate::gl!((sBerryBlender.r()).linkPlayAgainState = 0);
            }
        }
        7 => {
            if LinkPlayAgainHandleSaving() != 0 {
                PlaySE(SE_SAVE);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        8 => {
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
            SetLinkStandbyCallback();
        }
        9 => {
            if IsLinkTaskFinished() != 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        10 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                if crate::gl!((sBerryBlender.r()).playerContinueResponses[0])
                    == LINKCMD_SEND_LINK_TYPE
                {
                    FreeAllWindowBuffers();
                    UnsetBgTilemapBuffer(2);
                    UnsetBgTilemapBuffer(1);
                    Free(sBerryBlender.link().cast());
                    sBerryBlender.clear();
                    SetMainCallback2(Some(DoBerryBlending));
                } else {
                    crate::gl!((sBerryBlender.r()).framesToWait = 0);
                    crate::gl!((sBerryBlender.r()).gameEndState += 1);
                }
            }
        }
        11 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 30
            {
                SetCloseLinkCallback();
                crate::gl!((sBerryBlender.r()).gameEndState += 1);
            }
        }
        12 if gReceivedRemoteLinkPlayers.get() == 0 => {
            Free(sBerryBlender.link().cast());
            sBerryBlender.clear();
            SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
        }
        _ => {}
    }
    ProcessLinkPlayerCmds();
    Blender_DummiedOutFunc(
        crate::gl!((sBerryBlender.r()).bg_X) as i16,
        crate::gl!((sBerryBlender.r()).bg_Y) as i16,
    );
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
pub(crate) fn CB2_CheckPlayAgainLocal() {
    match crate::gl!((sBerryBlender.r()).gameEndState) {
        0 => {
            if crate::gl!((sBerryBlender.r()).playAgainState) == PLAY_AGAIN_YES
                || crate::gl!((sBerryBlender.r()).playAgainState) == PLAY_AGAIN_NO
            {
                crate::gl!((sBerryBlender.r()).gameEndState = 9);
            }
            if crate::gl!((sBerryBlender.r()).playAgainState) == CANT_PLAY_NO_BERRIES {
                crate::gl!((sBerryBlender.r()).gameEndState = 2);
            }
            if crate::gl!((sBerryBlender.r()).playAgainState) == CANT_PLAY_NO_PKBLCK_SPACE {
                crate::gl!((sBerryBlender.r()).gameEndState = 1);
            }
        }
        1 => {
            crate::gl!((sBerryBlender.r()).gameEndState = 3);
            crate::gl!((sBerryBlender.r()).textState = 0);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::first(&sText_YourPokeblockCaseIsFull),
            );
        }
        2 => {
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
            crate::gl!((sBerryBlender.r()).textState = 0);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::first(&sText_RunOutOfBerriesForBlending),
            );
        }
        3 => {
            if PrintMessage(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                GetPlayerTextSpeedDelay() as i32,
            ) != 0
            {
                crate::gl!((sBerryBlender.r()).gameEndState = 9);
            }
        }
        9 => {
            BeginFastPaletteFade(3);
            crate::gl!((sBerryBlender.r()).gameEndState += 1);
        }
        10 if crate::gl!(gPaletteFade.active()) == 0 => {
            if crate::gl!((sBerryBlender.r()).playAgainState) == PLAY_AGAIN_YES {
                SetMainCallback2(Some(DoBerryBlending));
            } else {
                SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
            }
            FreeAllWindowBuffers();
            UnsetBgTilemapBuffer(2);
            UnsetBgTilemapBuffer(1);
            Free(sBerryBlender.link().cast());
            sBerryBlender.clear();
        }
        _ => {}
    }
    ProcessLinkPlayerCmds();
    Blender_DummiedOutFunc(
        crate::gl!((sBerryBlender.r()).bg_X) as i16,
        crate::gl!((sBerryBlender.r()).bg_Y) as i16,
    );
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
fn ProcessLinkPlayerCmds() {
    if gReceivedRemoteLinkPlayers.get() != 0 {
        if CheckRecvCmdMatches(
            crate::gl!(gRecvCmds[0][0]),
            LINKCMD_SEND_PACKET,
            RFUCMD_SEND_PACKET as u16,
        ) != 0
        {
            if crate::gl!(gRecvCmds[0][1]) == LINKCMD_BLENDER_STOP {
                match crate::gl!(gRecvCmds[0][2]) {
                    LINKCMD_CONT_BLOCK => {
                        crate::gl!((sBerryBlender.r()).canceledPlayerCmd = LINKCMD_CONT_BLOCK);
                        crate::gl!(
                            (sBerryBlender.r()).canceledPlayerId = crate::gl!(gRecvCmds[0][3])
                        );
                    }
                    LINKCMD_BLENDER_NO_BERRIES => {
                        crate::gl!(
                            (sBerryBlender.r()).canceledPlayerCmd = LINKCMD_BLENDER_NO_BERRIES
                        );
                        crate::gl!(
                            (sBerryBlender.r()).canceledPlayerId = crate::gl!(gRecvCmds[0][3])
                        );
                    }
                    LINKCMD_BLENDER_NO_PBLOCK_SPACE => {
                        crate::gl!(
                            (sBerryBlender.r()).canceledPlayerCmd = LINKCMD_BLENDER_NO_PBLOCK_SPACE
                        );
                        crate::gl!(
                            (sBerryBlender.r()).canceledPlayerId = crate::gl!(gRecvCmds[0][3])
                        );
                    }
                    _ => {}
                }
                crate::gl!((sBerryBlender.r()).playerContinueResponses[0] = LINKCMD_BLENDER_STOP);
            } else if crate::gl!(gRecvCmds[0][1]) == LINKCMD_SEND_LINK_TYPE {
                crate::gl!((sBerryBlender.r()).playerContinueResponses[0] = LINKCMD_SEND_LINK_TYPE);
            }
        }
        if GetMultiplayerId() == 0
            && crate::gl!((sBerryBlender.r()).playerContinueResponses[0]) != LINKCMD_BLENDER_STOP
            && crate::gl!((sBerryBlender.r()).playerContinueResponses[0]) != LINKCMD_SEND_LINK_TYPE
        {
            let mut i: u8 = 0;
            while i < GetLinkPlayerCount() {
                if CheckRecvCmdMatches(
                    crate::gl!(gRecvCmds[i][0]),
                    LINKCMD_SEND_PACKET,
                    RFUCMD_SEND_PACKET as u16,
                ) != 0
                {
                    match crate::gl!(gRecvCmds[i][1]) {
                        LINKCMD_CONT_BLOCK => {
                            crate::gl!(
                                (sBerryBlender.r()).playerContinueResponses[i] = LINKCMD_CONT_BLOCK
                            );
                        }
                        LINKCMD_BLENDER_PLAY_AGAIN => {
                            crate::gl!(
                                (sBerryBlender.r()).playerContinueResponses[i] =
                                    LINKCMD_BLENDER_PLAY_AGAIN
                            );
                        }
                        LINKCMD_BLENDER_NO_BERRIES => {
                            crate::gl!(
                                (sBerryBlender.r()).playerContinueResponses[i] =
                                    LINKCMD_BLENDER_NO_BERRIES
                            );
                        }
                        LINKCMD_BLENDER_NO_PBLOCK_SPACE => {
                            crate::gl!(
                                (sBerryBlender.r()).playerContinueResponses[i] =
                                    LINKCMD_BLENDER_NO_PBLOCK_SPACE
                            );
                        }
                        _ => {}
                    }
                }
                i += 1;
            }
            i = 0;
            while i < GetLinkPlayerCount() {
                if crate::gl!((sBerryBlender.r()).playerContinueResponses[i]) == 0 {
                    break;
                }
                i += 1;
            }
            if i == GetLinkPlayerCount() {
                i = 0;
                while i < GetLinkPlayerCount() {
                    if crate::gl!((sBerryBlender.r()).playerContinueResponses[i])
                        != LINKCMD_BLENDER_PLAY_AGAIN
                    {
                        break;
                    }
                    i += 1;
                }
                SendContinuePromptResponse(crate::global::Loan::to(
                    crate::gl!(&@at crate::link::gSendCmd;[0]),
                ));
                if i == GetLinkPlayerCount() {
                    crate::gl!(gSendCmd[1] = LINKCMD_SEND_LINK_TYPE);
                } else {
                    crate::gl!(gSendCmd[1] = LINKCMD_BLENDER_STOP);
                    crate::gl!(
                        gSendCmd[2] = crate::gl!((sBerryBlender.r()).playerContinueResponses[i])
                    );
                    crate::gl!(gSendCmd[3] = i as u16);
                }
            }
        }
    }
}
fn DrawBlenderCenter(dest: &crate::global::Global<BgAffineSrcData>) {
    let mut affineSrc: BgAffineSrcData = zeroed();
    affineSrc.texX = 30720;
    affineSrc.texY = 20480;
    affineSrc.scrX = 120 - crate::gl!((sBerryBlender.r()).bg_X) as i16;
    affineSrc.scrY = 80 - crate::gl!((sBerryBlender.r()).bg_Y) as i16;
    affineSrc.sx = crate::gl!((sBerryBlender.r()).centerScale) as i16;
    affineSrc.sy = crate::gl!((sBerryBlender.r()).centerScale) as i16;
    affineSrc.alpha = crate::gl!((sBerryBlender.r()).arrowPos);
    dest.set(affineSrc);
}
pub fn GetBlenderArrowPosition() -> u16 {
    crate::gl!((sBerryBlender.r()).arrowPos)
}
fn UpdateBlenderCenter() {
    let mut playerId: u8 = 0;
    if gReceivedRemoteLinkPlayers.get() != 0 {
        playerId = GetMultiplayerId();
    }
    if gWirelessCommType.get() != 0 && gReceivedRemoteLinkPlayers.get() != 0 {
        if playerId == 0 {
            crate::gl!(
                (sBerryBlender.r()).arrowPos += crate::gl!((sBerryBlender.r()).speed) as u16
            );
            crate::gl!(gSendCmd[5] = crate::gl!((sBerryBlender.r()).progressBarValue));
            crate::gl!(gSendCmd[6] = crate::gl!((sBerryBlender.r()).arrowPos));
            DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
        } else {
            if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK == RFUCMD_BLENDER_SEND_KEYS as i32 {
                crate::gl!((sBerryBlender.r()).progressBarValue = crate::gl!(gRecvCmds[0][5]));
                crate::gl!((sBerryBlender.r()).arrowPos = crate::gl!(gRecvCmds[0][6]));
                DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
            }
        }
    } else {
        crate::gl!((sBerryBlender.r()).arrowPos += crate::gl!((sBerryBlender.r()).speed) as u16);
        DrawBlenderCenter(crate::gl!(&(sBerryBlender.r()).bgAffineSrc));
    }
}
fn SetBgPos() {
    SetGpuReg(REG_OFFSET_BG1HOFS, crate::gl!((sBerryBlender.r()).bg_X));
    SetGpuReg(REG_OFFSET_BG1VOFS, crate::gl!((sBerryBlender.r()).bg_Y));
    SetGpuReg(REG_OFFSET_BG0HOFS, crate::gl!((sBerryBlender.r()).bg_X));
    SetGpuReg(REG_OFFSET_BG0VOFS, crate::gl!((sBerryBlender.r()).bg_Y));
}
pub(crate) fn SpriteCB_Particle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) / 8);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[3]) / 8);
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroySprite(sprite);
    }
}
fn CreateParticleSprites() {
    let limit: i32 = Random() as i32 % 2 + 1;
    for i in 0..limit {
        let rand: u16 = crate::gl!((sBerryBlender.r()).arrowPos) + (Random() as i32 % 20) as u16;
        let x: i32 = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [(rand as i32 & 0xFF) + 64]
            / 4) as i32;
        let y: i32 = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [rand as i32 & 0xFF]
            / 4) as i32;
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Particles),
            x as i16 + 120,
            y as i16 + 80,
            1,
        );
        crate::gl!(gSprites[spriteId].data[0] = 16 - (Random() as i32 % 32) as i16);
        crate::gl!(gSprites[spriteId].data[1] = 16 - (Random() as i32 % 32) as i16);
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_Particle));
    }
}
pub(crate) fn SpriteCB_ScoreSymbol(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[0]) / 3));
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_ScoreSymbolBest(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[0]) * 2));
    if crate::gl!(sprite.y2) < -12 {
        crate::gl!(sprite.y2 = -12);
    }
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroySprite(sprite);
    }
}
fn SetPlayerBerryData(playerId: u8, itemId: u16) {
    crate::gl!((sBerryBlender.r()).chosenItemId[playerId] = itemId);
    ConvertItemToBlenderBerry(
        crate::gl!(&(sBerryBlender.r()).blendedBerries[playerId]),
        itemId,
    );
}
pub(crate) fn SpriteCB_CountdownNumber(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            crate::gl!(sprite.data[sYPos] += 8);
            if crate::gl!(sprite.data[sYPos]) > 88 {
                crate::gl!(sprite.data[sYPos] = 88);
                crate::gl!(sprite.data[sState] += 1);
                PlaySE(SE_BALL_BOUNCE_1);
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[sDelay] += 1);
                crate::gl!(sprite.data[sDelay])
            }) > 20
            {
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!(sprite.data[sDelay] = 0);
            }
        }
        2 => {
            crate::gl!(sprite.data[sYPos] += 4);
            if crate::gl!(sprite.data[sYPos]) > 176 {
                if ({
                    crate::gl!(sprite.data[sAnimId] += 1);
                    crate::gl!(sprite.data[sAnimId])
                }) == 3
                {
                    DestroySprite(sprite);
                    CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Start), 120, -20, 2);
                } else {
                    crate::gl!(sprite.data[sState] = 0);
                    crate::gl!(sprite.data[sYPos] = -16);
                    StartSpriteAnim(sprite, crate::gl!(sprite.data[sAnimId]) as u8);
                }
            }
        }
        _ => {}
    }
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[sYPos]));
}
pub(crate) fn SpriteCB_Start(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.data[1] += 8);
            if crate::gl!(sprite.data[1]) > 92 {
                crate::gl!(sprite.data[1] = 92);
                crate::gl!(sprite.data[0] += 1);
                PlaySE(SE_PIN);
            }
        }
        1 => {
            crate::gl!(sprite.data[2] += 1);
            if crate::gl!(sprite.data[2]) > 20 {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.data[1] += 4);
            if crate::gl!(sprite.data[1]) > 176 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
                DestroySprite(sprite);
            }
        }
        _ => {}
    }
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[1]));
}
fn TryUpdateProgressBar(current: u16, limit: u16) {
    if crate::gl!((sBerryBlender.r()).maxProgressBarValue) < current {
        crate::gl!((sBerryBlender.r()).maxProgressBarValue += 2);
        UpdateProgressBar(crate::gl!((sBerryBlender.r()).maxProgressBarValue), limit);
    }
}
fn UpdateProgressBar(value: u16, limit: u16) {
    let vram: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::vram(0x6006000);
    let amountFilled: i32 = div_i32(value as i32 * 64, limit as i32);
    let maxFilledSegment: i32 = amountFilled / 8;
    let mut i: i32 = 0;
    while i < maxFilledSegment {
        *vram.at(11 + i) = PROGRESS_BAR_FILLED_TOP;
        *vram.at(43 + i) = PROGRESS_BAR_FILLED_BOTTOM;
        i += 1;
    }
    let subSegmentsFilled: i32 = amountFilled % 8;
    if subSegmentsFilled != 0 {
        *vram.at(11 + i) = subSegmentsFilled as u16 + PROGRESS_BAR_EMPTY_TOP;
        *vram.at(43 + i) = subSegmentsFilled as u16 + PROGRESS_BAR_EMPTY_BOTTOM;
        i += 1;
    }
    while i < 8 {
        *vram.at(11 + i) = PROGRESS_BAR_EMPTY_TOP;
        *vram.at(43 + i) = PROGRESS_BAR_EMPTY_BOTTOM;
        i += 1;
    }
}
fn ArrowSpeedToRPM(speed: u16) -> u32 {
    (360000 * speed as i32 / 0x10000) as u32
}
fn UpdateRPM(speed: u16) {
    let mut digits: CArray<u8, 5> = zeroed();
    let mut currentRPM: u32 = ArrowSpeedToRPM(speed);
    if (crate::gl!((sBerryBlender.r()).maxRPM) as u32) < currentRPM {
        crate::gl!((sBerryBlender.r()).maxRPM = currentRPM as u16);
    }
    for i in 0..5u8 {
        digits[i] = (currentRPM % 10) as u8;
        currentRPM /= 10;
    }
    *crate::global::Link::<u16>::video(100688984_usize as usize) = digits[4] as u16 + RPM_DIGIT;
    *crate::global::Link::<u16>::video(100688986_usize as usize) = digits[3] as u16 + RPM_DIGIT;
    *crate::global::Link::<u16>::video(100688988_usize as usize) = digits[2] as u16 + RPM_DIGIT;
    *crate::global::Link::<u16>::video(100688992_usize as usize) = digits[1] as u16 + RPM_DIGIT;
    *crate::global::Link::<u16>::video(100688994_usize as usize) = digits[0] as u16 + RPM_DIGIT;
}
fn ShakeBgCoordForHit(mut coord: crate::global::Loan<'_, i16>, speed: u16) {
    if *coord == 0 {
        *coord = rem_i32(Random() as i32, speed as i32) as i16 - (speed as i32 / 2) as i16;
    }
}
fn RestoreBgCoord(mut coord: crate::global::Loan<'_, i16>) {
    if *coord < 0 {
        *coord += 1;
    }
    if *coord > 0 {
        *coord -= 1;
    }
}
fn RestoreBgCoords() {
    RestoreBgCoord(crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).bg_X)).cast());
    RestoreBgCoord(crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).bg_Y)).cast());
}
fn BlenderLandShakeBgCoord(mut coord: crate::global::Loan<'_, i16>, timer: u16) {
    let mut strength: i32 = 0;
    if timer < 10 {
        strength = 16;
    } else {
        strength = 8;
    }
    if *coord == 0 {
        *coord = rem_i32(Random() as i32, strength) as i16 - (strength / 2) as i16;
    } else {
        if *coord < 0 {
            *coord += 1;
        }
        if *coord > 0 {
            *coord -= 1;
        }
    }
}
fn UpdateBlenderLandScreenShake() -> u8 {
    if crate::gl!((sBerryBlender.r()).framesToWait) == 0 {
        crate::gl!((sBerryBlender.r()).bg_X = 0);
        crate::gl!((sBerryBlender.r()).bg_Y = 0);
    }
    crate::gl!((sBerryBlender.r()).framesToWait += 1);
    BlenderLandShakeBgCoord(
        crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).bg_X)).cast(),
        crate::gl!((sBerryBlender.r()).framesToWait) as u16,
    );
    BlenderLandShakeBgCoord(
        crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).bg_Y)).cast(),
        crate::gl!((sBerryBlender.r()).framesToWait) as u16,
    );
    if crate::gl!((sBerryBlender.r()).framesToWait) == 20 {
        crate::gl!((sBerryBlender.r()).bg_X = 0);
        crate::gl!((sBerryBlender.r()).bg_Y = 0);
        return TRUE;
    }
    FALSE
}
pub(crate) fn SpriteCB_PlayerArrow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = -(crate::gl!((sBerryBlender.r()).bg_X) as i16));
    crate::gl!(sprite.y2 = -(crate::gl!((sBerryBlender.r()).bg_Y) as i16));
}
fn TryUpdateBerryBlenderRecord() {
    if crate::gl!(
        (crate::save_blocks::save1()).berryBlenderRecords
            [crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2]
    ) < crate::gl!((sBerryBlender.r()).maxRPM)
    {
        crate::gl!(
            (gSaveBlock1Ptr.r()).berryBlenderRecords
                [crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 2] =
                crate::gl!((sBerryBlender.r()).maxRPM)
        );
    }
}
fn PrintBlendingResults() -> u8 {
    let mut i: u16 = 0;
    let mut xPos: i32 = 0;
    let mut yPos: i32 = 0;
    let mut pokeblock: Pokeblock = zeroed();
    let mut flavors: CArray<u8, 6> = zeroed();
    let mut text: CArray<u8, 40> = zeroed();
    let mut berryIds: CArray<u16, 4> = zeroed();
    match crate::gl!((sBerryBlender.r()).mainState) {
        0 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).framesToWait = 17);
        }
        1 => {
            crate::gl!((sBerryBlender.r()).framesToWait -= 10);
            if crate::gl!((sBerryBlender.r()).framesToWait) < 0 {
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        2 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 20
            {
                for i in 0..(NUM_SCORE_TYPES as u16) {
                    DestroySprite({
                        let gl_i5 = crate::gl!((sBerryBlender.r()).scoreIconIds[i]);
                        crate::gl!(&gSprites[gl_i5])
                    });
                }
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        3 => {
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Link::first(&sText_BlendingResults),
                0xA8,
            );
            Blender_AddTextPrinter(
                WIN_RESULTS,
                crate::global::Link::first(&sText_BlendingResults),
                xPos as u8,
                1,
                TEXT_SKIP_DRAW as i32,
                0,
            );
            if crate::gl!((sBerryBlender.r()).numPlayers) == BLENDER_MAX_PLAYERS as u8 {
                yPos = 17;
            } else {
                yPos = 21;
            }
            i = 0;
            while i < crate::gl!((sBerryBlender.r()).numPlayers) as u16 {
                let place: u8 = crate::gl!((sBerryBlender.r()).playerPlaces[i]);
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    i as i32 + 1,
                    STR_CONV_MODE_LEFT_ALIGN,
                    1,
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Link::first(&sText_Dot),
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Space),
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Loan::to(crate::gl!(&gLinkPlayers[place].name[0])),
                );
                Blender_AddTextPrinter(
                    WIN_RESULTS,
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    8,
                    yPos as u8,
                    TEXT_SKIP_DRAW as i32,
                    3,
                );
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Loan::to(crate::gl!(
                        &(sBerryBlender.r()).blendedBerries[place].name[0]
                    )),
                );
                ConvertInternationalString(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::gl!(gLinkPlayers[place].language) as u8,
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Link::first(&sText_SpaceBerry),
                );
                Blender_AddTextPrinter(
                    WIN_RESULTS,
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    0x54,
                    yPos as u8,
                    TEXT_SKIP_DRAW as i32,
                    3,
                );
                yPos += 16;
                i += 1;
            }
            Blender_AddTextPrinter(
                WIN_RESULTS,
                crate::global::Link::first(&sText_MaximumSpeed),
                0,
                0x51,
                TEXT_SKIP_DRAW as i32,
                3,
            );
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                crate::gl!((sBerryBlender.r()).maxRPM) as i32 / 100,
                STR_CONV_MODE_RIGHT_ALIGN,
                3,
            );
            StringAppend(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                crate::global::Link::first(&sText_Dot),
            );
            ConvertIntToDecimalStringN(
                crate::global::Loan::items(&mut text),
                crate::gl!((sBerryBlender.r()).maxRPM) as i32 % 100,
                STR_CONV_MODE_LEADING_ZEROS,
                2,
            );
            StringAppend(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                crate::global::Loan::items(&mut text),
            );
            StringAppend(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                crate::global::Link::first(&sText_RPM),
            );
            xPos = GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                0xA8,
            );
            Blender_AddTextPrinter(
                WIN_RESULTS,
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                xPos as u8,
                0x51,
                TEXT_SKIP_DRAW as i32,
                3,
            );
            Blender_AddTextPrinter(
                WIN_RESULTS,
                crate::global::Link::first(&sText_Time),
                0,
                0x61,
                TEXT_SKIP_DRAW as i32,
                3,
            );
            let seconds: u16 = (crate::gl!((sBerryBlender.r()).gameFrameTime) / 60 % 60) as u16;
            let minutes: u16 = (crate::gl!((sBerryBlender.r()).gameFrameTime) / 3600) as u16;
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                minutes as i32,
                STR_CONV_MODE_LEADING_ZEROS,
                2,
            );
            let txtPtr: crate::global::Loan<'_, u8> = StringAppend(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                crate::global::Link::first(&sText_Min),
            );
            ConvertIntToDecimalStringN(txtPtr, seconds as i32, STR_CONV_MODE_LEADING_ZEROS, 2);
            StringAppend(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                crate::global::Link::first(&sText_Sec),
            );
            xPos = GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                0xA8,
            );
            Blender_AddTextPrinter(
                WIN_RESULTS,
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                xPos as u8,
                0x61,
                TEXT_SKIP_DRAW as i32,
                3,
            );
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
            CopyWindowToVram(WIN_RESULTS, COPYWIN_GFX);
        }
        4 => {
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        5 => {
            ClearStdWindowAndFrameToTransparent(WIN_RESULTS, TRUE);
            for i in 0..(BLENDER_MAX_PLAYERS as u16) {
                if crate::gl!((sBerryBlender.r()).chosenItemId[i]) != 0 {
                    berryIds[i] =
                        crate::gl!((sBerryBlender.r()).chosenItemId[i]) - ITEM_CHERI_BERRY;
                }
                if crate::gl!((sBerryBlender.r()).arrowIdToPlayerId[i]) != NO_PLAYER {
                    PutWindowTilemap(i as u8);
                    CopyWindowToVram(i as u8, COPYWIN_FULL);
                }
            }
            Debug_SetStageVars();
            CalculatePokeblock(
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).blendedBerries[0])),
                crate::global::lend(&mut pokeblock),
                crate::gl!((sBerryBlender.r()).numPlayers),
                crate::global::Loan::items(&mut flavors),
                crate::gl!((sBerryBlender.r()).maxRPM),
            );
            PrintMadePokeblockString(
                crate::global::lend(&mut pokeblock),
                crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
            );
            TryAddContestLinkTvShow(
                crate::global::lend(&mut pokeblock),
                crate::gl!(&(sBerryBlender.r()).tvBlender),
            );
            CreateTask(Some(Task_PlayPokeblockFanfare), 6);
            IncrementDailyBerryBlender();
            RemoveBagItem(gSpecialVar_ItemId.get(), 1);
            AddPokeblock(crate::global::lend(&mut pokeblock));
            crate::gl!((sBerryBlender.r()).textState = 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        6 if PrintMessage(
            crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).textState)),
            crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
            GetPlayerTextSpeedDelay() as i32,
        ) != 0 =>
        {
            TryUpdateBerryBlenderRecord();
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
fn PrintMadePokeblockString(
    pokeblock: &crate::global::Global<Pokeblock>,
    mut dst: crate::global::Loan<'_, u8>,
) {
    let mut text: CArray<u8, 12> = zeroed();
    *dst = EOS;
    StringCopy(
        dst,
        crate::pokeblock::gPokeblockNames[crate::gl!(pokeblock.color)],
    );
    StringAppend(dst, crate::global::Link::first(&sText_WasMade));
    StringAppend(dst, crate::global::Link::first(&sText_NewLine));
    let flavorLvl: u8 = GetHighestPokeblocksFlavorLevel(pokeblock);
    let feel: u8 = GetPokeblocksFeel(pokeblock);
    StringAppend(dst, crate::global::Link::first(&sText_TheLevelIs));
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut text),
        flavorLvl as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    StringAppend(dst, crate::global::Loan::items(&mut text));
    StringAppend(dst, crate::global::Link::first(&sText_TheFeelIs));
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut text),
        feel as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    StringAppend(dst, crate::global::Loan::items(&mut text));
    StringAppend(dst, crate::global::Link::first(&sText_Dot2));
    StringAppend(dst, crate::global::Link::first(&sText_NewParagraph));
}
fn SortBasedOnPoints(
    places: crate::global::Loan<'_, u8>,
    playersNum: u8,
    scores: crate::global::Loan<'_, u32>,
) {
    for i in 0..(playersNum as i32) {
        for j in 0..(playersNum as i32) {
            if *scores.at(*places.at(i)) > *scores.at(*places.at(j)) {
                let temp: u8 = *places.at(i);
                *places.at(i) = *places.at(j);
                *places.at(j) = temp;
            }
        }
    }
}
fn SortScores() {
    let mut playerId: u8 = 0;
    let mut places: CArray<u8, 4> = zeroed();
    let mut points: CArray<u32, 4> = zeroed();
    for i in 0..crate::gl!((sBerryBlender.r()).numPlayers) {
        places[i] = i;
    }
    for i in 0..crate::gl!((sBerryBlender.r()).numPlayers) {
        points[i] = 0xf4240 * crate::gl!((sBerryBlender.r()).scores[i][0]) as u32;
        points[i] += 1000 * crate::gl!((sBerryBlender.r()).scores[i][1]) as u32;
        points[i] += 1000 - crate::gl!((sBerryBlender.r()).scores[i][2]) as u32;
    }
    SortBasedOnPoints(
        crate::global::Loan::items(&mut places),
        crate::gl!((sBerryBlender.r()).numPlayers),
        crate::global::Loan::items(&mut points),
    );
    let mut i: u8 = 0;
    while i < crate::gl!((sBerryBlender.r()).numPlayers) {
        crate::gl!((sBerryBlender.r()).playerPlaces[i] = places[i]);
        i += 1;
    }
    if gReceivedRemoteLinkPlayers.get() == 0 {
        playerId = 0;
    } else {
        playerId = GetMultiplayerId();
    }
    i = 0;
    while i < crate::gl!((sBerryBlender.r()).numPlayers) {
        if crate::gl!((sBerryBlender.r()).playerPlaces[i]) == playerId {
            crate::gl!((sBerryBlender.r()).ownRanking = i);
        }
        i += 1;
    }
}
fn PrintBlendingRanking() -> u8 {
    let mut i: u16 = 0;
    let mut xPos: i32 = 0;
    let mut yPos: i32 = 0;
    match crate::gl!((sBerryBlender.r()).mainState) {
        0 => {
            crate::gl!((sBerryBlender.r()).mainState += 1);
            crate::gl!((sBerryBlender.r()).framesToWait = 255);
        }
        1 => {
            crate::gl!((sBerryBlender.r()).framesToWait -= 10);
            if crate::gl!((sBerryBlender.r()).framesToWait) < 0 {
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        2 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 20
            {
                crate::gl!((sBerryBlender.r()).framesToWait = 0);
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        3 => {
            DrawStdFrameWithCustomTileAndPalette(WIN_RESULTS, FALSE, 1, 0xD);
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Link::first(&sText_Ranking),
                168,
            );
            Blender_AddTextPrinter(
                WIN_RESULTS,
                crate::global::Link::first(&sText_Ranking),
                xPos as u8,
                1,
                TEXT_SKIP_DRAW as i32,
                0,
            );
            crate::gl!(
                (sBerryBlender.r()).scoreIconIds[0] = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_ScoreSymbols),
                    128,
                    52,
                    0,
                )
            );
            StartSpriteAnim(
                {
                    let gl_i6 = crate::gl!((sBerryBlender.r()).scoreIconIds[0]);
                    crate::gl!(&gSprites[gl_i6])
                },
                SCOREANIM_BEST_STATIC,
            );
            {
                let gl_i7 = crate::gl!((sBerryBlender.r()).scoreIconIds[0]);
                crate::gl!(gSprites[gl_i7].callback = Some(SpriteCallbackDummy))
            };
            crate::gl!(
                (sBerryBlender.r()).scoreIconIds[1] = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_ScoreSymbols),
                    160,
                    52,
                    0,
                )
            );
            {
                let gl_i8 = crate::gl!((sBerryBlender.r()).scoreIconIds[1]);
                crate::gl!(gSprites[gl_i8].callback = Some(SpriteCallbackDummy))
            };
            crate::gl!(
                (sBerryBlender.r()).scoreIconIds[2] = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_ScoreSymbols),
                    192,
                    52,
                    0,
                )
            );
            StartSpriteAnim(
                {
                    let gl_i9 = crate::gl!((sBerryBlender.r()).scoreIconIds[2]);
                    crate::gl!(&gSprites[gl_i9])
                },
                SCOREANIM_MISS,
            );
            {
                let gl_i10 = crate::gl!((sBerryBlender.r()).scoreIconIds[2]);
                crate::gl!(gSprites[gl_i10].callback = Some(SpriteCallbackDummy))
            };
            SortScores();
            yPos = 41;
            i = 0;
            while i < crate::gl!((sBerryBlender.r()).numPlayers) as u16 {
                let place: u8 = crate::gl!((sBerryBlender.r()).playerPlaces[i]);
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    i as i32 + 1,
                    STR_CONV_MODE_LEFT_ALIGN,
                    1,
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Link::first(&sText_Dot),
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Space),
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::global::Loan::to(crate::gl!(&gLinkPlayers[place].name[0])),
                );
                Blender_AddTextPrinter(
                    WIN_RESULTS,
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    0,
                    yPos as u8,
                    TEXT_SKIP_DRAW as i32,
                    3,
                );
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::gl!((sBerryBlender.r()).scores[place][0]) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    3,
                );
                Blender_AddTextPrinter(
                    WIN_RESULTS,
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    78,
                    yPos as u8,
                    TEXT_SKIP_DRAW as i32,
                    3,
                );
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::gl!((sBerryBlender.r()).scores[place][1]) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    3,
                );
                Blender_AddTextPrinter(
                    WIN_RESULTS,
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    110,
                    yPos as u8,
                    TEXT_SKIP_DRAW as i32,
                    3,
                );
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    crate::gl!((sBerryBlender.r()).scores[place][2]) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    3,
                );
                Blender_AddTextPrinter(
                    WIN_RESULTS,
                    crate::global::Loan::to(crate::gl!(&(sBerryBlender.r()).stringVar[0])),
                    142,
                    yPos as u8,
                    TEXT_SKIP_DRAW as i32,
                    3,
                );
                yPos += 16;
                i += 1;
            }
            PutWindowTilemap(WIN_RESULTS);
            CopyWindowToVram(WIN_RESULTS, COPYWIN_FULL);
            crate::gl!((sBerryBlender.r()).framesToWait = 0);
            crate::gl!((sBerryBlender.r()).mainState += 1);
        }
        4 => {
            if ({
                crate::gl!((sBerryBlender.r()).framesToWait += 1);
                crate::gl!((sBerryBlender.r()).framesToWait)
            }) > 20
            {
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        5 => {
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                PlaySE(SE_SELECT);
                crate::gl!((sBerryBlender.r()).mainState += 1);
            }
        }
        6 => {
            crate::gl!((sBerryBlender.r()).mainState = 0);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ShowBerryBlenderRecordWindow() {
    let mut text: CArray<u8, 32> = zeroed();
    let winTemplate: WindowTemplate = *sBlenderRecordWindowTemplate;
    gRecordsWindowId.set(AddWindow(&winTemplate) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    let mut xPos: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_BlenderMaxSpeedRecord),
        144,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_BlenderMaxSpeedRecord),
        xPos as u8,
        1,
        0,
        None,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_234Players),
        4,
        41,
        0,
        None,
    );
    let yPos: i32 = 41;
    for i in 0..NUM_SCORE_TYPES {
        let record: u32 = crate::gl!((crate::save_blocks::save1()).berryBlenderRecords[i]) as u32;
        let mut txtPtr: crate::global::Loan<'_, u8> = ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            (record / 100) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            3,
        );
        txtPtr = StringAppend(txtPtr, crate::global::Link::first(&sText_Dot));
        txtPtr = ConvertIntToDecimalStringN(
            txtPtr,
            (record % 100) as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            2,
        );
        txtPtr = StringAppend(txtPtr, crate::global::Link::first(&sText_RPM));
        xPos = GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            unsafe {
                /* SAFETY: a local, which `GetStringRightAlignXOffset` doesn't keep. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            140,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            xPos as u8,
            yPos as u8 + i as u8 * 16,
            0,
            None,
        );
    }
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
pub(crate) fn Task_PlayPokeblockFanfare(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        PlayFanfare(MUS_LEVEL_UP);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    }
    if IsFanfareTaskInactive() != 0 {
        PlayBGM(crate::gl!((sBerryBlender.r()).savedMusic));
        DestroyTask(taskId);
    }
}
fn TryAddContestLinkTvShow(
    pokeblock: &crate::global::Global<Pokeblock>,
    tvBlender: &crate::global::Global<TvBlenderStruct>,
) -> u32 {
    let flavorLevel: u8 = GetHighestPokeblocksFlavorLevel(pokeblock);
    let sheen: u16 = div_i32(flavorLevel as i32 * 10, GetPokeblocksFeel(pokeblock) as i32) as u16;
    crate::gl!(tvBlender.pokeblockSheen = sheen as u8);
    crate::gl!(tvBlender.pokeblockColor = crate::gl!(pokeblock.color));
    crate::gl!(tvBlender.name[0] = EOS);
    if gReceivedRemoteLinkPlayers.get() != 0 {
        if crate::gl!((sBerryBlender.r()).ownRanking) == 0 && sheen > 20 {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&tvBlender.name[0])),
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[crate::gl!(
                        (sBerryBlender.r()).playerPlaces
                            [crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 1]
                    )]
                    .name[0]
                )),
            );
            crate::gl!(tvBlender.pokeblockFlavor = GetPokeblocksFlavor(pokeblock));
            if Put3CheersForPokeblocksOnTheAir(
                crate::global::Loan::to(crate::gl!(&tvBlender.name[0])),
                crate::gl!(tvBlender.pokeblockFlavor),
                crate::gl!(tvBlender.pokeblockColor),
                crate::gl!(tvBlender.pokeblockSheen),
                ({
                    let gl_i11 = crate::gl!(
                        (sBerryBlender.r()).playerPlaces
                            [crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 1]
                    );
                    crate::gl!(gLinkPlayers[gl_i11].language)
                }) as u8,
            ) != 0
            {
                return TRUE as u32;
            }
            return FALSE as u32;
        } else if crate::gl!((sBerryBlender.r()).ownRanking) as i32
            == crate::gl!((sBerryBlender.r()).numPlayers) as i32 - 1
            && sheen <= 20
        {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&tvBlender.name[0])),
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[crate::gl!((sBerryBlender.r()).playerPlaces[0])].name[0]
                )),
            );
            crate::gl!(tvBlender.pokeblockFlavor = GetPokeblocksFlavor(pokeblock));
            if Put3CheersForPokeblocksOnTheAir(
                crate::global::Loan::to(crate::gl!(&tvBlender.name[0])),
                crate::gl!(tvBlender.pokeblockFlavor),
                crate::gl!(tvBlender.pokeblockColor),
                crate::gl!(tvBlender.pokeblockSheen),
                ({
                    let gl_i12 = crate::gl!((sBerryBlender.r()).playerPlaces[0]);
                    crate::gl!(gLinkPlayers[gl_i12].language)
                }) as u8,
            ) != 0
            {
                return TRUE as u32;
            }
            return FALSE as u32;
        }
    }
    FALSE as u32
}
fn Blender_AddTextPrinter(
    windowId: u8,
    string: crate::global::Link<u8>,
    x: u8,
    y: u8,
    speed: i32,
    caseId: i32,
) {
    let mut txtColor: CArray<u8, 3> = zeroed();
    let letterSpacing: u32 = 0;
    match caseId {
        1 => {
            txtColor[0] = 0x0;
            txtColor[1] = TEXT_COLOR_DARK_GRAY;
            txtColor[2] = TEXT_COLOR_LIGHT_GRAY;
        }
        2 => {
            txtColor[0] = 0x0;
            txtColor[1] = TEXT_COLOR_RED;
            txtColor[2] = TEXT_COLOR_LIGHT_RED;
        }
        _ => {
            txtColor[0] = TEXT_COLOR_WHITE;
            txtColor[1] = TEXT_COLOR_DARK_GRAY;
            txtColor[2] = TEXT_COLOR_LIGHT_GRAY;
        }
    }
    if caseId != 3 {
        FillWindowPixelBuffer(windowId, txtColor[0] | txtColor[0] << 4);
    }
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x,
        y,
        letterSpacing as u8,
        1,
        crate::global::Loan::items(&mut txtColor),
        speed as i8,
        string,
    );
}
pub(crate) fn PrintMessage(
    mut textState: crate::global::Loan<'_, i16>,
    string: crate::global::Link<u8>,
    textSpeed: i32,
) -> u32 {
    match *textState {
        0 => {
            DrawDialogFrameWithCustomTileAndPalette(WIN_MSG, FALSE, 0x14, 0xF);
            Blender_AddTextPrinter(WIN_MSG, string, 0, 1, textSpeed, 0);
            PutWindowTilemap(WIN_MSG);
            CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
            *textState += 1;
        }
        1 if IsTextPrinterActive(WIN_MSG) == 0 => {
            *textState = 0;
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
