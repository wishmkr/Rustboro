//! Translated from `src/dodrio_berry_picking.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::self_assignment,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_labels,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, IsDma3ManagerBusyWithBgCopy, ResetBgsAndClearDma3BusyFlags,
    ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::ffi::gSpecialVar_Result;
use crate::gpu_regs::SetGpuReg;
use crate::item::{AddBagItem, CheckBagHasSpace, CopyItemName};
use crate::link::{
    GetBlockReceivedStatus, GetLinkPlayerCount, GetLinkPlayerCountAsBitFlags, GetMultiplayerId,
    IsLinkTaskFinished, ResetBlockReceivedFlags, SendBlock, SetCloseLinkCallback, gLinkPlayers,
    gReceivedRemoteLinkPlayers,
};
use crate::link::{gBlockRecvBuffer, gRecvCmds};
use crate::link_rfu_2::{ClearRecvCommands, Rfu_SendPacket, Rfu_SetLinkStandbyCallback};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::m4a::m4aSongNumStop;
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized3, DecompressAndCopyTileDataToVram,
    DrawDialogueFrame, FreeTempTileDataBuffersIfPossible, InitStandardTextBoxWindows,
    InitTextBoxGfxAndPrinters, ResetTempTileDataBuffers,
};
use crate::minigame_countdown::{IsMinigameCountdownRunning, StartMinigameCountdown};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::pokemon::{GetMonData2, IsMonShiny, gPlayerParty};
use crate::random::Random;
use crate::save::Task_LinkFullSave;
use crate::script::ScriptContext_Enable;
use crate::sound::{
    FadeOutAndFadeInNewMapMusic, FadeOutAndPlayNewMapMusic, IsSEPlaying, PlayFanfareByFanfareNum,
    PlayNewMapMusic, PlaySE, StopMapMusic, WaitFanfare,
};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx_, rbox_fill_rectangle};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap, RemoveWindow,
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
/// `DynamicPlaceholderTextUtil_ExpandPlaceholders` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_ExpandPlaceholders(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
) -> crate::global::Link<u8> {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_ExpandPlaceholders(
            a0 as _,
            a1.rom().cast(),
        )
        .cast()
    }
}
/// `DynamicPlaceholderTextUtil_SetPlaceholderPtr` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_SetPlaceholderPtr(a0: u8, a1: crate::global::Link<u8>) {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            a0,
            a1.rom().cast(),
        );
    }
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
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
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
const sTimer: usize = 1;
const sUnused1: usize = 2;
const sUnused2: usize = 3;
const sUnused3: usize = 4;
// Data tables (translate with cdata.py): sActiveColumnMap sDodrioHeadToColumnMap sDodrioNeighborMap sPlayerIdAtColumn sUnsharedColumns sDuplicateGfx sBerryFallDelays sTreeBorderXPos sDifficultyThresholds sPrizeBerryIds sLeaderFuncs sMemberFuncs sBerryScoreMultipliers sWindowTemplates_Records sRecordsTexts sRecordNumMaxDigits sRecordTextYCoords sRecordNumYCoords sDebug_BerryResults sJPText_Vowels sText_Letters sText_Digits sDebug_PlayerNames sBgTemplates sWindowTemplate_Dummy sWindowTemplates_Results sWindowTemplate_Prize sWindowTemplates_PlayAgain sWindowTemplate_DroppedOut sWindowTemplate_CommStandby sActiveColumnMap_Duplicate sDodrioHeadToColumnMap_Duplicate sDodrioNeighborMap_Duplicate sPlayerIdAtColumn_Duplicate sUnsharedColumns_Duplicate sBg_Pal sDodrioNormal_Pal sDodrioShiny_Pal sStatus_Pal sBerries_Pal sBerries_Gfx sCloud_Pal sBg_Gfx sTreeBorder_Gfx sStatus_Gfx sCloud_Gfx sDodrio_Gfx sBg_Tilemap sTreeBorderRight_Tilemap sTreeBorderLeft_Tilemap sOamData_Dodrio sOamData_16x16_Priority0 sOamData_Berry sOamData_Cloud sAnim_Dodrio_Normal sAnim_Dodrio_PickRight sAnim_Dodrio_PickMiddle sAnim_Dodrio_PickLeft sAnim_Dodrio_Down sAnims_Dodrio sAnims_StatusBar_Yellow sAnims_StatusBar_Gray sAnims_StatusBar_Red sAnims_StatusBar sAnim_Berry_Blue sAnim_Berry_Green sAnim_Berry_Gold sAnim_Berry_BlueSquished sAnim_Berry_GreenSquished sAnim_Berry_GoldSquished sAnim_Berry_Eaten sAnim_Berry_Empty1 sAnim_Berry_Empty2 sAnims_Berry sAnim_Cloud sAnims_Cloud sUnusedSounds sBerryIconXCoords sCloudStartCoords sTextColorTable sNameWindowCoords_1Player sNameWindowCoords_2Players sNameWindowCoords_3Players sNameWindowCoords_4Players sNameWindowCoords_5Players sNameWindowCoords sRankingTexts sResultsXCoords sResultsYCoords sRankingYCoords sGfxFuncs moveDelays.0

/// `struct DodrioGame`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DodrioGame {
    pub exitCallback: Option<fn()>,
    pub taskId: u8,
    _pad0: [u8; 3],
    pub playersReceived: u8,
    _pad1: [u8; 3],
    pub startState: u8,
    _pad2: [u8; 3],
    pub state: u8,
    _pad3: [u8; 3],
    pub timer: u8,
    _pad4: [u8; 3],
    pub funcId: u8,
    _pad5: [u8; 3],
    pub prevFuncId: u8,
    _pad6: [u8; 3],
    pub isLeader: u8,
    _pad7: [u8; 3],
    pub numPlayers: u8,
    _pad8: [u8; 3],
    pub multiplayerId: u8,
    pub unused1: CArray<u8, 7>,
    pub countdownEndDelay: u8,
    _pad9: [u8; 3],
    pub posToPlayerId: CArray<u8, 5>,
    _pad10: [u8; 3],
    pub unused2: u8,
    _pad11: [u8; 3],
    pub numGraySquares: u8,
    _pad12: [u8; 3],
    pub berryColStart: u8,
    _pad13: [u8; 3],
    pub berryColEnd: u8,
    pub berryResults: CArray<CArray<u16, 6>, 5>,
    pub berriesEaten: CArray<u16, 5>,
    pub difficulty: CArray<u8, 5>,
    _pad14: [u8; 3],
    pub pickStateQueue: CArray<u8, 4>,
    pub eatTimer: CArray<u8, 11>,
    _pad15: [u8; 1],
    pub inputState: CArray<u8, 5>,
    _pad16: [u8; 3],
    pub inputDelay: CArray<u8, 5>,
    _pad17: [u8; 3],
    pub berryEatenBy: CArray<u8, 11>,
    _pad18: [u8; 1],
    pub berryState: CArray<u8, 11>,
    _pad19: [u8; 1],
    pub fallTimer: CArray<u8, 11>,
    _pad20: [u8; 1],
    pub newBerryTimer: CArray<u8, 11>,
    _pad21: [u8; 1],
    pub prevBerryIds: CArray<u8, 11>,
    _pad22: [u8; 1],
    pub playersAttemptingPick: CArray<CArray<u8, 2>, 11>,
    _pad23: [u8; 2],
    pub playAgainStates: CArray<u8, 5>,
    pub berriesPickedInRow: u16,
    pub maxBerriesPickedInRow: u16,
    pub startCountdown: u32,
    pub startGame: u32,
    pub berriesFalling: u32,
    pub clearRecvCmdTimer: u8,
    _pad24: [u8; 3],
    pub clearRecvCmds: u8,
    pub allReadyToEnd: u32,
    pub readyToEnd: CArray<u32, 5>,
    pub playingPickSound: u8,
    _pad25: [u8; 3],
    pub playingSquishSound: CArray<u8, 11>,
    _pad26: [u8; 1],
    pub endSoundState: u8,
    _pad27: [u8; 3],
    pub readyToStart: CArray<u8, 5>,
    pub gfx: DodrioGame_Gfx,
    pub monInfo: CArray<DodrioGame_MonInfo, 5>,
    pub players: CArray<DodrioGame_Player, 5>,
    pub player: DodrioGame_Player,
    pub scoreResults: CArray<DodrioGame_ScoreResults, 5>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame {}

unsafe impl Sync for DodrioGame {}

/// `struct StatusBar`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct StatusBar {
    pub unused: CArray<u8, 12>,
    pub entered: CArray<u8, 10>,
    pub yChange: CArray<i16, 10>,
    pub spriteIds: CArray<u16, 10>,
    pub flashTimer: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for StatusBar {}

unsafe impl Sync for StatusBar {}

/// `struct DodrioGame_Gfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DodrioGame_Gfx {
    pub tilemapBuffers: CArray<CArray<u16, 2048>, 3>,
    pub finished: u32,
    pub taskId: u8,
    _pad0: [u8; 3],
    pub windowIds: CArray<u8, 10>,
    _pad1: [u8; 2],
    pub state: u8,
    _pad2: [u8; 3],
    pub loadState: u8,
    _pad3: [u8; 3],
    pub timer: u16,
    _pad4: [u8; 2],
    pub cursorSelection: u8,
    _pad5: [u8; 3],
    pub playAgainState: u8,
    pub func: Option<fn()>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame_Gfx {}

unsafe impl Sync for DodrioGame_Gfx {}

/// `struct DodrioGame_Player`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DodrioGame_Player {
    pub name: CArray<u8, 16>,
    pub receivedGameStatePacket: u32,
    pub berries: DodrioGame_Berries,
    pub comm: DodrioGame_PlayerCommData,
    pub unused: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame_Player {}

unsafe impl Sync for DodrioGame_Player {}

/// `struct DodrioGame_MonInfo`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DodrioGame_MonInfo {
    pub isShiny: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame_MonInfo {}

unsafe impl Sync for DodrioGame_MonInfo {}

/// `struct DodrioGame_PlayerCommData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DodrioGame_PlayerCommData {
    pub pickState: u8,
    _pad0: [u8; 3],
    pub ateBerry: u8,
    _pad1: [u8; 3],
    pub missedBerry: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame_PlayerCommData {}

unsafe impl Sync for DodrioGame_PlayerCommData {}

/// `struct DodrioGame_Berries`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DodrioGame_Berries {
    pub ids: CArray<u8, 11>,
    pub fallDist: CArray<u8, 11>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame_Berries {}

unsafe impl Sync for DodrioGame_Berries {}

/// `struct DodrioGame_ScoreResults`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DodrioGame_ScoreResults {
    pub ranking: u8,
    pub score: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DodrioGame_ScoreResults {}

unsafe impl Sync for DodrioGame_ScoreResults {}

/// `struct ReadyToStartPacket`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ReadyToStartPacket {
    pub id: u8,
    _pad0: [u8; 3],
    pub ready: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ReadyToStartPacket {}

unsafe impl Sync for ReadyToStartPacket {}

/// `struct GameStatePacket`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct GameStatePacket {
    pub id: u8,
    bits_1: u8,
    bits_2: u8,
    bits_3: u8,
    bits_4: u8,
    bits_5: u8,
    bits_6: u8,
    bits_7: u8,
    bits_8: u8,
    bits_9: u8,
    bits_10: u8,
    bits_11: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for GameStatePacket {}

impl GameStatePacket {
    #[inline(always)]
    pub fn fallDist_Col0(&self) -> u8 {
        ((self.bits_1 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_fallDist_Col0(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn fallDist_Col1(&self) -> u8 {
        ((self.bits_1 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_fallDist_Col1(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
    #[inline(always)]
    pub fn fallDist_Col2(&self) -> u16 {
        ((self.bits_2 as u32) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col2(&mut self, v: u16) {
        self.bits_2 = (self.bits_2 & !0xf) | (v as u8 & 0xf);
    }
    #[inline(always)]
    pub fn fallDist_Col3(&self) -> u16 {
        ((self.bits_2 as u32 >> 4) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col3(&mut self, v: u16) {
        self.bits_2 = (self.bits_2 & !(0xf << 4)) | ((v as u8 & 0xf) << 4);
    }
    #[inline(always)]
    pub fn fallDist_Col4(&self) -> u16 {
        ((self.bits_3 as u32) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col4(&mut self, v: u16) {
        self.bits_3 = (self.bits_3 & !0xf) | (v as u8 & 0xf);
    }
    #[inline(always)]
    pub fn fallDist_Col5(&self) -> u16 {
        ((self.bits_3 as u32 >> 4) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col5(&mut self, v: u16) {
        self.bits_3 = (self.bits_3 & !(0xf << 4)) | ((v as u8 & 0xf) << 4);
    }
    #[inline(always)]
    pub fn fallDist_Col6(&self) -> u16 {
        ((self.bits_4 as u32) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col6(&mut self, v: u16) {
        self.bits_4 = (self.bits_4 & !0xf) | (v as u8 & 0xf);
    }
    #[inline(always)]
    pub fn fallDist_Col7(&self) -> u16 {
        ((self.bits_4 as u32 >> 4) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col7(&mut self, v: u16) {
        self.bits_4 = (self.bits_4 & !(0xf << 4)) | ((v as u8 & 0xf) << 4);
    }
    #[inline(always)]
    pub fn fallDist_Col8(&self) -> u16 {
        ((self.bits_5 as u32) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col8(&mut self, v: u16) {
        self.bits_5 = (self.bits_5 & !0xf) | (v as u8 & 0xf);
    }
    #[inline(always)]
    pub fn fallDist_Col9(&self) -> u16 {
        ((self.bits_5 as u32 >> 4) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_fallDist_Col9(&mut self, v: u16) {
        self.bits_5 = (self.bits_5 & !(0xf << 4)) | ((v as u8 & 0xf) << 4);
    }
    #[inline(always)]
    pub fn berryId_Col0(&self) -> u16 {
        ((self.bits_6 as u32) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col0(&mut self, v: u16) {
        self.bits_6 = (self.bits_6 & !0x3) | (v as u8 & 0x3);
    }
    #[inline(always)]
    pub fn berryId_Col1(&self) -> u16 {
        ((self.bits_6 as u32 >> 2) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col1(&mut self, v: u16) {
        self.bits_6 = (self.bits_6 & !(0x3 << 2)) | ((v as u8 & 0x3) << 2);
    }
    #[inline(always)]
    pub fn berryId_Col2(&self) -> u16 {
        ((self.bits_6 as u32 >> 4) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col2(&mut self, v: u16) {
        self.bits_6 = (self.bits_6 & !(0x3 << 4)) | ((v as u8 & 0x3) << 4);
    }
    #[inline(always)]
    pub fn berryId_Col3(&self) -> u16 {
        ((self.bits_6 as u32 >> 6) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col3(&mut self, v: u16) {
        self.bits_6 = (self.bits_6 & !(0x3 << 6)) | ((v as u8 & 0x3) << 6);
    }
    #[inline(always)]
    pub fn berryId_Col4(&self) -> u16 {
        ((self.bits_7 as u32) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col4(&mut self, v: u16) {
        self.bits_7 = (self.bits_7 & !0x3) | (v as u8 & 0x3);
    }
    #[inline(always)]
    pub fn berryId_Col5(&self) -> u16 {
        ((self.bits_7 as u32 >> 2) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col5(&mut self, v: u16) {
        self.bits_7 = (self.bits_7 & !(0x3 << 2)) | ((v as u8 & 0x3) << 2);
    }
    #[inline(always)]
    pub fn berryId_Col6(&self) -> u16 {
        ((self.bits_7 as u32 >> 4) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col6(&mut self, v: u16) {
        self.bits_7 = (self.bits_7 & !(0x3 << 4)) | ((v as u8 & 0x3) << 4);
    }
    #[inline(always)]
    pub fn berryId_Col7(&self) -> u16 {
        ((self.bits_7 as u32 >> 6) & 0x3) as u16
    }
    #[inline(always)]
    pub fn set_berryId_Col7(&mut self, v: u16) {
        self.bits_7 = (self.bits_7 & !(0x3 << 6)) | ((v as u8 & 0x3) << 6);
    }
    #[inline(always)]
    pub fn berryId_Col8(&self) -> u8 {
        ((self.bits_8 as u32) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_berryId_Col8(&mut self, v: u8) {
        self.bits_8 = (self.bits_8 & !0x3) | (v & 0x3);
    }
    #[inline(always)]
    pub fn berryId_Col9(&self) -> u8 {
        ((self.bits_8 as u32 >> 2) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_berryId_Col9(&mut self, v: u8) {
        self.bits_8 = (self.bits_8 & !(0x3 << 2)) | ((v & 0x3) << 2);
    }
    #[inline(always)]
    pub fn pickState_Player1(&self) -> u8 {
        ((self.bits_8 as u32 >> 4) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_pickState_Player1(&mut self, v: u8) {
        self.bits_8 = (self.bits_8 & !(0x3 << 4)) | ((v & 0x3) << 4);
    }
    #[inline(always)]
    pub fn pickState_Player2(&self) -> u8 {
        ((self.bits_8 as u32 >> 6) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_pickState_Player2(&mut self, v: u8) {
        self.bits_8 = (self.bits_8 & !(0x3 << 6)) | ((v & 0x3) << 6);
    }
    #[inline(always)]
    pub fn pickState_Player3(&self) -> u8 {
        ((self.bits_9 as u32) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_pickState_Player3(&mut self, v: u8) {
        self.bits_9 = (self.bits_9 & !0x3) | (v & 0x3);
    }
    #[inline(always)]
    pub fn pickState_Player4(&self) -> u8 {
        ((self.bits_9 as u32 >> 2) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_pickState_Player4(&mut self, v: u8) {
        self.bits_9 = (self.bits_9 & !(0x3 << 2)) | ((v & 0x3) << 2);
    }
    #[inline(always)]
    pub fn pickState_Player5(&self) -> u8 {
        ((self.bits_9 as u32 >> 4) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_pickState_Player5(&mut self, v: u8) {
        self.bits_9 = (self.bits_9 & !(0x3 << 4)) | ((v & 0x3) << 4);
    }
    #[inline(always)]
    pub fn ateBerry_Player1(&self) -> u8 {
        ((self.bits_9 as u32 >> 6) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ateBerry_Player1(&mut self, v: u8) {
        self.bits_9 = (self.bits_9 & !(0x1 << 6)) | ((v & 0x1) << 6);
    }
    #[inline(always)]
    pub fn ateBerry_Player2(&self) -> u8 {
        ((self.bits_9 as u32 >> 7) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ateBerry_Player2(&mut self, v: u8) {
        self.bits_9 = (self.bits_9 & !(0x1 << 7)) | ((v & 0x1) << 7);
    }
    #[inline(always)]
    pub fn ateBerry_Player3(&self) -> u8 {
        ((self.bits_10 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ateBerry_Player3(&mut self, v: u8) {
        self.bits_10 = (self.bits_10 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn ateBerry_Player4(&self) -> u8 {
        ((self.bits_10 as u32 >> 1) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ateBerry_Player4(&mut self, v: u8) {
        self.bits_10 = (self.bits_10 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn ateBerry_Player5(&self) -> u8 {
        ((self.bits_10 as u32 >> 2) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ateBerry_Player5(&mut self, v: u8) {
        self.bits_10 = (self.bits_10 & !(0x1 << 2)) | ((v & 0x1) << 2);
    }
    #[inline(always)]
    pub fn numGraySquares(&self) -> u8 {
        ((self.bits_10 as u32 >> 3) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_numGraySquares(&mut self, v: u8) {
        self.bits_10 = (self.bits_10 & !(0x1f << 3)) | ((v & 0x1f) << 3);
    }
    #[inline(always)]
    pub fn allReadyToEnd(&self) -> u8 {
        ((self.bits_11 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_allReadyToEnd(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn berriesFalling(&self) -> u8 {
        ((self.bits_11 as u32 >> 1) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_berriesFalling(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn missedBerry_Player1(&self) -> u8 {
        ((self.bits_11 as u32 >> 2) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_missedBerry_Player1(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 2)) | ((v & 0x1) << 2);
    }
    #[inline(always)]
    pub fn missedBerry_Player2(&self) -> u8 {
        ((self.bits_11 as u32 >> 3) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_missedBerry_Player2(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 3)) | ((v & 0x1) << 3);
    }
    #[inline(always)]
    pub fn missedBerry_Player3(&self) -> u8 {
        ((self.bits_11 as u32 >> 4) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_missedBerry_Player3(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 4)) | ((v & 0x1) << 4);
    }
    #[inline(always)]
    pub fn missedBerry_Player4(&self) -> u8 {
        ((self.bits_11 as u32 >> 5) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_missedBerry_Player4(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 5)) | ((v & 0x1) << 5);
    }
    #[inline(always)]
    pub fn missedBerry_Player5(&self) -> u8 {
        ((self.bits_11 as u32 >> 6) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_missedBerry_Player5(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x1 << 6)) | ((v & 0x1) << 6);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for GameStatePacket {}

unsafe impl Sync for GameStatePacket {}

/// `struct PickStatePacket`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PickStatePacket {
    pub id: u8,
    _pad0: [u8; 3],
    pub pickState: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PickStatePacket {}

unsafe impl Sync for PickStatePacket {}

/// `struct ReadyToEndPacket`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadyToEndPacket {
    pub id: u8,
    pub ready: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ReadyToEndPacket {}

unsafe impl Sync for ReadyToEndPacket {}

/// `struct WinCoords`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct WinCoords {
    pub left: u8,
    pub top: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WinCoords {}

unsafe impl Sync for WinCoords {}

/// `__typeof__(sGfxFuncs[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sGfxFuncs_0_t {
    pub id: u8,
    pub func: Option<fn()>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sGfxFuncs_0_t {}

unsafe impl Sync for sGfxFuncs_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<DodrioGame>() == 13104);
    assert!(offset_of!(DodrioGame, exitCallback) == 0);
    assert!(offset_of!(DodrioGame, taskId) == 4);
    assert!(offset_of!(DodrioGame, playersReceived) == 8);
    assert!(offset_of!(DodrioGame, startState) == 12);
    assert!(offset_of!(DodrioGame, state) == 16);
    assert!(offset_of!(DodrioGame, timer) == 20);
    assert!(offset_of!(DodrioGame, funcId) == 24);
    assert!(offset_of!(DodrioGame, prevFuncId) == 28);
    assert!(offset_of!(DodrioGame, isLeader) == 32);
    assert!(offset_of!(DodrioGame, numPlayers) == 36);
    assert!(offset_of!(DodrioGame, multiplayerId) == 40);
    assert!(offset_of!(DodrioGame, unused1) == 41);
    assert!(offset_of!(DodrioGame, countdownEndDelay) == 48);
    assert!(offset_of!(DodrioGame, posToPlayerId) == 52);
    assert!(offset_of!(DodrioGame, unused2) == 60);
    assert!(offset_of!(DodrioGame, numGraySquares) == 64);
    assert!(offset_of!(DodrioGame, berryColStart) == 68);
    assert!(offset_of!(DodrioGame, berryColEnd) == 72);
    assert!(offset_of!(DodrioGame, berryResults) == 74);
    assert!(offset_of!(DodrioGame, berriesEaten) == 134);
    assert!(offset_of!(DodrioGame, difficulty) == 144);
    assert!(offset_of!(DodrioGame, pickStateQueue) == 152);
    assert!(offset_of!(DodrioGame, eatTimer) == 156);
    assert!(offset_of!(DodrioGame, inputState) == 168);
    assert!(offset_of!(DodrioGame, inputDelay) == 176);
    assert!(offset_of!(DodrioGame, berryEatenBy) == 184);
    assert!(offset_of!(DodrioGame, berryState) == 196);
    assert!(offset_of!(DodrioGame, fallTimer) == 208);
    assert!(offset_of!(DodrioGame, newBerryTimer) == 220);
    assert!(offset_of!(DodrioGame, prevBerryIds) == 232);
    assert!(offset_of!(DodrioGame, playersAttemptingPick) == 244);
    assert!(offset_of!(DodrioGame, playAgainStates) == 268);
    assert!(offset_of!(DodrioGame, berriesPickedInRow) == 274);
    assert!(offset_of!(DodrioGame, maxBerriesPickedInRow) == 276);
    assert!(offset_of!(DodrioGame, startCountdown) == 280);
    assert!(offset_of!(DodrioGame, startGame) == 284);
    assert!(offset_of!(DodrioGame, berriesFalling) == 288);
    assert!(offset_of!(DodrioGame, clearRecvCmdTimer) == 292);
    assert!(offset_of!(DodrioGame, clearRecvCmds) == 296);
    assert!(offset_of!(DodrioGame, allReadyToEnd) == 300);
    assert!(offset_of!(DodrioGame, readyToEnd) == 304);
    assert!(offset_of!(DodrioGame, playingPickSound) == 324);
    assert!(offset_of!(DodrioGame, playingSquishSound) == 328);
    assert!(offset_of!(DodrioGame, endSoundState) == 340);
    assert!(offset_of!(DodrioGame, readyToStart) == 344);
    assert!(offset_of!(DodrioGame, gfx) == 352);
    assert!(offset_of!(DodrioGame, monInfo) == 12684);
    assert!(offset_of!(DodrioGame, players) == 12704);
    assert!(offset_of!(DodrioGame, player) == 13004);
    assert!(offset_of!(DodrioGame, scoreResults) == 13064);
    assert!(size_of::<StatusBar>() == 64);
    assert!(offset_of!(StatusBar, unused) == 0);
    assert!(offset_of!(StatusBar, entered) == 12);
    assert!(offset_of!(StatusBar, yChange) == 22);
    assert!(offset_of!(StatusBar, spriteIds) == 42);
    assert!(offset_of!(StatusBar, flashTimer) == 62);
    assert!(size_of::<DodrioGame_Gfx>() == 12332);
    assert!(offset_of!(DodrioGame_Gfx, tilemapBuffers) == 0);
    assert!(offset_of!(DodrioGame_Gfx, finished) == 12288);
    assert!(offset_of!(DodrioGame_Gfx, taskId) == 12292);
    assert!(offset_of!(DodrioGame_Gfx, windowIds) == 12296);
    assert!(offset_of!(DodrioGame_Gfx, state) == 12308);
    assert!(offset_of!(DodrioGame_Gfx, loadState) == 12312);
    assert!(offset_of!(DodrioGame_Gfx, timer) == 12316);
    assert!(offset_of!(DodrioGame_Gfx, cursorSelection) == 12320);
    assert!(offset_of!(DodrioGame_Gfx, playAgainState) == 12324);
    assert!(offset_of!(DodrioGame_Gfx, func) == 12328);
    assert!(size_of::<DodrioGame_Player>() == 60);
    assert!(offset_of!(DodrioGame_Player, name) == 0);
    assert!(offset_of!(DodrioGame_Player, receivedGameStatePacket) == 16);
    assert!(offset_of!(DodrioGame_Player, berries) == 20);
    assert!(offset_of!(DodrioGame_Player, comm) == 44);
    assert!(offset_of!(DodrioGame_Player, unused) == 56);
    assert!(size_of::<DodrioGame_MonInfo>() == 4);
    assert!(offset_of!(DodrioGame_MonInfo, isShiny) == 0);
    assert!(size_of::<DodrioGame_PlayerCommData>() == 12);
    assert!(offset_of!(DodrioGame_PlayerCommData, pickState) == 0);
    assert!(offset_of!(DodrioGame_PlayerCommData, ateBerry) == 4);
    assert!(offset_of!(DodrioGame_PlayerCommData, missedBerry) == 8);
    assert!(size_of::<DodrioGame_Berries>() == 24);
    assert!(offset_of!(DodrioGame_Berries, ids) == 0);
    assert!(offset_of!(DodrioGame_Berries, fallDist) == 11);
    assert!(size_of::<DodrioGame_ScoreResults>() == 8);
    assert!(offset_of!(DodrioGame_ScoreResults, ranking) == 0);
    assert!(offset_of!(DodrioGame_ScoreResults, score) == 4);
    assert!(size_of::<ReadyToStartPacket>() == 8);
    assert!(offset_of!(ReadyToStartPacket, id) == 0);
    assert!(offset_of!(ReadyToStartPacket, ready) == 4);
    assert!(size_of::<GameStatePacket>() == 12);
    assert!(offset_of!(GameStatePacket, id) == 0);
    assert!(offset_of!(GameStatePacket, bits_1) == 1);
    assert!(offset_of!(GameStatePacket, bits_2) == 2);
    assert!(offset_of!(GameStatePacket, bits_3) == 3);
    assert!(offset_of!(GameStatePacket, bits_4) == 4);
    assert!(offset_of!(GameStatePacket, bits_5) == 5);
    assert!(offset_of!(GameStatePacket, bits_6) == 6);
    assert!(offset_of!(GameStatePacket, bits_7) == 7);
    assert!(offset_of!(GameStatePacket, bits_8) == 8);
    assert!(offset_of!(GameStatePacket, bits_9) == 9);
    assert!(offset_of!(GameStatePacket, bits_10) == 10);
    assert!(offset_of!(GameStatePacket, bits_11) == 11);
    assert!(size_of::<PickStatePacket>() == 8);
    assert!(offset_of!(PickStatePacket, id) == 0);
    assert!(offset_of!(PickStatePacket, pickState) == 4);
    assert!(size_of::<ReadyToEndPacket>() == 8);
    assert!(offset_of!(ReadyToEndPacket, id) == 0);
    assert!(offset_of!(ReadyToEndPacket, ready) == 4);
    assert!(size_of::<WinCoords>() == 4);
    assert!(offset_of!(WinCoords, left) == 0);
    assert!(offset_of!(WinCoords, top) == 1);
    assert!(size_of::<sGfxFuncs_0_t>() == 8);
    assert!(offset_of!(sGfxFuncs_0_t, id) == 0);
    assert!(offset_of!(sGfxFuncs_0_t, func) == 4);
};

const BERRYSTATE_EATEN: u8 = 2;
const BERRYSTATE_NONE: u8 = 0;
const BERRYSTATE_PICKED: u8 = 1;
const BERRYSTATE_SQUISHED: u8 = 3;
const BERRY_BLUE: u8 = 0;
const BERRY_GOLD: u8 = 2;
const BERRY_GREEN: u8 = 1;
const BERRY_IN_ROW: i32 = 5;
const BERRY_MISSED: u8 = 3;
const BERRY_PRIZE: i32 = 4;
const BG_INTERFACE: u8 = 0;
const BG_SCENERY: u8 = 3;
const BG_TREE_LEFT: u8 = 1;
const BG_TREE_RIGHT: u8 = 2;
const COLORID_BLUE: u8 = 2;
const COLORID_GRAY: u8 = 0;
const COLORID_RED: i32 = 1;
const EAT_FALL_DIST: u8 = 7;
const FRAMES_PER_STATE: i32 = 13;
const FUNC_ASK_PLAY_AGAIN: u8 = 7;
const FUNC_COUNTDOWN: u8 = 2;
const FUNC_END_LINK: u8 = 8;
const FUNC_EXIT: u8 = 9;
const FUNC_INIT_COUNTDOWN: u8 = 1;
const FUNC_INIT_RESULTS: u8 = 5;
const FUNC_INTRO: u8 = 0;
const FUNC_PLAY_GAME: u8 = 4;
const FUNC_RESET_GAME: u8 = 10;
const FUNC_RESULTS: u8 = 6;
const FUNC_WAIT_END_GAME: u8 = 11;
const FUNC_WAIT_START: u8 = 3;
const GFXFUNC_ERASE_MSG: u8 = 6;
const GFXFUNC_IDLE: u8 = 9;
const GFXFUNC_MSG_COMM_STANDBY: u8 = 5;
const GFXFUNC_MSG_PLAYER_DROPPED: u8 = 7;
const GFXFUNC_MSG_PLAY_AGAIN: u8 = 3;
const GFXFUNC_MSG_SAVING: u8 = 4;
const GFXFUNC_SHOW_NAMES: u8 = 1;
const GFXFUNC_SHOW_RESULTS: u8 = 2;
const GFXFUNC_STOP: u8 = 8;
const GFXTAG_BERRIES: u16 = 2;
const GFXTAG_CLOUD: u16 = 5;
const GFXTAG_COUNTDOWN: u16 = 7;
const GFXTAG_DODRIO: u16 = 0;
const GFXTAG_STATUS: u16 = 1;
const INPUTSTATE_ATE_BERRY: u8 = 3;
const INPUTSTATE_BAD_MISS: u8 = 4;
const INPUTSTATE_NONE: u8 = 0;
const INPUTSTATE_PICKED: u8 = 2;
const INPUTSTATE_TRY_PICK: u8 = 1;
const MAX_BERRIES: u32 = 9999;
const MAX_FALL_DIST: u8 = 10;
const MAX_SCORE: u32 = 0xf4236;
const NO_PRIZE: u8 = 3;
const NUM_BERRY_COLUMNS: u8 = 11;
const NUM_BERRY_TYPES: u8 = 4;
const NUM_CLOUDS: u8 = 2;
const NUM_DIFFICULTIES: i32 = 7;
const NUM_RECORD_TYPES: i32 = 3;
const NUM_STATUS_SQUARES: u8 = 10;
const PACKET_GAME_STATE: u8 = 2;
const PACKET_PICK_STATE: u8 = 3;
const PACKET_READY_END: u8 = 4;
const PACKET_READY_START: u8 = 1;
const PALTAG_BERRIES: u16 = 3;
const PALTAG_CLOUD: u16 = 6;
const PALTAG_COUNTDOWN: u16 = 8;
const PALTAG_DODRIO_NORMAL: u16 = 0;
const PALTAG_DODRIO_SHINY: u16 = 1;
const PALTAG_STATUS: u16 = 2;
const PICK_DISABLED: u8 = 4;
const PICK_LEFT: u8 = 3;
const PICK_MIDDLE: u8 = 2;
const PICK_NONE: u8 = 0;
const PICK_RIGHT: u8 = 1;
const PLAYER_NONE: u8 = 255;
const PLAY_AGAIN_DROPPED: u8 = 5;
const PLAY_AGAIN_NO: u8 = 2;
const PLAY_AGAIN_NONE: u8 = 0;
const PLAY_AGAIN_YES: u8 = 1;
const PRIZE_FILLED_BAG: u8 = 1;
const PRIZE_NO_ROOM: u8 = 2;
const PRIZE_RECEIVED: u8 = 0;
const PRIZE_SCORE: u32 = 3000;
const STATUS_GRAY: u8 = 1;
const STATUS_RED: u8 = 2;
const STATUS_YELLOW: u8 = 0;
const WIN_PLAY_AGAIN: i32 = 0;
const WIN_YES_NO: i32 = 1;

static moveDelays_0: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::dodrio_berry_picking::moveDelays_0).cast());
static sActiveColumnMap: Table<CArray<CArray<CArray<u8, 11>, 5>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sActiveColumnMap).cast());
static sAnims_Berry: Table<CArray<crate::global::Rom<AnimCmd>, 9>> =
    Table((&raw const crate::data::dodrio_berry_picking::sAnims_Berry).cast());
static sAnims_Cloud: Table<CArray<crate::global::Rom<AnimCmd>, 1>> =
    Table((&raw const crate::data::dodrio_berry_picking::sAnims_Cloud).cast());
static sAnims_Dodrio: Table<CArray<crate::global::Rom<AnimCmd>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sAnims_Dodrio).cast());
static sAnims_StatusBar: Table<CArray<crate::global::Rom<AnimCmd>, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sAnims_StatusBar).cast());
static sBerries_Gfx: Table<CArray<u32, 109>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBerries_Gfx).cast());
static sBerries_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBerries_Pal).cast());
static sBerryFallDelays: Table<CArray<CArray<u8, 3>, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBerryFallDelays).cast());
static sBerryIconXCoords: Table<CArray<i16, 4>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBerryIconXCoords).cast());
static sBerryScoreMultipliers: Table<CArray<i16, 4>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBerryScoreMultipliers).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBgTemplates).cast());
static sBg_Gfx: Table<CArray<u32, 548>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBg_Gfx).cast());
static sBg_Pal: Table<CArray<u16, 32>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBg_Pal).cast());
static sBg_Tilemap: Table<CArray<u32, 155>> =
    Table((&raw const crate::data::dodrio_berry_picking::sBg_Tilemap).cast());
static sCloudStartCoords: Table<CArray<CArray<i16, 2>, 2>> =
    Table((&raw const crate::data::dodrio_berry_picking::sCloudStartCoords).cast());
static sCloud_Gfx: Table<CArray<u32, 82>> =
    Table((&raw const crate::data::dodrio_berry_picking::sCloud_Gfx).cast());
static sCloud_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::dodrio_berry_picking::sCloud_Pal).cast());
static sDebug_BerryResults: Table<CArray<CArray<u16, 4>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDebug_BerryResults).cast());
static sDebug_PlayerNames: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDebug_PlayerNames).cast());
static sDifficultyThresholds: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDifficultyThresholds).cast());
static sDodrioHeadToColumnMap: Table<CArray<CArray<CArray<u8, 3>, 5>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDodrioHeadToColumnMap).cast());
static sDodrioNeighborMap: Table<CArray<CArray<CArray<u8, 3>, 5>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDodrioNeighborMap).cast());
static sDodrioNormal_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDodrioNormal_Pal).cast());
static sDodrioShiny_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDodrioShiny_Pal).cast());
static sDodrio_Gfx: Table<CArray<u32, 1159>> =
    Table((&raw const crate::data::dodrio_berry_picking::sDodrio_Gfx).cast());
static sGfxFuncs: Table<CArray<sGfxFuncs_0_t, 10>> =
    Table((&raw const crate::data::dodrio_berry_picking::sGfxFuncs).cast());
static sLeaderFuncs: Table<CArray<Option<fn()>, 12>> =
    Table((&raw const crate::data::dodrio_berry_picking::sLeaderFuncs).cast());
static sMemberFuncs: Table<CArray<Option<fn()>, 12>> =
    Table((&raw const crate::data::dodrio_berry_picking::sMemberFuncs).cast());
static sNameWindowCoords: Table<CArray<crate::global::Link<WinCoords>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sNameWindowCoords).cast());
static sOamData_16x16_Priority0: Table<OamData> =
    Table((&raw const crate::data::dodrio_berry_picking::sOamData_16x16_Priority0).cast());
static sOamData_Berry: Table<OamData> =
    Table((&raw const crate::data::dodrio_berry_picking::sOamData_Berry).cast());
static sOamData_Cloud: Table<OamData> =
    Table((&raw const crate::data::dodrio_berry_picking::sOamData_Cloud).cast());
static sOamData_Dodrio: Table<OamData> =
    Table((&raw const crate::data::dodrio_berry_picking::sOamData_Dodrio).cast());
static sPlayerIdAtColumn: Table<CArray<CArray<u8, 11>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sPlayerIdAtColumn).cast());
static sPrizeBerryIds: Table<CArray<CArray<u8, 10>, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sPrizeBerryIds).cast());
static sRankingTexts: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sRankingTexts).cast());
static sRankingYCoords: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sRankingYCoords).cast());
static sRecordNumMaxDigits: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sRecordNumMaxDigits).cast());
static sRecordNumYCoords: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sRecordNumYCoords).cast());
static sRecordTextYCoords: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sRecordTextYCoords).cast());
static sRecordsTexts: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::dodrio_berry_picking::sRecordsTexts).cast());
static sResultsXCoords: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::dodrio_berry_picking::sResultsXCoords).cast());
static sResultsYCoords: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sResultsYCoords).cast());
static sStatus_Gfx: Table<CArray<u32, 37>> =
    Table((&raw const crate::data::dodrio_berry_picking::sStatus_Gfx).cast());
static sStatus_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::dodrio_berry_picking::sStatus_Pal).cast());
static sTextColorTable: Table<CArray<CArray<u8, 3>, 4>> =
    Table((&raw const crate::data::dodrio_berry_picking::sTextColorTable).cast());
static sTreeBorderLeft_Tilemap: Table<CArray<u32, 147>> =
    Table((&raw const crate::data::dodrio_berry_picking::sTreeBorderLeft_Tilemap).cast());
static sTreeBorderRight_Tilemap: Table<CArray<u32, 148>> =
    Table((&raw const crate::data::dodrio_berry_picking::sTreeBorderRight_Tilemap).cast());
static sTreeBorderXPos: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sTreeBorderXPos).cast());
static sTreeBorder_Gfx: Table<CArray<u32, 883>> =
    Table((&raw const crate::data::dodrio_berry_picking::sTreeBorder_Gfx).cast());
static sUnsharedColumns: Table<CArray<CArray<u8, 5>, 5>> =
    Table((&raw const crate::data::dodrio_berry_picking::sUnsharedColumns).cast());
static sWindowTemplate_CommStandby: Table<WindowTemplate> =
    Table((&raw const crate::data::dodrio_berry_picking::sWindowTemplate_CommStandby).cast());
static sWindowTemplate_DroppedOut: Table<WindowTemplate> =
    Table((&raw const crate::data::dodrio_berry_picking::sWindowTemplate_DroppedOut).cast());
static sWindowTemplate_Prize: Table<WindowTemplate> =
    Table((&raw const crate::data::dodrio_berry_picking::sWindowTemplate_Prize).cast());
static sWindowTemplates_PlayAgain: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::dodrio_berry_picking::sWindowTemplates_PlayAgain).cast());
static sWindowTemplates_Records: Table<WindowTemplate> =
    Table((&raw const crate::data::dodrio_berry_picking::sWindowTemplates_Records).cast());
static sWindowTemplates_Results: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::dodrio_berry_picking::sWindowTemplates_Results).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGame: crate::global::Slot<DodrioGame> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDodrioSpriteIds: crate::global::Global<CArray<crate::global::Link<u16>, 5>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCloudSpriteIds: crate::global::Global<CArray<crate::global::Link<u16>, 2>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBerrySpriteIds: crate::global::Global<CArray<crate::global::Link<u16>, 11>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBerryIconSpriteIds: crate::global::Global<CArray<crate::global::Link<u16>, 4>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStatusBar: crate::global::Slot<StatusBar> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGfx: crate::global::Slot<DodrioGame_Gfx> = crate::global::Slot::new();
pub(crate) static sExitingGame: crate::global::Global<u32> = crate::global::Global::new(0);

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
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}
/// `GetWindowFrameTilesPal` with this module's view of its types.
#[inline]
fn GetWindowFrameTilesPal(a0: u8) -> crate::global::Link<TilesPal> {
    // SAFETY: a table in ROM.
    crate::text_window::GetWindowFrameTilesPal(a0).link().cast()
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub fn StartDodrioBerryPicking(partyId: u16, exitCallback: Option<fn()>) {
    sExitingGame.set(FALSE as u32);
    if gReceivedRemoteLinkPlayers.get() != 0
        && !({
            sGame.alloc_zeroed(13104);
            sGame.ptr()
        })
        .is_null()
    {
        ResetTasksAndSprites();
        InitDodrioGame(sGame.r());
        crate::gl!((sGame.r()).exitCallback = exitCallback);
        crate::gl!((sGame.r()).multiplayerId = GetMultiplayerId());
        crate::gl!(
            (sGame.r()).player =
                crate::gl!((sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)])
        );
        InitMonInfo(
            crate::gl!(&(sGame.r()).monInfo[crate::gl!((sGame.r()).multiplayerId)]),
            crate::gl!(&gPlayerParty[partyId]),
        );
        CreateTask(Some(Task_StartDodrioGame), 1);
        SetMainCallback2(Some(CB2_DodrioGame));
        SetRandomPrize();
        GetActiveBerryColumns(
            crate::gl!((sGame.r()).numPlayers),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).berryColStart)),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).berryColEnd)),
        );
        StopMapMusic();
        PlayNewMapMusic(MUS_RG_BERRY_PICK);
    } else {
        SetMainCallback2(exitCallback);
    }
}
fn ResetTasksAndSprites() {
    ResetTasks();
    ResetSpriteData();
    FreeAllSpritePalettes();
}
fn InitDodrioGame(game: &crate::global::Global<DodrioGame>) {
    crate::gl!(game.startState = 0);
    crate::gl!(game.state = 0);
    crate::gl!(game.timer = 0);
    crate::gl!(game.funcId = FUNC_INTRO);
    crate::gl!(game.prevFuncId = FUNC_INTRO);
    crate::gl!(game.startGame = FALSE as u32);
    crate::gl!(game.berriesFalling = FALSE as u32);
    crate::gl!(game.countdownEndDelay = 0);
    crate::gl!(game.numGraySquares = 0);
    crate::gl!(game.unused2 = 0);
    crate::gl!(game.allReadyToEnd = FALSE as u32);
    for i in 0..4u8 {
        crate::gl!(game.pickStateQueue[i] = PICK_NONE);
    }
    let mut i: u8 = 0;
    while i < MAX_RFU_PLAYERS as u8 {
        crate::gl!(game.inputState[i] = INPUTSTATE_NONE);
        crate::gl!(game.inputDelay[i] = 0);
        crate::gl!(game.berryResults[i][0] = 0);
        crate::gl!(game.berryResults[i][1] = 0);
        crate::gl!(game.berryResults[i][2] = 0);
        crate::gl!(game.berryResults[i][3] = 0);
        crate::gl!(game.berryResults[i][5] = 0);
        crate::gl!(game.playAgainStates[i] = PLAY_AGAIN_NONE);
        crate::gl!(game.readyToEnd[i] = FALSE as u32);
        i += 1;
    }
    for i in 0..NUM_BERRY_COLUMNS {
        crate::gl!(game.fallTimer[i] = 0);
        crate::gl!(game.newBerryTimer[i] = 0);
        crate::gl!(game.berryState[i] = BERRYSTATE_NONE);
        crate::gl!(game.playersAttemptingPick[i][0] = PLAYER_NONE);
        crate::gl!(game.playersAttemptingPick[i][1] = PLAYER_NONE);
    }
    crate::gl!(
        game.isLeader = (if GetMultiplayerId() == 0 {
            TRUE as i32
        } else {
            0
        }) as u8
    );
    crate::gl!(game.numPlayers = GetLinkPlayerCount());
    crate::gl!(game.posToPlayerId[0] = GetMultiplayerId());
    i = 1;
    while i < crate::gl!(game.numPlayers) {
        crate::gl!(game.posToPlayerId[i] = crate::gl!(game.posToPlayerId[i as i32 - 1]) + 1);
        if crate::gl!(game.posToPlayerId[i]) as i32 > crate::gl!(game.numPlayers) as i32 - 1 {
            crate::gl!(
                game.posToPlayerId[i] = rem_i32(
                    crate::gl!(game.posToPlayerId[i]) as i32,
                    crate::gl!(game.numPlayers) as i32
                ) as u8
            );
        }
        i += 1;
    }
}
pub(crate) fn Task_StartDodrioGame(taskId: u8) {
    let mut numPlayers: u8 = 0;
    match crate::gl!((sGame.r()).startState) {
        0 => {
            SetVBlankCallback(None);
            CreateTask_(Some(Task_CommunicateMonInfo), 4);
            crate::gl!((sGame.r()).startState += 1);
        }
        1 => {
            if FuncIsActiveTask(Some(Task_CommunicateMonInfo)) == 0 {
                InitGameGfx(crate::gl!(&(sGame.r()).gfx));
                crate::gl!((sGame.r()).startState += 1);
            }
        }
        2 => {
            if IsGfxFuncActive() == 0 {
                Rfu_SetLinkStandbyCallback();
                crate::gl!((sGame.r()).startState += 1);
            }
        }
        3 => {
            if IsLinkTaskFinished() != 0 {
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    LoadWirelessStatusIndicatorSpriteGfx();
                    CreateWirelessStatusIndicatorSprite(0, 0);
                }
                crate::gl!((sGame.r()).startState += 1);
            }
        }
        4 => {
            numPlayers = crate::gl!((sGame.r()).numPlayers);
            LoadDodrioGfx();
            for i in 0..numPlayers {
                CreateDodrioSprite(
                    crate::gl!(&(sGame.r()).monInfo[crate::gl!((sGame.r()).posToPlayerId[i])]),
                    i,
                    crate::gl!((sGame.r()).posToPlayerId[i]),
                    crate::gl!((sGame.r()).numPlayers),
                );
            }
            SetAllDodrioInvisibility(FALSE, crate::gl!((sGame.r()).numPlayers));
            crate::gl!((sGame.r()).startState += 1);
        }
        5 => {
            LoadBerryGfx();
            CreateBerrySprites();
            CreateCloudSprites();
            CreateStatusBarSprites();
            crate::gl!((sGame.r()).startState += 1);
        }
        6 => {
            BlendPalettes(PALETTES_ALL, 0x10, 0x00);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            SetVBlankCallback(Some(VBlankCB_DodrioGame));
            crate::gl!((sGame.r()).startState += 1);
        }
        7 => {
            UpdatePaletteFade();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sGame.r()).startState += 1);
            }
        }
        _ => {
            DestroyTask(taskId);
            CreateDodrioGameTask(Some(Task_NewGameIntro));
        }
    }
}
pub(crate) fn Task_DodrioGame_Leader(taskId: u8) {
    RecvLinkData_Leader();
    sLeaderFuncs[crate::gl!((sGame.r()).funcId)].unwrap_or_else(|| crate::c::missing())();
    if sExitingGame.get() == 0 {
        UpdateGame_Leader();
    }
    SendLinkData_Leader();
}
pub(crate) fn Task_DodrioGame_Member(taskId: u8) {
    RecvLinkData_Member();
    sMemberFuncs[crate::gl!((sGame.r()).funcId)].unwrap_or_else(|| crate::c::missing())();
    if sExitingGame.get() == 0 {
        UpdateGame_Member();
    }
    SendLinkData_Member();
}
pub(crate) fn DoGameIntro() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            StartDodrioIntroAnim(1);
            SetGfxFuncById(GFXFUNC_SHOW_NAMES);
            crate::gl!((sGame.r()).state += 1);
        }
        1 if IsGfxFuncActive() == 0 => {
            SetGameFunc(FUNC_INIT_COUNTDOWN);
        }
        _ => {}
    }
}
pub(crate) fn InitCountdown() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            InitFirstWaveOfBerries();
            crate::gl!((sGame.r()).state += 1);
        }
        _ => {
            crate::gl!((sGame.r()).startCountdown = TRUE as u32);
            SetGameFunc(FUNC_COUNTDOWN);
        }
    }
}
pub(crate) fn DoCountdown() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            StartMinigameCountdown(GFXTAG_COUNTDOWN, PALTAG_COUNTDOWN, 120, 80, 0);
            crate::gl!((sGame.r()).state += 1);
        }
        1 => {
            Rfu_SetLinkStandbyCallback();
            crate::gl!((sGame.r()).state += 1);
        }
        2 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sGame.r()).state += 1);
                crate::gl!((sGame.r()).countdownEndDelay = 0);
            }
        }
        3 => {
            if IsMinigameCountdownRunning() == 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        4 => {
            if ({
                crate::gl!((sGame.r()).countdownEndDelay += 1);
                crate::gl!((sGame.r()).countdownEndDelay)
            }) > 5
            {
                Rfu_SetLinkStandbyCallback();
                crate::gl!((sGame.r()).state += 1);
            }
        }
        5 if IsLinkTaskFinished() != 0 => {
            SetGameFunc(FUNC_WAIT_START);
        }
        _ => {}
    }
}
pub(crate) fn WaitGameStart() {
    if crate::gl!((sGame.r()).state) == 0 && crate::gl!((sGame.r()).startGame) != 0 {
        SetGameFunc(FUNC_PLAY_GAME);
    }
}
pub(crate) fn PlayGame_Leader() {
    if crate::gl!((sGame.r()).state) == 0 {
        if crate::gl!((sGame.r()).numGraySquares) < NUM_STATUS_SQUARES {
            if crate::gl!((sGame.r()).inputState[0]) == INPUTSTATE_NONE {
                if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
                    if crate::gl!((sGame.r()).players[0].comm.pickState) == PICK_NONE {
                        crate::gl!((sGame.r()).players[0].comm.ateBerry = 0);
                        crate::gl!(
                            (sGame.r()).players[0].comm.pickState =
                                UpdatePickStateQueue(PICK_MIDDLE)
                        );
                    }
                } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
                    if crate::gl!((sGame.r()).players[0].comm.pickState) == PICK_NONE {
                        crate::gl!((sGame.r()).players[0].comm.ateBerry = 0);
                        crate::gl!(
                            (sGame.r()).players[0].comm.pickState =
                                UpdatePickStateQueue(PICK_RIGHT)
                        );
                    }
                } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
                    if crate::gl!((sGame.r()).players[0].comm.pickState) == PICK_NONE {
                        crate::gl!((sGame.r()).players[0].comm.ateBerry = 0);
                        crate::gl!(
                            (sGame.r()).players[0].comm.pickState = UpdatePickStateQueue(PICK_LEFT)
                        );
                    }
                } else {
                    crate::gl!(
                        (sGame.r()).players[0].comm.pickState = UpdatePickStateQueue(PICK_NONE)
                    );
                }
            }
        } else {
            SetGameFunc(FUNC_WAIT_END_GAME);
        }
        UpdateFallingBerries();
        HandleSound_Leader();
    }
}
pub(crate) fn PlayGame_Member() {
    if crate::gl!((sGame.r()).numGraySquares) < NUM_STATUS_SQUARES {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            if crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState
            ) == PICK_NONE
            {
                crate::gl!((sGame.r()).player.comm.pickState = PICK_MIDDLE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
            if crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState
            ) == PICK_NONE
            {
                crate::gl!((sGame.r()).player.comm.pickState = PICK_RIGHT);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
            if crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState
            ) == PICK_NONE
            {
                crate::gl!((sGame.r()).player.comm.pickState = PICK_LEFT);
            }
        } else {
            crate::gl!((sGame.r()).player.comm.pickState = PICK_NONE);
        }
    } else {
        SetGameFunc(FUNC_WAIT_END_GAME);
    }
    HandleSound_Member();
}
pub(crate) fn WaitEndGame_Leader() {
    let mut i: u8 = 0;
    UpdateFallingBerries();
    HandleSound_Leader();
    if ReadyToEndGame_Leader() == TRUE as u32 {
        SetMaxBerriesPickedInRow();
        SetGameFunc(FUNC_INIT_RESULTS);
    } else {
        crate::gl!((sGame.r()).allReadyToEnd = TRUE as u32);
        i = 1;
        while i < crate::gl!((sGame.r()).numPlayers) {
            if crate::gl!((sGame.r()).readyToEnd[i]) != TRUE as u32 {
                crate::gl!((sGame.r()).allReadyToEnd = FALSE as u32);
                break;
            }
            i += 1;
        }
    }
}
pub(crate) fn WaitEndGame_Member() {
    HandleSound_Member();
    if ReadyToEndGame_Member() == TRUE as u32 {
        SetGameFunc(FUNC_INIT_RESULTS);
    }
}
fn AllLinkBlocksReceived() -> u32 {
    let recvStatus: u8 = GetBlockReceivedStatus();
    let playerFlags: u8 = GetLinkPlayerCountAsBitFlags();
    if recvStatus == playerFlags {
        ResetBlockReceivedFlags();
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn InitResults_Leader() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            if SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&(sGame.r()).berryResults[0])).cast(),
                60,
            ) != 0
            {
                crate::gl!((sGame.r()).playersReceived = 0);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        1 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            if AllLinkBlocksReceived() != 0 {
                crate::gl!((sGame.r()).playersReceived = crate::gl!((sGame.r()).numPlayers));
            }
            if crate::gl!((sGame.r()).playersReceived) >= crate::gl!((sGame.r()).numPlayers) {
                crate::gl!((sGame.r()).timer += 1);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {
            if WaitFanfare(TRUE) != 0 {
                SetGameFunc(FUNC_RESULTS);
                FadeOutAndPlayNewMapMusic(MUS_RG_VICTORY_WILD, 4);
            }
        }
    }
}
pub(crate) fn InitResults_Member() {
    let mut i: u8 = 0;
    match crate::gl!((sGame.r()).state) {
        0 => {
            if SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(
                    &(sGame.r()).berryResults[crate::gl!((sGame.r()).timer)][0]
                ))
                .cast(),
                60,
            ) != 0
            {
                crate::gl!((sGame.r()).playersReceived = 0);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        1 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            if AllLinkBlocksReceived() != 0 {
                i = 0;
                while i < crate::gl!((sGame.r()).numPlayers) {
                    crate::c::copy(
                        crate::global::Loan::to(crate::gl!(&(sGame.r()).berryResults[0]))
                            .cast::<u8>(),
                        crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[0])).cast::<u8>(),
                        60,
                    );
                    crate::gl!((sGame.r()).playersReceived = crate::gl!((sGame.r()).numPlayers));
                    i += 1;
                }
            }
            if crate::gl!((sGame.r()).playersReceived) >= crate::gl!((sGame.r()).numPlayers) {
                crate::gl!((sGame.r()).timer += 1);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {
            if WaitFanfare(TRUE) != 0 {
                crate::gl!(
                    (sGame.r()).maxBerriesPickedInRow = crate::gl!(
                        (sGame.r()).berryResults[crate::gl!((sGame.r()).multiplayerId)][5]
                    )
                );
                SetGameFunc(FUNC_RESULTS);
                FadeOutAndPlayNewMapMusic(MUS_RG_VICTORY_WILD, 4);
            }
        }
    }
}
pub(crate) fn DoResults() {
    let mut playAgainState: u8 = PLAY_AGAIN_YES;
    let mut i: u8 = 0;
    match crate::gl!((sGame.r()).state) {
        0 => {
            TryUpdateRecords();
            SetStatusBarInvisibility(TRUE);
            ResetCloudPos();
            SetCloudInvisibility(TRUE);
            SetGfxFuncById(GFXFUNC_SHOW_RESULTS);
            crate::gl!((sGame.r()).state += 1);
        }
        1 => {
            if IsGfxFuncActive() == 0 {
                SetGfxFuncById(GFXFUNC_MSG_COMM_STANDBY);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            playAgainState = GetPlayAgainState();
            if SendBlock(
                0,
                {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new((&raw mut playAgainState as *mut c_void).cast())
                    }
                },
                1,
            ) != 0
            {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        3 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sGame.r()).state += 1);
                crate::gl!((sGame.r()).playersReceived = 0);
            }
        }
        4 => {
            if AllLinkBlocksReceived() != 0 {
                i = 0;
                while i < crate::gl!((sGame.r()).numPlayers) {
                    crate::gl!(
                        (sGame.r()).playAgainStates[i] =
                            crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[i][0]))
                                .cast::<u8>()
                                .read()
                    );
                    crate::gl!((sGame.r()).playersReceived = crate::gl!((sGame.r()).numPlayers));
                    i += 1;
                }
            }
            if crate::gl!((sGame.r()).playersReceived) >= crate::gl!((sGame.r()).numPlayers)
                && ({
                    crate::gl!((sGame.r()).timer += 1);
                    crate::gl!((sGame.r()).timer)
                }) >= 120
            {
                SetGfxFuncById(GFXFUNC_ERASE_MSG);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {
            if IsGfxFuncActive() == 0 {
                SetGameFunc(FUNC_ASK_PLAY_AGAIN);
            }
        }
    }
}
pub(crate) fn AskPlayAgain() {
    let mut playAgainState: u8 = 0;
    let mut i: u8 = 0;
    match crate::gl!((sGame.r()).state) {
        0 => {
            if GetHighestScore() >= PRIZE_SCORE {
                SetGfxFuncById(GFXFUNC_MSG_SAVING);
            }
            crate::gl!((sGame.r()).state += 1);
        }
        1 => {
            if IsGfxFuncActive() == 0 {
                SetGfxFuncById(GFXFUNC_MSG_PLAY_AGAIN);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            ResetBerryAndStatusBarSprites();
            ResetForPlayAgainPrompt();
            crate::gl!((sGame.r()).state += 1);
        }
        3 => {
            if ({
                playAgainState = GetPlayAgainState();
                playAgainState
            }) != PLAY_AGAIN_NONE
            {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        4 => {
            if IsGfxFuncActive() == 0 {
                SetGfxFuncById(GFXFUNC_MSG_COMM_STANDBY);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        5 => {
            playAgainState = GetPlayAgainState();
            if SendBlock(
                0,
                {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new((&raw mut playAgainState as *mut c_void).cast())
                    }
                },
                1,
            ) != 0
            {
                crate::gl!((sGame.r()).playersReceived = 0);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        6 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        7 => {
            if AllLinkBlocksReceived() != 0 {
                i = 0;
                while i < crate::gl!((sGame.r()).numPlayers) {
                    crate::gl!(
                        (sGame.r()).playAgainStates[i] =
                            crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[i][0]))
                                .cast::<u8>()
                                .read()
                    );
                    crate::gl!((sGame.r()).playersReceived = crate::gl!((sGame.r()).numPlayers));
                    i += 1;
                }
            }
            if crate::gl!((sGame.r()).playersReceived) >= crate::gl!((sGame.r()).numPlayers) {
                if ({
                    crate::gl!((sGame.r()).timer += 1);
                    crate::gl!((sGame.r()).timer)
                }) >= 120
                {
                    ResetPickState();
                    SetGfxFuncById(GFXFUNC_ERASE_MSG);
                    crate::gl!((sGame.r()).state += 1);
                }
            } else {
                HandleWaitPlayAgainInput();
            }
        }
        _ => {
            if IsGfxFuncActive() == 0 {
                i = 0;
                while i < crate::gl!((sGame.r()).numPlayers) {
                    if crate::gl!((sGame.r()).playAgainStates[i]) == PLAY_AGAIN_NO {
                        SetGameFunc(FUNC_END_LINK);
                        return;
                    }
                    i += 1;
                }
                SetGameFunc(FUNC_RESET_GAME);
            }
        }
    }
}
pub(crate) fn EndLink() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            SetCloseLinkCallback();
            SetGfxFuncById(GFXFUNC_MSG_PLAYER_DROPPED);
            crate::gl!((sGame.r()).state += 1);
        }
        1 => {
            if IsGfxFuncActive() == 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            if GetPlayAgainState() == PLAY_AGAIN_DROPPED {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                SetGameFunc(FUNC_EXIT);
            }
        }
    }
}
pub(crate) fn ExitGame() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sGame.r()).state += 1);
        }
        1 => {
            UpdatePaletteFade();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            FreeBerrySprites();
            FreeStatusBar();
            FreeDodrioSprites(crate::gl!((sGame.r()).numPlayers));
            FreeCloudSprites();
            sExitingGame.set(TRUE as u32);
            SetGfxFuncById(GFXFUNC_STOP);
            crate::gl!((sGame.r()).state += 1);
        }
        _ => {
            if IsGfxFuncActive() == 0 {
                SetMainCallback2(crate::gl!((sGame.r()).exitCallback));
                DestroyTask(crate::gl!((sGame.r()).taskId));
                Free(sGame.link().cast());
                FreeAllWindowBuffers();
            }
        }
    }
}
pub(crate) fn ResetGame() {
    match crate::gl!((sGame.r()).state) {
        0 => {
            SetGfxFuncById(GFXFUNC_IDLE);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sGame.r()).state += 1);
        }
        1 => {
            UpdatePaletteFade();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        2 => {
            ChangeBgX(0, 0, BG_COORD_SET);
            ChangeBgY(0, 0, BG_COORD_SET);
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            crate::gl!((sGame.r()).state += 1);
        }
        3 => {
            StopMapMusic();
            crate::gl!((sGame.r()).state += 1);
        }
        4 => {
            PlayNewMapMusic(MUS_RG_BERRY_PICK);
            StartCloudMovement();
            crate::gl!((sGame.r()).state += 1);
        }
        5 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!((sGame.r()).state += 1);
        }
        6 => {
            UpdatePaletteFade();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {
            DestroyTask(crate::gl!((sGame.r()).taskId));
            CreateDodrioGameTask(Some(Task_NewGameIntro));
            ResetGfxState();
            InitDodrioGame(sGame.r());
            if gReceivedRemoteLinkPlayers.get() == 0 {
                crate::gl!((sGame.r()).numPlayers = 1);
            }
            SetRandomPrize();
            SetCloudInvisibility(FALSE);
        }
    }
}
pub(crate) fn Task_NewGameIntro(taskId: u8) {
    match crate::gl!((sGame.r()).state) {
        0 => {
            if SlideTreeBordersOut() == TRUE as u32 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        1 => {
            InitStatusBarPos();
            crate::gl!((sGame.r()).state += 1);
        }
        2 => {
            if DoStatusBarIntro() == TRUE as u32 {
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {
            if crate::gl!((sGame.r()).isLeader) != 0 {
                CreateDodrioGameTask(Some(Task_DodrioGame_Leader));
            } else {
                CreateDodrioGameTask(Some(Task_DodrioGame_Member));
            }
            DestroyTask(taskId);
        }
    }
}
pub(crate) fn Task_CommunicateMonInfo(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut i: u8 = 0;
    match *data {
        0 => {
            if SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(
                    &(sGame.r()).monInfo[crate::gl!((sGame.r()).multiplayerId)].isShiny
                ))
                .cast(),
                1,
            ) != 0
            {
                crate::gl!((sGame.r()).playersReceived = 0);
                *data += 1;
            }
        }
        1 => {
            if IsLinkTaskFinished() != 0 {
                *data += 1;
            }
        }
        2 => {
            if AllLinkBlocksReceived() != 0 {
                i = 0;
                while i < crate::gl!((sGame.r()).numPlayers) {
                    *crate::global::Loan::to(crate::gl!(&(sGame.r()).monInfo[i])).cast::<u8>() =
                        *crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[i][0])).cast::<u8>();
                    crate::gl!((sGame.r()).playersReceived = crate::gl!((sGame.r()).numPlayers));
                    i += 1;
                }
            }
            if crate::gl!((sGame.r()).playersReceived) >= crate::gl!((sGame.r()).numPlayers) {
                DestroyTask(taskId);
                SetGfxFuncById(GFXFUNC_ERASE_MSG);
                crate::gl!((sGame.r()).state += 1);
            }
        }
        _ => {}
    }
}
fn RecvLinkData_Gameplay() {
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    crate::gl!(
        (sGame.r()).players[0].receivedGameStatePacket = RecvPacket_GameState(
            0,
            crate::gl!(&(sGame.r()).players[0]),
            crate::gl!(&(sGame.r()).players[0].comm),
            crate::gl!(&(sGame.r()).players[1].comm),
            crate::gl!(&(sGame.r()).players[2].comm),
            crate::gl!(&(sGame.r()).players[3].comm),
            crate::gl!(&(sGame.r()).players[4].comm),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).numGraySquares)),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).berriesFalling)),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).allReadyToEnd)),
        )
    );
    crate::gl!((sGame.r()).clearRecvCmds = TRUE);
    let mut i: u8 = 1;
    while i < numPlayers {
        if crate::gl!((sGame.r()).inputState[i]) == INPUTSTATE_NONE
            && RecvPacket_PickState(
                i as u32,
                crate::global::Loan::to(crate::gl!(&(sGame.r()).players[i].comm.pickState)),
            ) == 0
        {
            crate::gl!((sGame.r()).players[i].comm.pickState = PICK_NONE);
            crate::gl!((sGame.r()).clearRecvCmds = FALSE);
        }
        i += 1;
    }
    if ({
        crate::gl!((sGame.r()).clearRecvCmdTimer += 1);
        crate::gl!((sGame.r()).clearRecvCmdTimer)
    }) >= 60
    {
        if crate::gl!((sGame.r()).clearRecvCmds) != 0 {
            ClearRecvCommands();
            crate::gl!((sGame.r()).clearRecvCmdTimer = 0);
        } else if crate::gl!((sGame.r()).clearRecvCmdTimer) > 70 {
            ClearRecvCommands();
            crate::gl!((sGame.r()).clearRecvCmdTimer = 0);
        }
    }
    for i in 0..numPlayers {
        if crate::gl!((sGame.r()).players[i].comm.pickState) != PICK_NONE
            && crate::gl!((sGame.r()).inputState[i]) == INPUTSTATE_NONE
        {
            crate::gl!((sGame.r()).inputState[i] = INPUTSTATE_TRY_PICK);
        }
        match crate::gl!((sGame.r()).inputState[i]) {
            INPUTSTATE_TRY_PICK | INPUTSTATE_PICKED | INPUTSTATE_ATE_BERRY => {
                if ({
                    crate::gl!((sGame.r()).inputDelay[i] += 1);
                    crate::gl!((sGame.r()).inputDelay[i])
                }) >= 6
                {
                    crate::gl!((sGame.r()).inputDelay[i] = 0);
                    crate::gl!((sGame.r()).inputState[i] = INPUTSTATE_NONE);
                    crate::gl!((sGame.r()).players[i].comm.pickState = PICK_NONE);
                    crate::gl!((sGame.r()).players[i].comm.ateBerry = FALSE);
                    crate::gl!((sGame.r()).players[i].comm.missedBerry = FALSE);
                }
            }
            INPUTSTATE_BAD_MISS
                if ({
                    crate::gl!((sGame.r()).inputDelay[i] += 1);
                    crate::gl!((sGame.r()).inputDelay[i])
                }) >= 40 =>
            {
                crate::gl!((sGame.r()).inputDelay[i] = 0);
                crate::gl!((sGame.r()).inputState[i] = INPUTSTATE_NONE);
                crate::gl!((sGame.r()).players[i].comm.pickState = PICK_NONE);
                crate::gl!((sGame.r()).players[i].comm.ateBerry = FALSE);
                crate::gl!((sGame.r()).players[i].comm.missedBerry = FALSE);
            }
            _ => {}
        }
    }
}
fn RecvLinkData_ReadyToEnd() {
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    crate::gl!(
        (sGame.r()).players[0].receivedGameStatePacket = RecvPacket_GameState(
            0,
            crate::gl!(&(sGame.r()).players[0]),
            crate::gl!(&(sGame.r()).players[0].comm),
            crate::gl!(&(sGame.r()).players[1].comm),
            crate::gl!(&(sGame.r()).players[2].comm),
            crate::gl!(&(sGame.r()).players[3].comm),
            crate::gl!(&(sGame.r()).players[4].comm),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).numGraySquares)),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).berriesFalling)),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).allReadyToEnd)),
        )
    );
    crate::gl!((sGame.r()).clearRecvCmds = TRUE);
    for i in 1..numPlayers {
        if RecvPacket_ReadyToEnd(i as u32) != 0 {
            crate::gl!((sGame.r()).readyToEnd[i] = TRUE as u32);
            crate::gl!((sGame.r()).clearRecvCmds = FALSE);
        }
    }
    if ({
        crate::gl!((sGame.r()).clearRecvCmdTimer += 1);
        crate::gl!((sGame.r()).clearRecvCmdTimer)
    }) >= 60
    {
        if crate::gl!((sGame.r()).clearRecvCmds) != 0 {
            ClearRecvCommands();
            crate::gl!((sGame.r()).clearRecvCmdTimer = 0);
        } else if crate::gl!((sGame.r()).clearRecvCmdTimer) > 70 {
            ClearRecvCommands();
            crate::gl!((sGame.r()).clearRecvCmdTimer = 0);
        }
    }
}
pub(crate) fn RecvLinkData_Leader() {
    match crate::gl!((sGame.r()).funcId) {
        FUNC_WAIT_START => {
            if AllPlayersReadyToStart() == TRUE as u32 {
                ResetReadyToStart();
                crate::gl!((sGame.r()).startGame = TRUE as u32);
            }
        }
        FUNC_PLAY_GAME => {
            RecvLinkData_Gameplay();
        }
        FUNC_WAIT_END_GAME => {
            RecvLinkData_ReadyToEnd();
        }
        _ => {}
    }
}
pub(crate) fn SendLinkData_Leader() {
    match crate::gl!((sGame.r()).funcId) {
        FUNC_PLAY_GAME => {
            SendPacket_GameState(
                crate::gl!(&(sGame.r()).player),
                crate::gl!(&(sGame.r()).players[0].comm),
                crate::gl!(&(sGame.r()).players[1].comm),
                crate::gl!(&(sGame.r()).players[2].comm),
                crate::gl!(&(sGame.r()).players[3].comm),
                crate::gl!(&(sGame.r()).players[4].comm),
                crate::gl!((sGame.r()).numGraySquares),
                crate::gl!((sGame.r()).berriesFalling),
                crate::gl!((sGame.r()).allReadyToEnd),
            );
        }
        FUNC_WAIT_END_GAME => {
            SendPacket_GameState(
                crate::gl!(&(sGame.r()).player),
                crate::gl!(&(sGame.r()).players[0].comm),
                crate::gl!(&(sGame.r()).players[1].comm),
                crate::gl!(&(sGame.r()).players[2].comm),
                crate::gl!(&(sGame.r()).players[3].comm),
                crate::gl!(&(sGame.r()).players[4].comm),
                crate::gl!((sGame.r()).numGraySquares),
                crate::gl!((sGame.r()).berriesFalling),
                crate::gl!((sGame.r()).allReadyToEnd),
            );
        }
        _ => {}
    }
}
pub(crate) fn RecvLinkData_Member() {
    match crate::gl!((sGame.r()).funcId) {
        FUNC_PLAY_GAME => {
            RecvPacket_GameState(
                crate::gl!((sGame.r()).multiplayerId) as u32,
                crate::gl!(&(sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]),
                crate::gl!(&(sGame.r()).players[0].comm),
                crate::gl!(&(sGame.r()).players[1].comm),
                crate::gl!(&(sGame.r()).players[2].comm),
                crate::gl!(&(sGame.r()).players[3].comm),
                crate::gl!(&(sGame.r()).players[4].comm),
                crate::global::Loan::to(crate::gl!(&(sGame.r()).numGraySquares)),
                crate::global::Loan::to(crate::gl!(&(sGame.r()).berriesFalling)),
                crate::global::Loan::to(crate::gl!(&(sGame.r()).allReadyToEnd)),
            );
        }
        FUNC_WAIT_END_GAME => {
            RecvPacket_GameState(
                crate::gl!((sGame.r()).multiplayerId) as u32,
                crate::gl!(&(sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]),
                crate::gl!(&(sGame.r()).players[0].comm),
                crate::gl!(&(sGame.r()).players[1].comm),
                crate::gl!(&(sGame.r()).players[2].comm),
                crate::gl!(&(sGame.r()).players[3].comm),
                crate::gl!(&(sGame.r()).players[4].comm),
                crate::global::Loan::to(crate::gl!(&(sGame.r()).numGraySquares)),
                crate::global::Loan::to(crate::gl!(&(sGame.r()).berriesFalling)),
                crate::global::Loan::to(crate::gl!(&(sGame.r()).allReadyToEnd)),
            );
        }
        _ => {}
    }
}
pub(crate) fn SendLinkData_Member() {
    match crate::gl!((sGame.r()).funcId) {
        FUNC_WAIT_START => {
            SendPacket_ReadyToStart(TRUE as u32);
            crate::gl!((sGame.r()).startGame = TRUE as u32);
        }
        FUNC_PLAY_GAME => {
            if crate::gl!((sGame.r()).player.comm.pickState) != PICK_NONE {
                SendPacket_PickState(crate::gl!((sGame.r()).player.comm.pickState));
            }
        }
        FUNC_WAIT_END_GAME
            if crate::gl!((sGame.r()).berriesFalling) == 0
                && crate::gl!((sGame.r()).allReadyToEnd) == 0 =>
        {
            SendPacket_ReadyToEnd(TRUE as u32);
        }
        _ => {}
    }
}
fn HandleSound_Leader() {
    if crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .pickState
    ) == PICK_NONE
    {
        if IsSEPlaying() == 0 {
            crate::gl!((sGame.r()).playingPickSound = FALSE);
        }
    } else if crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .ateBerry
    ) == TRUE
    {
        if crate::gl!((sGame.r()).playingPickSound) == 0 {
            m4aSongNumStop(SE_SUCCESS);
            PlaySE(SE_SUCCESS);
            crate::gl!((sGame.r()).playingPickSound = TRUE);
        }
    } else if crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .missedBerry
    ) == TRUE
        && crate::gl!((sGame.r()).playingPickSound) == 0
        && IsSEPlaying() == 0
    {
        PlaySE(SE_BOO);
        StartDodrioMissedAnim(1);
        crate::gl!((sGame.r()).playingPickSound = TRUE);
    }
    if crate::gl!((sGame.r()).endSoundState) == 0
        && crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES
    {
        StopMapMusic();
        crate::gl!((sGame.r()).endSoundState = 1);
    } else if crate::gl!((sGame.r()).endSoundState) == 1 {
        PlayFanfareByFanfareNum(FANFARE_TOO_BAD);
        crate::gl!((sGame.r()).endSoundState = 2);
    }
}
fn HandleSound_Member() {
    let berryStart: u8 = crate::gl!((sGame.r()).berryColStart);
    let berryEnd: u8 = crate::gl!((sGame.r()).berryColEnd);
    if crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .pickState
    ) == PICK_NONE
    {
        if crate::gl!(
            (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                .comm
                .ateBerry
        ) != TRUE
            && crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .missedBerry
            ) != TRUE
        {
            crate::gl!((sGame.r()).playingPickSound = 0);
        }
    } else if crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .ateBerry
    ) == TRUE
    {
        if crate::gl!((sGame.r()).playingPickSound) == 0 {
            m4aSongNumStop(SE_SUCCESS);
            PlaySE(SE_SUCCESS);
            crate::gl!((sGame.r()).playingPickSound = TRUE);
        }
    } else if crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .missedBerry
    ) == TRUE
        && crate::gl!((sGame.r()).playingPickSound) == 0
        && IsSEPlaying() == 0
    {
        PlaySE(SE_BOO);
        StartDodrioMissedAnim(1);
        crate::gl!((sGame.r()).playingPickSound = TRUE);
    }
    for i in berryStart..berryEnd {
        let berries: &crate::global::Global<DodrioGame_Berries> =
            crate::gl!(&(sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)].berries);
        if crate::gl!(berries.fallDist[i]) >= MAX_FALL_DIST {
            if crate::gl!((sGame.r()).playingSquishSound[i]) == 0 {
                PlaySE(SE_BALLOON_RED + crate::gl!(berries.ids[i]) as u16);
                crate::gl!((sGame.r()).playingSquishSound[i] = TRUE);
            }
        } else {
            crate::gl!((sGame.r()).playingSquishSound[i] = FALSE);
        }
    }
    if crate::gl!((sGame.r()).endSoundState) == 0
        && crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES
    {
        StopMapMusic();
        crate::gl!((sGame.r()).endSoundState = 1);
    } else if crate::gl!((sGame.r()).endSoundState) == 1 {
        PlayFanfareByFanfareNum(FANFARE_TOO_BAD);
        crate::gl!((sGame.r()).endSoundState = 2);
    }
}
pub(crate) fn CB2_DodrioGame() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_DodrioGame() {
    TransferPlttBuffer();
    LoadOam();
    ProcessSpriteCopyRequests();
}
fn InitMonInfo(
    monInfo: &crate::global::Global<DodrioGame_MonInfo>,
    mon: &crate::global::Global<Pokemon>,
) {
    crate::gl!(monInfo.isShiny = IsMonShiny(mon));
}
fn CreateTask_(func: Option<fn(u8)>, priority: u8) {
    CreateTask(func, priority);
}
fn CreateDodrioGameTask(func: Option<fn(u8)>) {
    crate::gl!((sGame.r()).taskId = CreateTask(func, 1));
    crate::gl!((sGame.r()).state = 0);
    crate::gl!((sGame.r()).startState = 0);
    crate::gl!((sGame.r()).timer = 0);
}
fn SetGameFunc(funcId: u8) {
    crate::gl!((sGame.r()).prevFuncId = crate::gl!((sGame.r()).funcId));
    crate::gl!((sGame.r()).funcId = funcId);
    crate::gl!((sGame.r()).state = 0);
    crate::gl!((sGame.r()).timer = 0);
}
fn SlideTreeBordersOut() -> u32 {
    let x: u8 = (crate::gl!((sGame.r()).timer) as i32 / 4) as u8;
    crate::gl!((sGame.r()).timer += 1);
    if x != 0 && crate::gl!((sGame.r()).timer) as i32 % 4 == 0 {
        if x < sTreeBorderXPos[crate::gl!((sGame.r()).numPlayers) as i32 - 1] {
            SetGpuReg(REG_OFFSET_BG1HOFS, x as u16 * 8);
            SetGpuReg(REG_OFFSET_BG2HOFS, (x as u16 * 8).wrapping_neg());
            return FALSE as u32;
        } else {
            return TRUE as u32;
        }
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InitFirstWaveOfBerries() {
    let berryStart: u8 = crate::gl!((sGame.r()).berryColStart);
    let berryEnd: u8 = crate::gl!((sGame.r()).berryColEnd);
    for i in berryStart..berryEnd {
        let berries: &crate::global::Global<DodrioGame_Berries> =
            crate::gl!(&(sGame.r()).player.berries);
        crate::gl!(berries.fallDist[i] = (if i as i32 % 2 == 0 { 1 } else { 0 }) as u8);
        crate::gl!(berries.ids[i] = BERRY_BLUE);
    }
}
fn HandlePickBerries() {
    let berryStart: u8 = crate::gl!((sGame.r()).berryColStart);
    let berryEnd: u8 = crate::gl!((sGame.r()).berryColEnd);
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    let mut column: u8 = 0;
    if crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES {
        return;
    }
    let mut i: u8 = 0;
    while i < numPlayers {
        let pickState: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&(sGame.r()).players[i].comm.pickState));
        if *pickState != PICK_NONE && crate::gl!((sGame.r()).inputState[i]) == INPUTSTATE_TRY_PICK {
            for j in berryStart..berryEnd {
                column = sActiveColumnMap[0][0][j];
                if crate::gl!((sGame.r()).playersAttemptingPick[column][0]) == i
                    || crate::gl!((sGame.r()).playersAttemptingPick[column][1]) == i
                {
                    break;
                }
                if TryPickBerry(i, *pickState, column) == TRUE as u32 {
                    for k in 0..2u8 {
                        if crate::gl!((sGame.r()).playersAttemptingPick[column][k]) == PLAYER_NONE {
                            crate::gl!((sGame.r()).playersAttemptingPick[column][k] = i);
                            crate::gl!((sGame.r()).inputState[i] = INPUTSTATE_PICKED);
                            crate::gl!((sGame.r()).berryState[column] = BERRYSTATE_PICKED);
                            break;
                        }
                    }
                    break;
                }
                if crate::gl!((sGame.r()).players[i].comm.missedBerry) == TRUE {
                    break;
                }
            }
        }
        i += 1;
    }
    for j in berryStart..berryEnd {
        'l4: {
            let mut playerIdMissed: u8 = PLAYER_NONE;
            column = sActiveColumnMap[0][0][j];
            if crate::gl!((sGame.r()).berryState[column]) == BERRYSTATE_PICKED {
                let mut playerIdPicked: u8 = 0;
                let mut delayStage: u8 =
                    (crate::gl!((sGame.r()).difficulty[GetPlayerIdAtColumn(column)]) as i32 / 7)
                        as u8;
                if delayStage >= 2 {
                    delayStage = 2;
                }
                let delayRemaining: i32 = sBerryFallDelays[delayStage]
                    [crate::gl!((sGame.r()).players[0].berries.ids[column])]
                    as i32
                    - crate::gl!((sGame.r()).fallTimer[column]) as i32;
                if delayRemaining < 6 {
                    crate::gl!((sGame.r()).eatTimer[column] += delayRemaining as u8);
                }
                if ({
                    crate::gl!((sGame.r()).eatTimer[column] += 1);
                    crate::gl!((sGame.r()).eatTimer[column])
                }) >= 6
                {
                    crate::gl!((sGame.r()).eatTimer[column] = 0);
                    if crate::gl!((sGame.r()).playersAttemptingPick[column][0]) == PLAYER_NONE
                        && crate::gl!((sGame.r()).playersAttemptingPick[column][1]) == PLAYER_NONE
                    {
                        break 'l4;
                    } else if crate::gl!((sGame.r()).playersAttemptingPick[column][0])
                        != PLAYER_NONE
                        && crate::gl!((sGame.r()).playersAttemptingPick[column][1]) == PLAYER_NONE
                    {
                        playerIdPicked = crate::gl!((sGame.r()).playersAttemptingPick[column][0]);
                    } else {
                        let playerId1: u8 =
                            crate::gl!((sGame.r()).playersAttemptingPick[column][0]);
                        i = crate::gl!((sGame.r()).playersAttemptingPick[column][1]);
                        if Random() as i32 & 1 == 0 {
                            playerIdPicked = playerId1;
                            playerIdMissed = i;
                        } else {
                            playerIdPicked = i;
                            playerIdMissed = playerId1;
                        }
                    }
                    crate::gl!((sGame.r()).player.berries.fallDist[column] = EAT_FALL_DIST);
                    crate::gl!((sGame.r()).berryState[column] = BERRYSTATE_EATEN);
                    crate::gl!((sGame.r()).inputState[playerIdPicked] = INPUTSTATE_ATE_BERRY);
                    crate::gl!((sGame.r()).berryEatenBy[column] = playerIdPicked);
                    crate::gl!((sGame.r()).players[playerIdPicked].comm.ateBerry = TRUE);
                    if playerIdMissed != PLAYER_NONE {
                        crate::gl!((sGame.r()).players[playerIdMissed].comm.missedBerry = TRUE);
                    }
                    crate::gl!((sGame.r()).berriesEaten[playerIdPicked] += 1);
                    IncrementBerryResult(0, column, playerIdPicked);
                    UpdateBerriesPickedInRow(TRUE as u32);
                    TryIncrementDifficulty(playerIdPicked);
                    crate::gl!(
                        (sGame.r()).prevBerryIds[column] =
                            crate::gl!((sGame.r()).player.berries.ids[column])
                    );
                    crate::gl!((sGame.r()).player.berries.ids[column] = BERRY_MISSED);
                    crate::gl!((sGame.r()).playersAttemptingPick[column][0] = PLAYER_NONE);
                    crate::gl!((sGame.r()).playersAttemptingPick[column][1] = PLAYER_NONE);
                }
            }
        }
    }
}
fn TryPickBerry(playerId: u8, pickState: u8, column: u8) -> u32 {
    let mut pick: i32 = 0;
    let numPlayersIdx: u8 = crate::gl!((sGame.r()).numPlayers) - 1;
    let berries: &crate::global::Global<DodrioGame_Berries> =
        crate::gl!(&(sGame.r()).player.berries);
    match pickState {
        PICK_MIDDLE => {
            pick = 1;
        }
        PICK_RIGHT => {
            pick = 2;
        }
        _ => {
            pick = 0;
        }
    }
    if crate::gl!(berries.fallDist[column]) == 6
        || crate::gl!(berries.fallDist[column]) == EAT_FALL_DIST
    {
        if column == sDodrioHeadToColumnMap[numPlayersIdx][playerId][pick] {
            if crate::gl!((sGame.r()).berryState[column]) == BERRYSTATE_PICKED
                || crate::gl!((sGame.r()).berryState[column]) == BERRYSTATE_EATEN
            {
                crate::gl!((sGame.r()).players[playerId].comm.missedBerry = TRUE);
                return FALSE as u32;
            } else {
                return TRUE as u32;
            }
        }
    } else {
        if column == sDodrioHeadToColumnMap[numPlayersIdx][playerId][pick] {
            crate::gl!((sGame.r()).inputState[playerId] = INPUTSTATE_BAD_MISS);
            crate::gl!((sGame.r()).players[playerId].comm.missedBerry = TRUE);
        }
    }
    FALSE as u32
}
fn UpdateFallingBerries() {
    let berryStart: u8 = crate::gl!((sGame.r()).berryColStart);
    let berryEnd: u8 = crate::gl!((sGame.r()).berryColEnd);
    let mut delayStage: u8 = 0;
    let mut otherBerryMissed: u8 = 0;
    crate::gl!((sGame.r()).berriesFalling = FALSE as u32);
    let mut i: u8 = berryStart;
    while (i as i32) < berryEnd as i32 - 1 {
        let game: &crate::global::Global<DodrioGame> = sGame.r();
        if crate::gl!((sGame.r()).berryState[i]) == BERRYSTATE_NONE
            || crate::gl!((sGame.r()).berryState[i]) == BERRYSTATE_PICKED
        {
            crate::gl!((sGame.r()).berriesFalling = TRUE as u32);
            if crate::gl!(game.player.berries.fallDist[i]) >= MAX_FALL_DIST {
                crate::gl!(game.player.berries.fallDist[i] = MAX_FALL_DIST);
                crate::gl!((sGame.r()).berryState[i] = BERRYSTATE_SQUISHED);
                if crate::gl!((sGame.r()).playingSquishSound[i]) == 0 {
                    crate::gl!((sGame.r()).playingSquishSound[i] = TRUE);
                    PlaySE(SE_BALLOON_RED + crate::gl!(game.player.berries.ids[i]) as u16);
                }
                if crate::gl!((sGame.r()).numGraySquares) < NUM_STATUS_SQUARES
                    || otherBerryMissed == TRUE
                {
                    otherBerryMissed = TRUE;
                    crate::gl!((sGame.r()).playingSquishSound[i] = FALSE);
                    if crate::gl!((sGame.r()).numGraySquares) < NUM_STATUS_SQUARES {
                        crate::gl!((sGame.r()).numGraySquares += 1);
                    }
                    IncrementBerryResult(BERRY_MISSED, i, 0);
                    UpdateBerriesPickedInRow(FALSE as u32);
                }
            } else {
                delayStage =
                    (crate::gl!((sGame.r()).difficulty[GetPlayerIdAtColumn(i)]) as i32 / 7) as u8;
                if delayStage >= 2 {
                    delayStage = 2;
                }
                let delay: u8 =
                    sBerryFallDelays[delayStage][crate::gl!(game.player.berries.ids[i])];
                if ({
                    crate::gl!((sGame.r()).fallTimer[i] += 1);
                    crate::gl!((sGame.r()).fallTimer[i])
                }) >= delay
                {
                    crate::gl!(game.player.berries.fallDist[i] += 1);
                    crate::gl!((sGame.r()).fallTimer[i] = 0);
                }
                HandlePickBerries();
            }
        } else if crate::gl!((sGame.r()).berryState[i]) == BERRYSTATE_EATEN {
            crate::gl!((sGame.r()).berriesFalling = TRUE as u32);
            if ({
                crate::gl!((sGame.r()).newBerryTimer[i] += 1);
                crate::gl!((sGame.r()).newBerryTimer[i])
            }) >= 20
            {
                crate::gl!(
                    (sGame.r()).players[crate::gl!((sGame.r()).berryEatenBy[i])]
                        .comm
                        .ateBerry = FALSE
                );
                crate::gl!((sGame.r()).newBerryTimer[i] = 0);
                crate::gl!((sGame.r()).fallTimer[i] = 0);
                crate::gl!((sGame.r()).berryState[i] = BERRYSTATE_NONE);
                crate::gl!(game.player.berries.fallDist[i] = 1);
                crate::gl!(game.player.berries.ids[i] = GetNewBerryId(GetPlayerIdAtColumn(i), i));
            }
        } else if crate::gl!((sGame.r()).berryState[i]) == BERRYSTATE_SQUISHED
            && ({
                crate::gl!((sGame.r()).newBerryTimer[i] += 1);
                crate::gl!((sGame.r()).newBerryTimer[i])
            }) >= 20
            && crate::gl!((sGame.r()).numGraySquares) < NUM_STATUS_SQUARES
        {
            crate::gl!((sGame.r()).newBerryTimer[i] = 0);
            crate::gl!((sGame.r()).fallTimer[i] = 0);
            crate::gl!((sGame.r()).berryState[i] = BERRYSTATE_NONE);
            crate::gl!(game.player.berries.fallDist[i] = 1);
            crate::gl!((sGame.r()).prevBerryIds[i] = crate::gl!(game.player.berries.ids[i]));
            crate::gl!(game.player.berries.ids[i] = GetNewBerryId(GetPlayerIdAtColumn(i), i));
        }
        i += 1;
    }
}
fn UpdateBerrySprites() {
    let berryStart: u8 = crate::gl!((sGame.r()).berryColStart);
    let berryEnd: u8 = crate::gl!((sGame.r()).berryColEnd);
    for i in berryStart..berryEnd {
        let player: &crate::global::Global<DodrioGame_Player> =
            crate::gl!(&(sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]);
        let column: u8 = sActiveColumnMap[crate::gl!((sGame.r()).numPlayers) as i32 - 1]
            [crate::gl!((sGame.r()).multiplayerId)][i];
        if crate::gl!(player.berries.fallDist[column]) != 0 {
            SetBerryInvisibility(i, FALSE);
        } else {
            SetBerryInvisibility(i, TRUE);
        }
        if crate::gl!(player.berries.fallDist[column]) >= MAX_FALL_DIST {
            SetBerryAnim(
                i as u16,
                crate::gl!(player.berries.ids[column]) + BERRY_MISSED,
            );
            SetBerryYPos(i, crate::gl!(player.berries.fallDist[column]) * 2 - 1);
        } else if crate::gl!(player.berries.ids[column]) == 3 {
            crate::gl!(player.berries.fallDist[column] = EAT_FALL_DIST);
            SetBerryAnim(i as u16, 6);
            SetBerryYPos(i, crate::gl!(player.berries.fallDist[column]) * 2 - 1);
        } else {
            SetBerryAnim(i as u16, crate::gl!(player.berries.ids[column]));
            SetBerryYPos(i, crate::gl!(player.berries.fallDist[column]) * 2);
        }
    }
}
fn UpdateAllDodrioAnims() {
    let mut numPlayers: u8 = 0;
    numPlayers = crate::gl!((sGame.r()).numPlayers);
    for i in 0..numPlayers {
        let player: &crate::global::Global<DodrioGame_Player> = crate::gl!(&(sGame.r()).players[i]);
        SetDodrioAnim(i, crate::gl!(player.comm.pickState));
    }
}
fn SetAllDodrioDisabled() {
    let mut numPlayers: u8 = 0;
    numPlayers = crate::gl!((sGame.r()).numPlayers);
    for i in 0..numPlayers {
        SetDodrioAnim(i, PICK_DISABLED);
    }
}
fn UpdateGame_Leader() {
    UpdateBerrySprites();
    if crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES {
        SetAllDodrioDisabled();
    } else {
        UpdateAllDodrioAnims();
    }
    UpdateStatusBarAnim(crate::gl!((sGame.r()).numGraySquares));
}
fn UpdateGame_Member() {
    UpdateBerrySprites();
    if crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES {
        SetAllDodrioDisabled();
    } else {
        UpdateAllDodrioAnims();
    }
    UpdateStatusBarAnim(crate::gl!((sGame.r()).numGraySquares));
}
fn GetActiveBerryColumns(
    numPlayers: u8,
    mut start: crate::global::Loan<'_, u8>,
    mut end: crate::global::Loan<'_, u8>,
) {
    match numPlayers {
        1 => {
            *start = 4;
            *end = 7;
        }
        2 => {
            *start = 3;
            *end = 8;
        }
        3 => {
            *start = 2;
            *end = 9;
        }
        4 => {
            *start = 1;
            *end = 10;
        }
        5 => {
            *start = 0;
            *end = 11;
        }
        _ => {}
    }
}
fn AllPlayersReadyToStart() -> u32 {
    let mut numPlayers: u8 = 0;
    numPlayers = crate::gl!((sGame.r()).numPlayers);
    let mut i: u8 = 1;
    while i < numPlayers {
        if crate::gl!((sGame.r()).readyToStart[i]) == FALSE {
            crate::gl!((sGame.r()).readyToStart[i] = RecvPacket_ReadyToStart(i as u32) as u8);
        }
        i += 1;
    }
    numPlayers = numPlayers;
    while i < numPlayers {
        if crate::gl!((sGame.r()).readyToStart[i]) == FALSE {
            return FALSE as u32;
        }
        i += 1;
    }
    TRUE as u32
}
fn ResetReadyToStart() {
    for i in 0..(MAX_RFU_PLAYERS as u8) {
        crate::gl!((sGame.r()).readyToStart[i] = FALSE);
    }
}
fn ReadyToEndGame_Leader() -> u32 {
    if crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES
        && crate::gl!((sGame.r()).berriesFalling) == 0
    {
        crate::gl!((sGame.r()).numGraySquares = NUM_STATUS_SQUARES);
        if crate::gl!((sGame.r()).allReadyToEnd) != 0 {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn ReadyToEndGame_Member() -> u32 {
    let mut berryStart: u8 = 0;
    let mut berryEnd: u8 = 0;
    if crate::gl!((sGame.r()).numGraySquares) >= NUM_STATUS_SQUARES {
        berryStart = crate::gl!((sGame.r()).berryColStart);
        berryEnd = crate::gl!((sGame.r()).berryColEnd);
        crate::gl!((sGame.r()).numGraySquares = NUM_STATUS_SQUARES);
        if crate::gl!((sGame.r()).allReadyToEnd) != 0 {
            for i in berryStart..berryEnd {
                let player: &crate::global::Global<DodrioGame_Player> =
                    crate::gl!(&(sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]);
                let column: u8 = sActiveColumnMap[crate::gl!((sGame.r()).numPlayers) as i32 - 1]
                    [crate::gl!((sGame.r()).multiplayerId)][i];
                if crate::gl!(player.berries.fallDist[column]) != MAX_FALL_DIST {
                    return FALSE as u32;
                }
            }
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn TryIncrementDifficulty(playerId: u8) {
    let threshold: u8 = sDifficultyThresholds
        [crate::gl!((sGame.r()).difficulty[playerId]) as i32 % 7]
        + (crate::gl!((sGame.r()).difficulty[playerId]) as i32 / 7) as u8 * 100;
    if crate::gl!((sGame.r()).berriesEaten[playerId]) >= threshold as u16 {
        crate::gl!((sGame.r()).difficulty[playerId] += 1);
    }
}
fn GetPlayerIdAtColumn(column: u8) -> u8 {
    sPlayerIdAtColumn[crate::gl!((sGame.r()).numPlayers) as i32 - 1][column]
}
fn GetNewBerryId(playerId: u8, column: u8) -> u8 {
    let mut highestDifficulty: u8 = 0;
    let numPlayersIdx: u8 = crate::gl!((sGame.r()).numPlayers) - 1;
    let leftPlayer: u8 = sDodrioNeighborMap[numPlayersIdx][playerId][0];
    let middlePlayer: u8 = sDodrioNeighborMap[numPlayersIdx][playerId][1];
    let rightPlayer: u8 = sDodrioNeighborMap[numPlayersIdx][playerId][2];
    let mut i: u8 = 0;
    while sUnsharedColumns[numPlayersIdx][i] != 0 {
        if column == sUnsharedColumns[numPlayersIdx][i] {
            return GetNewBerryIdByDifficulty(
                crate::gl!((sGame.r()).difficulty[middlePlayer]),
                column,
            );
        }
        i += 1;
    }
    if crate::gl!((sGame.r()).difficulty[leftPlayer])
        > crate::gl!((sGame.r()).difficulty[middlePlayer])
    {
        highestDifficulty = crate::gl!((sGame.r()).difficulty[leftPlayer]);
    } else {
        highestDifficulty = crate::gl!((sGame.r()).difficulty[middlePlayer]);
    }
    if crate::gl!((sGame.r()).difficulty[rightPlayer]) > highestDifficulty {
        highestDifficulty = crate::gl!((sGame.r()).difficulty[rightPlayer]);
    }
    GetNewBerryIdByDifficulty(highestDifficulty, column)
}
fn GetNewBerryIdByDifficulty(difficulty: u8, column: u8) -> u8 {
    let prevBerryId: u8 = crate::gl!((sGame.r()).prevBerryIds[column]);
    'l1: {
        let sw1: i32 = difficulty as i32 % 7;
        let matched =
            sw1 == 0 || sw1 == 1 || sw1 == 2 || sw1 == 3 || sw1 == 4 || sw1 == 5 || sw1 == 6;
        let fall = false;
        if !matched {
            return BERRY_BLUE;
        }
        if sw1 == 0 {
            return BERRY_BLUE;
        }
        if sw1 == 1 {
            return BERRY_GREEN;
        }
        if sw1 == 2 {
            return BERRY_GOLD;
        }
        if sw1 == 3 {
            if prevBerryId == BERRY_BLUE {
                return BERRY_GREEN;
            } else {
                return BERRY_BLUE;
            }
        }
        if fall || sw1 == 4 {
            if prevBerryId == BERRY_BLUE {
                return BERRY_GOLD;
            } else {
                return BERRY_BLUE;
            }
        }
        if fall || sw1 == 5 {
            if prevBerryId == BERRY_GOLD {
                return BERRY_GREEN;
            } else {
                return BERRY_GOLD;
            }
        }
        if fall || sw1 == 6 {
            if prevBerryId == BERRY_BLUE {
                return BERRY_GREEN;
            } else if prevBerryId == BERRY_GREEN {
                return BERRY_GOLD;
            } else {
                return BERRY_BLUE;
            }
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsTotalBerriesMissedOver10(berryResults: crate::global::Loan<'_, CArray<u16, 6>>) -> u32 {
    let mut missed: i32 = 0;
    let mut i: i32 = 0;
    while i < GetLinkPlayerCount() as i32 {
        missed += (*berryResults.at(i))[3] as i32;
        i += 1;
    }
    if missed > 10 {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IncrementBerryResult(berryIdArg: u8, column: u8, playerId: u8) {
    let mut berryId: u8 = 0;
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    'l1: {
        match berryIdArg {
            BERRY_BLUE | BERRY_GREEN | BERRY_GOLD => {
                berryId = crate::gl!((sGame.r()).players[0].berries.ids[column]);
                crate::gl!(
                    (sGame.r()).berryResults[playerId][berryId] = IncrementWithLimit(
                        crate::gl!((sGame.r()).berryResults[playerId][berryId]) as u32,
                        20000,
                    ) as u16
                );
            }
            BERRY_MISSED => {
                if IsTotalBerriesMissedOver10(
                    crate::global::Loan::to(crate::gl!(&(sGame.r()).berryResults[0])).cast(),
                ) != 0
                {
                    break 'l1;
                }
                match numPlayers {
                    5 => match column {
                        0 => {
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                            crate::gl!((sGame.r()).berryResults[3][3] += 1);
                        }
                        1 => {
                            crate::gl!((sGame.r()).berryResults[3][3] += 1);
                        }
                        2 => {
                            crate::gl!((sGame.r()).berryResults[3][3] += 1);
                            crate::gl!((sGame.r()).berryResults[4][3] += 1);
                        }
                        3 => {
                            crate::gl!((sGame.r()).berryResults[4][3] += 1);
                        }
                        4 => {
                            crate::gl!((sGame.r()).berryResults[4][3] += 1);
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        5 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        6 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        7 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        8 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                        }
                        9 => {
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                        }
                        _ => {}
                    },
                    4 => match column {
                        1 => {
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                            crate::gl!((sGame.r()).berryResults[3][3] += 1);
                        }
                        2 => {
                            crate::gl!((sGame.r()).berryResults[3][3] += 1);
                        }
                        3 => {
                            crate::gl!((sGame.r()).berryResults[3][3] += 1);
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        4 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        5 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        6 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        7 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                        }
                        8 => {
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                        }
                        _ => {}
                    },
                    3 => match column {
                        2 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                        }
                        3 => {
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                        }
                        4 => {
                            crate::gl!((sGame.r()).berryResults[2][3] += 1);
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        5 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        6 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        7 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        _ => {}
                    },
                    2 => match column {
                        3 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        4 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                        }
                        5 => {
                            crate::gl!((sGame.r()).berryResults[0][3] += 1);
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        6 => {
                            crate::gl!((sGame.r()).berryResults[1][3] += 1);
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
fn UpdateBerriesPickedInRow(picked: u32) {
    if crate::gl!((sGame.r()).numPlayers) != MAX_RFU_PLAYERS as u8 {
        return;
    }
    if picked == TRUE as u32 {
        if ({
            crate::gl!((sGame.r()).berriesPickedInRow += 1);
            crate::gl!((sGame.r()).berriesPickedInRow)
        }) > crate::gl!((sGame.r()).maxBerriesPickedInRow)
        {
            crate::gl!(
                (sGame.r()).maxBerriesPickedInRow = crate::gl!((sGame.r()).berriesPickedInRow)
            );
        }
        if crate::gl!((sGame.r()).berriesPickedInRow) > MAX_BERRIES as u16 {
            crate::gl!((sGame.r()).berriesPickedInRow = MAX_BERRIES as u16);
        }
    } else {
        if crate::gl!((sGame.r()).berriesPickedInRow)
            > crate::gl!((sGame.r()).maxBerriesPickedInRow)
        {
            crate::gl!(
                (sGame.r()).maxBerriesPickedInRow = crate::gl!((sGame.r()).berriesPickedInRow)
            );
        }
        crate::gl!((sGame.r()).berriesPickedInRow = 0);
    }
}
fn SetMaxBerriesPickedInRow() {
    let mut i: u8 = 0;
    while i < crate::gl!((sGame.r()).numPlayers) {
        crate::gl!((sGame.r()).berryResults[i][5] = crate::gl!((sGame.r()).maxBerriesPickedInRow));
        i += 1;
    }
}
fn ResetForPlayAgainPrompt() {
    for i in 0..(MAX_RFU_PLAYERS as u8) {
        for j in 0..NUM_BERRY_COLUMNS {
            crate::gl!((sGame.r()).players[i].berries.fallDist[j] = 0);
        }
        crate::gl!((sGame.r()).players[i].comm.pickState = PICK_NONE);
        crate::gl!((sGame.r()).players[i].comm.ateBerry = FALSE);
        crate::gl!((sGame.r()).difficulty[i] = 0);
        crate::gl!((sGame.r()).berriesEaten[i] = 0);
        crate::gl!((sGame.r()).scoreResults[i].ranking = 0);
        crate::gl!((sGame.r()).scoreResults[i].score = 0);
        crate::gl!((sGame.r()).berryResults[i][0] = 0);
        crate::gl!((sGame.r()).berryResults[i][1] = 0);
        crate::gl!((sGame.r()).berryResults[i][2] = 0);
        crate::gl!((sGame.r()).berryResults[i][3] = 0);
        crate::gl!((sGame.r()).berryResults[i][4] = 0);
        crate::gl!((sGame.r()).berryResults[i][5] = 0);
    }
    crate::gl!((sGame.r()).endSoundState = 0);
    crate::gl!((sGame.r()).berriesPickedInRow = 0);
    crate::gl!((sGame.r()).numGraySquares = 0);
    UpdateAllDodrioAnims();
    UpdateBerrySprites();
}
fn SetRandomPrize() {
    let mut prizeSet: u8 = 0;
    match crate::gl!((sGame.r()).numPlayers) {
        4 => {
            prizeSet = 1;
        }
        5 => {
            prizeSet = 2;
        }
        _ => {}
    }
    let prizeIdx: u8 = (Random() % 10) as u8;
    for i in 0..(MAX_RFU_PLAYERS as u8) {
        crate::gl!((sGame.r()).berryResults[i][4] = sPrizeBerryIds[prizeSet][prizeIdx] as u16);
    }
}
fn GetBerriesPicked(playerId: u8) -> u32 {
    let sum: u32 = crate::gl!((sGame.r()).berryResults[playerId][0]) as u32
        + crate::gl!((sGame.r()).berryResults[playerId][1]) as u32
        + crate::gl!((sGame.r()).berryResults[playerId][2]) as u32;
    if sum < MAX_BERRIES { sum } else { MAX_BERRIES }
}
pub(crate) fn TryUpdateRecords() {
    let berriesPicked: u32 = Min(
        GetBerriesPicked(crate::gl!((sGame.r()).multiplayerId)),
        MAX_BERRIES,
    );
    let score: u32 = Min(GetScore(crate::gl!((sGame.r()).multiplayerId)), MAX_SCORE);
    if crate::gl!((crate::save_blocks::save2()).berryPick.bestScore) < score {
        crate::gl!((crate::save_blocks::save2()).berryPick.bestScore = score);
    }
    if (crate::gl!((crate::save_blocks::save2()).berryPick.berriesPicked) as u32) < berriesPicked {
        crate::gl!((crate::save_blocks::save2()).berryPick.berriesPicked = berriesPicked as u16);
    }
    if crate::gl!((crate::save_blocks::save2()).berryPick.berriesPickedInRow)
        < crate::gl!((sGame.r()).maxBerriesPickedInRow)
    {
        crate::gl!(
            (crate::save_blocks::save2()).berryPick.berriesPickedInRow =
                crate::gl!((sGame.r()).maxBerriesPickedInRow)
        );
    }
}
fn UpdatePickStateQueue(pickState: u8) -> u8 {
    let nextState: u8 = crate::gl!((sGame.r()).pickStateQueue[3]);
    let mut i: u8 = 3;
    while i != 0 {
        crate::gl!(
            (sGame.r()).pickStateQueue[i] = crate::gl!((sGame.r()).pickStateQueue[i as i32 - 1])
        );
        i -= 1;
    }
    crate::gl!((sGame.r()).pickStateQueue[0] = pickState);
    nextState
}
fn HandleWaitPlayAgainInput() {
    if crate::gl!((sGame.r()).inputDelay[crate::gl!((sGame.r()).multiplayerId)]) == 0 {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState = PICK_MIDDLE
            );
            crate::gl!((sGame.r()).inputDelay[crate::gl!((sGame.r()).multiplayerId)] = 6);
            PlaySE(SE_M_CHARM);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
            crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState = PICK_LEFT
            );
            crate::gl!((sGame.r()).inputDelay[crate::gl!((sGame.r()).multiplayerId)] = 6);
            PlaySE(SE_M_CHARM);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
            crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState = PICK_RIGHT
            );
            crate::gl!((sGame.r()).inputDelay[crate::gl!((sGame.r()).multiplayerId)] = 6);
            PlaySE(SE_M_CHARM);
        } else {
            crate::gl!(
                (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
                    .comm
                    .pickState = PICK_NONE
            );
        }
    } else {
        crate::gl!((sGame.r()).inputDelay[crate::gl!((sGame.r()).multiplayerId)] -= 1);
    }
}
fn ResetPickState() {
    crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).multiplayerId)]
            .comm
            .pickState = PICK_NONE
    );
}
pub(crate) fn GetPrizeItemId() -> u16 {
    crate::gl!((sGame.r()).berryResults[crate::gl!((sGame.r()).multiplayerId)][4])
        + ITEM_CHERI_BERRY
}
fn GetNumPlayers() -> u8 {
    crate::gl!((sGame.r()).numPlayers)
}
fn GetPlayerName(id: u8) -> crate::global::Link<u8> {
    if gReceivedRemoteLinkPlayers.get() != 0 {
        return crate::global::Loan::to(crate::gl!(&gLinkPlayers[id].name[0]));
    } else {
        return crate::global::Loan::to(crate::gl!(&(sGame.r()).players[id].name[0]));
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
fn GetBerryResult(playerId: u8, berryId: u8) -> u16 {
    crate::gl!((sGame.r()).berryResults[playerId][berryId])
}
fn GetScore(playerId: u8) -> u32 {
    let mut score: u32 = 0;
    for i in 0..BERRY_MISSED {
        score += crate::gl!((sGame.r()).berryResults[playerId][i]) as u32
            * sBerryScoreMultipliers[i] as u32;
    }
    let scoreLost: u32 =
        crate::gl!((sGame.r()).berryResults[playerId][3]) as u32 * sBerryScoreMultipliers[3] as u32;
    if score <= scoreLost {
        return 0;
    } else {
        return score - scoreLost;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetHighestScore() -> u32 {
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    let mut maxScore: u32 = GetScore(0);
    for i in 1..numPlayers {
        let score: u32 = GetScore(i);
        if score > maxScore {
            maxScore = score;
        }
    }
    Min(maxScore, MAX_SCORE)
}
fn GetHighestBerryResult(berryId: u8) -> u32 {
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    let mut maxScore: u16 = crate::gl!((sGame.r()).berryResults[0][berryId]);
    for i in 0..numPlayers {
        let score: u16 = crate::gl!((sGame.r()).berryResults[i][berryId]);
        if score > maxScore {
            maxScore = score;
        }
    }
    maxScore as u32
}
fn GetScoreByRanking(ranking: u8) -> u32 {
    let mut scores: CArray<u32, 5> = zeroed();
    let mut temp: u32 = 0;
    let mut unsorted: i16 = TRUE as i16;
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    let mut i: u8 = 0;
    while i < numPlayers {
        scores[i] = {
            temp = GetScore(i);
            temp
        };
        i += 1;
    }
    while unsorted != 0 {
        unsorted = FALSE as i16;
        i = 0;
        while (i as i32) < numPlayers as i32 - 1 {
            if scores[i] < scores[i as i32 + 1] {
                temp = scores[i];
                scores[i] = scores[i as i32 + 1];
                scores[i as i32 + 1] = temp;
                unsorted = TRUE as i16;
            }
            i += 1;
        }
    }
    scores[ranking]
}
fn SetScoreResults() -> u32 {
    let mut i: u8 = 0;
    let mut ranking: u8 = 0;
    let mut nextRanking: u8 = 0;
    let mut playersRanked: u8 = 0;
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    GetHighestScore();
    if GetHighestScore() == 0 {
        for i in 0..numPlayers {
            crate::gl!((sGame.r()).scoreResults[i].ranking = 4);
            crate::gl!((sGame.r()).scoreResults[i].score = 0);
        }
    }
    i = 0;
    while i < numPlayers {
        crate::gl!((sGame.r()).scoreResults[i].score = Min(GetScore(i), MAX_SCORE));
        i += 1;
    }
    loop {
        let score: u32 = GetScoreByRanking(ranking);
        let curRanking: u8 = nextRanking;
        for i in 0..numPlayers {
            if score == crate::gl!((sGame.r()).scoreResults[i].score) {
                crate::gl!((sGame.r()).scoreResults[i].ranking = curRanking);
                nextRanking += 1;
                playersRanked += 1;
            }
        }
        ranking = nextRanking;
        if playersRanked >= numPlayers {
            break;
        }
    }
    0
}
fn GetScoreResults(dst: &crate::global::Global<DodrioGame_ScoreResults>, playerId: u8) {
    dst.set(crate::gl!((sGame.r()).scoreResults[playerId]));
}
fn GetScoreRanking(playerId: u8) -> u8 {
    let mut ranking: u8 = 0;
    let numPlayers: u8 = crate::gl!((sGame.r()).numPlayers);
    let mut scores: CArray<u32, 5> = CArray([0, 0, 0, 0, 0]);
    let mut i: u8 = 0;
    while i < numPlayers {
        scores[i] = GetScore(i);
        i += 1;
    }
    let playersScore: u32 = scores[playerId];
    for i in 0..(MAX_RFU_PLAYERS as u8) {
        if i != playerId && playersScore < scores[i] {
            ranking += 1;
        }
    }
    ranking
}
pub(crate) fn TryGivePrize() -> u8 {
    let multiplayerId: u8 = crate::gl!((sGame.r()).multiplayerId);
    let itemId: u16 = GetPrizeItemId();
    if GetScore(multiplayerId) != GetHighestScore() {
        return NO_PRIZE;
    }
    if CheckBagHasSpace(itemId, 1) == 0 {
        return PRIZE_NO_ROOM;
    }
    AddBagItem(itemId, 1);
    if CheckBagHasSpace(itemId, 1) == 0 {
        return PRIZE_FILLED_BAG;
    }
    PRIZE_RECEIVED
}
fn IncrementWithLimit(num: u32, max: u32) -> u32 {
    if num < max {
        return num + 1;
    } else {
        return max;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn Min(a: u32, b: u32) -> u32 {
    if a < b {
        return a;
    } else {
        return b;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetPlayerIdByPos(id: u8) -> u8 {
    crate::gl!((sGame.r()).posToPlayerId[id])
}
#[unsafe(no_mangle)]
pub fn IsDodrioInParty() {
    for i in 0..PARTY_SIZE {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SANITY_HAS_SPECIES) != 0
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG) == SPECIES_DODRIO
        {
            gSpecialVar_Result.set(TRUE as u16);
            return;
        }
    }
    gSpecialVar_Result.set(FALSE as u16);
}
#[unsafe(no_mangle)]
pub fn ShowDodrioBerryPickingRecords() {
    let taskId: u8 = CreateTask(Some(Task_ShowDodrioBerryPickingRecords), 0);
    Task_ShowDodrioBerryPickingRecords(taskId);
}
pub(crate) fn Task_ShowDodrioBerryPickingRecords(taskId: u8) {
    let mut window: WindowTemplate = zeroed();
    let mut width: i32 = 0;
    let mut widthCurr: i32 = 0;
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            window = *sWindowTemplates_Records;
            width = GetStringWidth(
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_BerryPickingRecords),
                0,
            );
            for i in 0..3i32 {
                widthCurr = GetStringWidth(FONT_NORMAL, sRecordsTexts[i], 0) + 50;
                if widthCurr > width {
                    width = widthCurr;
                }
            }
            width = (width + 7) / 8;
            if width & 1 != 0 {
                width += 1;
            }
            window.tilemapLeft = ((30 - width) / 2) as u8;
            window.width = width as u8;
            *data.at(1) = AddWindow(&window) as i16;
            PrintRecordsText(*data.at(1) as u8, width);
            CopyWindowToVram(*data.at(1) as u8, COPYWIN_FULL);
            *data += 1;
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                *data += 1;
            }
        }
        2 => {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                rbox_fill_rectangle(*data.at(1) as u8);
                CopyWindowToVram(*data.at(1) as u8, COPYWIN_MAP);
                *data += 1;
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            RemoveWindow(*data.at(1) as u8);
            DestroyTask(taskId);
            ScriptContext_Enable();
        }
        _ => {}
    }
}
pub(crate) fn PrintRecordsText(windowId: u8, width: i32) {
    let mut x: i32 = 0;
    let mut numWidth: i32 = 0;
    let mut recordNums: CArray<i32, 3> = zeroed();
    recordNums[0] = crate::gl!((crate::save_blocks::save2()).berryPick.berriesPicked) as i32;
    recordNums[1] = crate::gl!((crate::save_blocks::save2()).berryPick.bestScore) as i32;
    recordNums[2] = crate::gl!((crate::save_blocks::save2()).berryPick.berriesPickedInRow) as i32;
    LoadUserWindowBorderGfx_(windowId, 0x21D, 208);
    DrawTextBorderOuter(windowId, 0x21D, 13);
    FillWindowPixelBuffer(windowId, 17);
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_BerryPickingRecords),
        GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Link::table(&crate::data::strings::gText_BerryPickingRecords),
            width * 8,
        ) as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    for i in 0..NUM_RECORD_TYPES {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            recordNums[i],
            STR_CONV_MODE_LEFT_ALIGN,
            sRecordNumMaxDigits[i],
        );
        numWidth = GetStringWidth(
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            -1,
        );
        AddTextPrinterParameterized(
            windowId,
            FONT_NORMAL,
            sRecordsTexts[i],
            0,
            sRecordTextYCoords[i][0],
            TEXT_SKIP_DRAW,
            None,
        );
        x = width * 8 - numWidth;
        AddTextPrinterParameterized(
            windowId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            x as u8,
            sRecordNumYCoords[i][0],
            TEXT_SKIP_DRAW,
            None,
        );
    }
    PutWindowTilemap(windowId);
}
fn Debug_UpdateNumPlayers() {
    crate::gl!((sGame.r()).numPlayers = GetLinkPlayerCount());
}
fn Debug_SetPlayerNamesAndResults() {
    let mut playerId: u8 = crate::gl!((sGame.r()).numPlayers);
    while playerId < 5 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gLinkPlayers[playerId].name[0])),
            sDebug_PlayerNames[playerId],
        );
        playerId += 1;
    }
    crate::gl!((sGame.r()).numPlayers = MAX_RFU_PLAYERS as u8);
    for i in 0..NUM_BERRY_TYPES {
        playerId = 0;
        while playerId < crate::gl!((sGame.r()).numPlayers) {
            crate::gl!((sGame.r()).berryResults[playerId][i] = sDebug_BerryResults[playerId][i]);
            playerId += 1;
        }
    }
}
fn SendPacket_ReadyToStart(ready: u32) {
    let mut packet: ReadyToStartPacket = zeroed();
    packet.id = PACKET_READY_START;
    packet.ready = ready as u8;
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_ReadyToStart(playerId: u32) -> u32 {
    if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    let packet: &crate::global::Global<ReadyToStartPacket> =
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[playerId][1])).seen();
    if crate::gl!(packet.id) == PACKET_READY_START {
        return crate::gl!(packet.ready) as u32;
    }
    FALSE as u32
}
fn SendPacket_GameState(
    player: &crate::global::Global<DodrioGame_Player>,
    player1: &crate::global::Global<DodrioGame_PlayerCommData>,
    player2: &crate::global::Global<DodrioGame_PlayerCommData>,
    player3: &crate::global::Global<DodrioGame_PlayerCommData>,
    player4: &crate::global::Global<DodrioGame_PlayerCommData>,
    player5: &crate::global::Global<DodrioGame_PlayerCommData>,
    numGraySquares: u8,
    berriesFalling: u32,
    allReadyToEnd: u32,
) {
    let mut packet: GameStatePacket = zeroed();
    let berries: &crate::global::Global<DodrioGame_Berries> = crate::gl!(&player.berries);
    packet.id = PACKET_GAME_STATE;
    packet.set_fallDist_Col0(crate::gl!(berries.fallDist[0]));
    packet.set_fallDist_Col1(crate::gl!(berries.fallDist[1]));
    packet.set_fallDist_Col2(crate::gl!(berries.fallDist[2]) as u16);
    packet.set_fallDist_Col3(crate::gl!(berries.fallDist[3]) as u16);
    packet.set_fallDist_Col4(crate::gl!(berries.fallDist[4]) as u16);
    packet.set_fallDist_Col5(crate::gl!(berries.fallDist[5]) as u16);
    packet.set_fallDist_Col6(crate::gl!(berries.fallDist[6]) as u16);
    packet.set_fallDist_Col7(crate::gl!(berries.fallDist[7]) as u16);
    packet.set_fallDist_Col8(crate::gl!(berries.fallDist[8]) as u16);
    packet.set_fallDist_Col9(crate::gl!(berries.fallDist[9]) as u16);
    packet.set_berryId_Col0(crate::gl!(berries.ids[0]) as u16);
    packet.set_berryId_Col1(crate::gl!(berries.ids[1]) as u16);
    packet.set_berryId_Col2(crate::gl!(berries.ids[2]) as u16);
    packet.set_berryId_Col3(crate::gl!(berries.ids[3]) as u16);
    packet.set_berryId_Col4(crate::gl!(berries.ids[4]) as u16);
    packet.set_berryId_Col5(crate::gl!(berries.ids[5]) as u16);
    packet.set_berryId_Col6(crate::gl!(berries.ids[6]) as u16);
    packet.set_berryId_Col7(crate::gl!(berries.ids[7]) as u16);
    packet.set_berryId_Col8(crate::gl!(berries.ids[8]));
    packet.set_berryId_Col9(crate::gl!(berries.ids[9]));
    packet.set_pickState_Player1(crate::gl!(player1.pickState));
    packet.set_pickState_Player2(crate::gl!(player2.pickState));
    packet.set_pickState_Player3(crate::gl!(player3.pickState));
    packet.set_pickState_Player4(crate::gl!(player4.pickState));
    packet.set_pickState_Player5(crate::gl!(player5.pickState));
    packet.set_ateBerry_Player1(crate::gl!(player1.ateBerry));
    packet.set_ateBerry_Player2(crate::gl!(player2.ateBerry));
    packet.set_ateBerry_Player3(crate::gl!(player3.ateBerry));
    packet.set_ateBerry_Player4(crate::gl!(player4.ateBerry));
    packet.set_ateBerry_Player5(crate::gl!(player5.ateBerry));
    packet.set_missedBerry_Player1(crate::gl!(player1.missedBerry));
    packet.set_missedBerry_Player2(crate::gl!(player2.missedBerry));
    packet.set_missedBerry_Player3(crate::gl!(player3.missedBerry));
    packet.set_missedBerry_Player4(crate::gl!(player4.missedBerry));
    packet.set_missedBerry_Player5(crate::gl!(player5.missedBerry));
    packet.set_numGraySquares(numGraySquares);
    packet.set_berriesFalling(berriesFalling as u8);
    packet.set_allReadyToEnd(allReadyToEnd as u8);
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_GameState(
    playerId: u32,
    player: &crate::global::Global<DodrioGame_Player>,
    player1: &crate::global::Global<DodrioGame_PlayerCommData>,
    player2: &crate::global::Global<DodrioGame_PlayerCommData>,
    player3: &crate::global::Global<DodrioGame_PlayerCommData>,
    player4: &crate::global::Global<DodrioGame_PlayerCommData>,
    player5: &crate::global::Global<DodrioGame_PlayerCommData>,
    mut numGraySquares: crate::global::Loan<'_, u8>,
    mut berriesFalling: crate::global::Loan<'_, u32>,
    mut allReadyToEnd: crate::global::Loan<'_, u32>,
) -> u32 {
    let berries: &crate::global::Global<DodrioGame_Berries> = crate::gl!(&player.berries);
    if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    let packet: &crate::global::Global<GameStatePacket> =
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[0][1])).seen();
    if crate::gl!(packet.id) == PACKET_GAME_STATE {
        crate::gl!(berries.fallDist[0] = crate::gl!(packet.fallDist_Col0()));
        crate::gl!(berries.fallDist[1] = crate::gl!(packet.fallDist_Col1()));
        crate::gl!(berries.fallDist[2] = crate::gl!(packet.fallDist_Col2()) as u8);
        crate::gl!(berries.fallDist[3] = crate::gl!(packet.fallDist_Col3()) as u8);
        crate::gl!(berries.fallDist[4] = crate::gl!(packet.fallDist_Col4()) as u8);
        crate::gl!(berries.fallDist[5] = crate::gl!(packet.fallDist_Col5()) as u8);
        crate::gl!(berries.fallDist[6] = crate::gl!(packet.fallDist_Col6()) as u8);
        crate::gl!(berries.fallDist[7] = crate::gl!(packet.fallDist_Col7()) as u8);
        crate::gl!(berries.fallDist[8] = crate::gl!(packet.fallDist_Col8()) as u8);
        crate::gl!(berries.fallDist[9] = crate::gl!(packet.fallDist_Col9()) as u8);
        crate::gl!(berries.fallDist[10] = crate::gl!(packet.fallDist_Col0()));
        crate::gl!(berries.ids[0] = crate::gl!(packet.berryId_Col0()) as u8);
        crate::gl!(berries.ids[1] = crate::gl!(packet.berryId_Col1()) as u8);
        crate::gl!(berries.ids[2] = crate::gl!(packet.berryId_Col2()) as u8);
        crate::gl!(berries.ids[3] = crate::gl!(packet.berryId_Col3()) as u8);
        crate::gl!(berries.ids[4] = crate::gl!(packet.berryId_Col4()) as u8);
        crate::gl!(berries.ids[5] = crate::gl!(packet.berryId_Col5()) as u8);
        crate::gl!(berries.ids[6] = crate::gl!(packet.berryId_Col6()) as u8);
        crate::gl!(berries.ids[7] = crate::gl!(packet.berryId_Col7()) as u8);
        crate::gl!(berries.ids[8] = crate::gl!(packet.berryId_Col8()));
        crate::gl!(berries.ids[9] = crate::gl!(packet.berryId_Col9()));
        crate::gl!(berries.ids[10] = crate::gl!(packet.berryId_Col0()) as u8);
        crate::gl!(player1.pickState = crate::gl!(packet.pickState_Player1()));
        crate::gl!(player1.ateBerry = crate::gl!(packet.ateBerry_Player1()));
        crate::gl!(player1.missedBerry = crate::gl!(packet.missedBerry_Player1()));
        crate::gl!(player2.pickState = crate::gl!(packet.pickState_Player2()));
        crate::gl!(player2.ateBerry = crate::gl!(packet.ateBerry_Player2()));
        crate::gl!(player2.missedBerry = crate::gl!(packet.missedBerry_Player2()));
        crate::gl!(player3.pickState = crate::gl!(packet.pickState_Player3()));
        crate::gl!(player3.ateBerry = crate::gl!(packet.ateBerry_Player3()));
        crate::gl!(player3.missedBerry = crate::gl!(packet.missedBerry_Player3()));
        crate::gl!(player4.pickState = crate::gl!(packet.pickState_Player4()));
        crate::gl!(player4.ateBerry = crate::gl!(packet.ateBerry_Player4()));
        crate::gl!(player4.missedBerry = crate::gl!(packet.missedBerry_Player4()));
        crate::gl!(player5.pickState = crate::gl!(packet.pickState_Player5()));
        crate::gl!(player5.ateBerry = crate::gl!(packet.ateBerry_Player5()));
        crate::gl!(player5.missedBerry = crate::gl!(packet.missedBerry_Player5()));
        *numGraySquares = crate::gl!(packet.numGraySquares());
        *berriesFalling = crate::gl!(packet.berriesFalling()) as u32;
        *allReadyToEnd = crate::gl!(packet.allReadyToEnd()) as u32;
        return TRUE as u32;
    }
    FALSE as u32
}
fn SendPacket_PickState(pickState: u8) {
    let mut packet: PickStatePacket = zeroed();
    packet.id = PACKET_PICK_STATE;
    packet.pickState = pickState;
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_PickState(playerId: u32, mut pickState: crate::global::Loan<'_, u8>) -> u32 {
    if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    let packet: &crate::global::Global<PickStatePacket> =
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[playerId][1])).seen();
    if crate::gl!(packet.id) == PACKET_PICK_STATE {
        *pickState = crate::gl!(packet.pickState);
        return TRUE as u32;
    }
    FALSE as u32
}
fn SendPacket_ReadyToEnd(ready: u32) {
    let mut packet: ReadyToEndPacket = zeroed();
    packet.id = PACKET_READY_END;
    packet.ready = ready;
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_ReadyToEnd(playerId: u32) -> u32 {
    if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    let packet: &crate::global::Global<ReadyToEndPacket> =
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[playerId][1])).seen();
    if crate::gl!(packet.id) == PACKET_READY_END {
        return crate::gl!(packet.ready);
    }
    FALSE as u32
}
fn LoadDodrioGfx() {
    let ptr: crate::global::Loan<'_, u8> = AllocZeroed(0x3000);
    let mut normal: SpritePalette = zeroed();
    normal.data = crate::global::Rom::of(&*sDodrioNormal_Pal).link().cast();
    normal.tag = PALTAG_DODRIO_NORMAL;
    let mut shiny: SpritePalette = zeroed();
    shiny.data = crate::global::Rom::of(&*sDodrioShiny_Pal).link().cast();
    shiny.tag = PALTAG_DODRIO_SHINY;
    LZ77UnCompWram(crate::global::Link::first(&sDodrio_Gfx), ptr.cast());
    if !ptr.is_null() {
        let mut sheet: SpriteSheet = zeroed();
        sheet.data = ptr.cast();
        sheet.size = 0x3000;
        sheet.tag = GFXTAG_DODRIO;
        LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
        Free(ptr.cast());
    }
    LoadSpritePalette(crate::global::Loan::of(&mut normal));
    LoadSpritePalette(crate::global::Loan::of(&mut shiny));
}
fn CreateDodrioSprite(
    monInfo: &crate::global::Global<DodrioGame_MonInfo>,
    playerId: u8,
    id: u8,
    numPlayers: u8,
) {
    let mut template: SpriteTemplate = zeroed();
    template.tileTag = GFXTAG_DODRIO;
    template.paletteTag = crate::gl!(monInfo.isShiny) as u16;
    template.oam = crate::global::Rom::of(&*sOamData_Dodrio);
    template.anims = crate::global::Rom::of(&sAnims_Dodrio[0]);
    template.images = crate::global::Rom::NULL;
    template.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    template.callback = Some(SpriteCB_Dodrio);
    crate::gl!(sDodrioSpriteIds[id] = crate::global::Link::<u16>::alloc_zeroed(4));
    *crate::gl!(sDodrioSpriteIds[id]) = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const template)
        },
        GetDodrioXPos(playerId, numPlayers),
        136,
        3,
    ) as u16;
    SetDodrioInvisibility(TRUE, id);
}
pub(crate) fn SpriteCB_Dodrio(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {}
        1 => {
            DoDodrioMissedAnim(sprite);
        }
        2 => {
            DoDodrioIntroAnim(sprite);
        }
        _ => {}
    }
}
fn StartDodrioMissedAnim(unused: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i0 = *{
            let gl_i0 = GetMultiplayerId();
            crate::gl!(sDodrioSpriteIds[gl_i0])
        };
        crate::gl!(&gSprites[gl_i0])
    };
    crate::gl!(sprite.data[sState] = 1);
    crate::gl!(sprite.data[sTimer] = 0);
    crate::gl!(sprite.data[sUnused1] = 0);
    crate::gl!(sprite.data[sUnused2] = 0);
    crate::gl!(sprite.data[sUnused3] = 0);
}
fn StartDodrioIntroAnim(unused: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i1 = *{
            let gl_i1 = GetMultiplayerId();
            crate::gl!(sDodrioSpriteIds[gl_i1])
        };
        crate::gl!(&gSprites[gl_i1])
    };
    crate::gl!(sprite.data[sState] = 2);
    crate::gl!(sprite.data[sTimer] = 0);
    crate::gl!(sprite.data[sUnused1] = 0);
    crate::gl!(sprite.data[sUnused2] = 0);
    crate::gl!(sprite.data[sUnused3] = 0);
}
fn DoDodrioMissedAnim(sprite: &crate::global::Global<Sprite>) -> u32 {
    let mut x: i8 = 0;
    let state: u8 = (({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) / 2
        % 4) as u8;
    if crate::gl!(sprite.data[sTimer]) >= 3 {
        match state {
            1 | 2 => {
                x = -1;
            }
            _ => {
                x = 1;
            }
        }
        crate::gl!(sprite.x += x as i16);
        if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) >= 40
        {
            crate::gl!(sprite.data[sState] = 0);
            crate::gl!(sprite.x = GetDodrioXPos(0, GetNumPlayers()));
        }
    }
    0
}
fn DoDodrioIntroAnim(sprite: &crate::global::Global<Sprite>) -> u32 {
    let mut pickState: u8 = (({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) / 13
        % 4) as u8;
    if crate::gl!(sprite.data[sTimer]) % 13 == 0 && pickState != PICK_NONE {
        PlaySE(SE_M_CHARM);
    }
    if crate::gl!(sprite.data[sTimer]) >= 104 {
        crate::gl!(sprite.data[sState] = 0);
        pickState = PICK_NONE;
    }
    SetDodrioAnim(GetMultiplayerId(), pickState);
    0
}
fn FreeDodrioSprites(numPlayers: u8) {
    for i in 0..numPlayers {
        let sprite: crate::global::Loan<'_, Sprite> = {
            let gl_i2 = *crate::gl!(sDodrioSpriteIds[i]);
            crate::global::Loan::to(crate::gl!(&gSprites[gl_i2]))
        };
        if !sprite.is_null() {
            DestroySpriteAndFreeResources(sprite.r());
        }
    }
}
fn SetDodrioInvisibility(invisible: u8, id: u8) {
    crate::gl!(gSprites[*crate::gl!(sDodrioSpriteIds[id])].set_invisible(invisible as u16));
}
fn SetAllDodrioInvisibility(invisible: u8, count: u8) {
    for i in 0..count {
        SetDodrioInvisibility(invisible, i);
    }
}
fn SetDodrioAnim(id: u8, pickState: u8) {
    StartSpriteAnim(
        {
            let gl_i3 = *crate::gl!(sDodrioSpriteIds[id]);
            crate::gl!(&gSprites[gl_i3])
        },
        pickState,
    );
}
pub(crate) fn SpriteCB_Status(sprite: &crate::global::Global<Sprite>) {}
fn InitStatusBarPos() {
    for i in 0..NUM_STATUS_SQUARES {
        let sprite: &crate::global::Global<Sprite> = {
            let gl_i4 = crate::gl!((sStatusBar.r()).spriteIds[i]);
            crate::gl!(&gSprites[gl_i4])
        };
        crate::gl!(sprite.x = i as i16 * 16 + 48);
        crate::gl!(sprite.y = -8 - i as i16 * 8);
        crate::gl!((sStatusBar.r()).entered[i] = FALSE);
    }
}
fn CreateStatusBarSprites() {
    let ptr: crate::global::Loan<'_, u8> = AllocZeroed(0x180);
    let mut pal: SpritePalette = zeroed();
    pal.data = crate::global::Rom::of(&*sStatus_Pal).link().cast();
    pal.tag = PALTAG_STATUS;
    LZ77UnCompWram(crate::global::Link::first(&sStatus_Gfx), ptr.cast());
    if !ptr.is_null() {
        let mut sheet: SpriteSheet = zeroed();
        sheet.data = ptr.cast();
        sheet.size = 0x180;
        sheet.tag = GFXTAG_STATUS;
        let mut template: SpriteTemplate = zeroed();
        template.tileTag = GFXTAG_STATUS;
        template.paletteTag = PALTAG_STATUS;
        template.oam = crate::global::Rom::of(&*sOamData_16x16_Priority0);
        template.anims = crate::global::Rom::of(&sAnims_StatusBar[0]);
        template.images = crate::global::Rom::NULL;
        template.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
        template.callback = Some(SpriteCB_Status);
        sStatusBar.alloc_zeroed(64);
        LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
        LoadSpritePalette(crate::global::Loan::of(&mut pal));
        for i in 0..NUM_STATUS_SQUARES {
            crate::gl!(
                (sStatusBar.r()).spriteIds[i] = CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const template)
                    },
                    i as i16 * 16 + 48,
                    -8 - i as i16 * 8,
                    0
                ) as u16
            );
        }
    }
    Free(ptr.cast());
}
fn FreeStatusBar() {
    for i in 0..NUM_STATUS_SQUARES {
        let sprite: crate::global::Loan<'_, Sprite> = {
            let gl_i5 = crate::gl!((sStatusBar.r()).spriteIds[i]);
            crate::global::Loan::to(crate::gl!(&gSprites[gl_i5]))
        };
        if !sprite.is_null() {
            DestroySpriteAndFreeResources(sprite.r());
        }
    }
    Free(sStatusBar.link().cast());
    sStatusBar.clear();
}
fn DoStatusBarIntro() -> u32 {
    let mut animActive: u32 = FALSE as u32;
    for i in 0..NUM_STATUS_SQUARES {
        'l1: {
            let sprite: &crate::global::Global<Sprite> = {
                let gl_i6 = crate::gl!((sStatusBar.r()).spriteIds[i]);
                crate::gl!(&gSprites[gl_i6])
            };
            crate::gl!((sStatusBar.r()).yChange[i] = 2);
            if crate::gl!((sStatusBar.r()).entered[i]) != 0 && crate::gl!(sprite.y) == 8 {
                break 'l1;
            }
            animActive = TRUE as u32;
            if crate::gl!(sprite.y) == 8 {
                if crate::gl!((sStatusBar.r()).entered[i]) != 0 {
                    break 'l1;
                }
                crate::gl!((sStatusBar.r()).entered[i] = TRUE);
                crate::gl!((sStatusBar.r()).yChange[i] = -16);
                PlaySE(SE_CLICK);
            }
            crate::gl!(sprite.y += crate::gl!((sStatusBar.r()).yChange[i]));
        }
    }
    if animActive != 0 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn UpdateStatusBarAnim(numEmpty: u8) {
    let mut i: u8 = 0;
    if numEmpty > NUM_STATUS_SQUARES {
        for i in 0..NUM_STATUS_SQUARES {
            StartSpriteAnim(
                {
                    let gl_i7 = crate::gl!((sStatusBar.r()).spriteIds[i]);
                    crate::gl!(&gSprites[gl_i7])
                },
                STATUS_GRAY,
            );
        }
    } else {
        i = 0;
        while (i as i32) < NUM_STATUS_SQUARES as i32 - numEmpty as i32 {
            if numEmpty > 6 {
                crate::gl!((sStatusBar.r()).flashTimer += numEmpty as u16 - 6);
                if crate::gl!((sStatusBar.r()).flashTimer) > 30 {
                    crate::gl!((sStatusBar.r()).flashTimer = 0);
                } else if crate::gl!((sStatusBar.r()).flashTimer) > 10 {
                    StartSpriteAnim(
                        {
                            let gl_i8 = crate::gl!((sStatusBar.r()).spriteIds[i]);
                            crate::gl!(&gSprites[gl_i8])
                        },
                        STATUS_RED,
                    );
                } else {
                    StartSpriteAnim(
                        {
                            let gl_i9 = crate::gl!((sStatusBar.r()).spriteIds[i]);
                            crate::gl!(&gSprites[gl_i9])
                        },
                        STATUS_YELLOW,
                    );
                }
            } else {
                StartSpriteAnim(
                    {
                        let gl_i10 = crate::gl!((sStatusBar.r()).spriteIds[i]);
                        crate::gl!(&gSprites[gl_i10])
                    },
                    STATUS_YELLOW,
                );
            }
            i += 1;
        }
        while i < NUM_STATUS_SQUARES {
            StartSpriteAnim(
                {
                    let gl_i11 = crate::gl!((sStatusBar.r()).spriteIds[i]);
                    crate::gl!(&gSprites[gl_i11])
                },
                STATUS_GRAY,
            );
            i += 1;
        }
    }
}
fn SetStatusBarInvisibility(invisible: u8) {
    for i in 0..NUM_STATUS_SQUARES {
        crate::gl!(
            gSprites[crate::gl!((sStatusBar.r()).spriteIds[i])].set_invisible(invisible as u16)
        );
    }
}
pub(crate) fn LoadBerryGfx() {
    let ptr: crate::global::Loan<'_, u8> = AllocZeroed(0x480);
    let mut pal: SpritePalette = zeroed();
    pal.data = crate::global::Rom::of(&*sBerries_Pal).link().cast();
    pal.tag = PALTAG_BERRIES;
    LZ77UnCompWram(crate::global::Link::first(&sBerries_Gfx), ptr.cast());
    if !ptr.is_null() {
        let mut sheet: SpriteSheet = zeroed();
        sheet.data = ptr.cast();
        sheet.size = 0x480;
        sheet.tag = GFXTAG_BERRIES;
        LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
    }
    LoadSpritePalette(crate::global::Loan::of(&mut pal));
    Free(ptr.cast());
}
pub(crate) fn CreateBerrySprites() {
    let mut x: i16 = 0;
    let mut berry: SpriteTemplate = zeroed();
    berry.tileTag = GFXTAG_BERRIES;
    berry.paletteTag = PALTAG_BERRIES;
    berry.oam = crate::global::Rom::of(&*sOamData_Berry);
    berry.anims = crate::global::Rom::of(&sAnims_Berry[0]);
    berry.images = crate::global::Rom::NULL;
    berry.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    berry.callback = Some(SpriteCallbackDummy);
    let mut berryIcon: SpriteTemplate = zeroed();
    berryIcon.tileTag = GFXTAG_BERRIES;
    berryIcon.paletteTag = PALTAG_BERRIES;
    berryIcon.oam = crate::global::Rom::of(&*sOamData_16x16_Priority0);
    berryIcon.anims = crate::global::Rom::of(&sAnims_Berry[0]);
    berryIcon.images = crate::global::Rom::NULL;
    berryIcon.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    berryIcon.callback = Some(SpriteCallbackDummy);
    let mut i: u8 = 0;
    while i < NUM_BERRY_COLUMNS {
        crate::gl!(sBerrySpriteIds[i] = crate::global::Link::<u16>::alloc_zeroed(4));
        x = i as i16 * 16;
        *crate::gl!(sBerrySpriteIds[i]) = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const berry)
            },
            x + i as i16 * 8,
            8,
            1,
        ) as u16;
        SetBerryInvisibility(i, TRUE);
        i += 1;
    }
    for i in 0..NUM_BERRY_TYPES {
        crate::gl!(sBerryIconSpriteIds[i] = crate::global::Link::<u16>::alloc_zeroed(4));
        if i == BERRY_MISSED {
            *crate::gl!(sBerryIconSpriteIds[i]) = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const berryIcon)
                },
                sBerryIconXCoords[i],
                49,
                0,
            ) as u16;
        } else {
            *crate::gl!(sBerryIconSpriteIds[i]) = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const berryIcon)
                },
                sBerryIconXCoords[i],
                52,
                0,
            ) as u16;
        }
        StartSpriteAnim(
            {
                let gl_i12 = *crate::gl!(sBerryIconSpriteIds[i]);
                crate::gl!(&gSprites[gl_i12])
            },
            i,
        );
    }
    SetBerryIconsInvisibility(TRUE);
}
fn FreeBerrySprites() {
    let mut sprite: crate::global::Loan<'_, Sprite> = crate::global::Link::NULL;
    let mut i: u8 = 0;
    while i < NUM_BERRY_COLUMNS {
        sprite = {
            let gl_i13 = *crate::gl!(sBerrySpriteIds[i]);
            crate::global::Loan::to(crate::gl!(&gSprites[gl_i13]))
        };
        if !sprite.is_null() {
            DestroySprite(sprite.r());
        }
        Free(crate::gl!(sBerrySpriteIds[i]).cast());
        crate::gl!(sBerrySpriteIds[i] = crate::global::Link::NULL);
        i += 1;
    }
    for i in 0..NUM_BERRY_TYPES {
        sprite = {
            let gl_i14 = *crate::gl!(sBerryIconSpriteIds[i]);
            crate::global::Loan::to(crate::gl!(&gSprites[gl_i14]))
        };
        if !sprite.is_null() {
            DestroySprite(sprite.r());
        }
        Free(crate::gl!(sBerryIconSpriteIds[i]).cast());
        crate::gl!(sBerryIconSpriteIds[i] = crate::global::Link::NULL);
    }
}
fn SetBerryInvisibility(id: u8, invisible: u8) {
    crate::gl!(gSprites[*crate::gl!(sBerrySpriteIds[id])].set_invisible(invisible as u16));
}
fn SetBerryIconsInvisibility(invisible: u8) {
    for i in 0..NUM_BERRY_TYPES {
        crate::gl!(gSprites[*crate::gl!(sBerryIconSpriteIds[i])].set_invisible(invisible as u16));
    }
}
fn SetBerryYPos(id: u8, y: u8) {
    {
        let gl_i15 = *crate::gl!(sBerrySpriteIds[id]);
        crate::gl!(gSprites[gl_i15].y = y as i16 * 8)
    };
}
fn SetBerryAnim(id: u16, animNum: u8) {
    StartSpriteAnim(
        {
            let gl_i16 = *crate::gl!(sBerrySpriteIds[id]);
            crate::gl!(&gSprites[gl_i16])
        },
        animNum,
    );
}
fn UnusedSetSpritePos(spriteId: u8) {
    crate::gl!(gSprites[spriteId].x = 20 * spriteId as i16 + 50);
    crate::gl!(gSprites[spriteId].y = 50);
}
pub(crate) fn SpriteCB_Cloud(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) != TRUE as i16 {
        for i in 0..NUM_CLOUDS {
            if ({
                *crate::gl!(sCloudSpriteIds[i]).at(1) += 1;
                *crate::gl!(sCloudSpriteIds[i]).at(1)
            }) > moveDelays_0[i] as u16
            {
                crate::gl!(sprite.x -= 1);
                *crate::gl!(sCloudSpriteIds[i]).at(1) = 0;
            }
        }
    }
}
pub(crate) fn CreateCloudSprites() {
    let ptr: crate::global::Loan<'_, u8> = AllocZeroed(0x400);
    let mut pal: SpritePalette = zeroed();
    pal.data = crate::global::Rom::of(&*sCloud_Pal).link().cast();
    pal.tag = PALTAG_CLOUD;
    LZ77UnCompWram(crate::global::Link::first(&sCloud_Gfx), ptr.cast());
    if !ptr.is_null() {
        let mut sheet: SpriteSheet = zeroed();
        sheet.data = ptr.cast();
        sheet.size = 0x400;
        sheet.tag = GFXTAG_CLOUD;
        let mut template: SpriteTemplate = zeroed();
        template.tileTag = GFXTAG_CLOUD;
        template.paletteTag = PALTAG_CLOUD;
        template.oam = crate::global::Rom::of(&*sOamData_Cloud);
        template.anims = crate::global::Rom::of(&sAnims_Cloud[0]);
        template.images = crate::global::Rom::NULL;
        template.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
        template.callback = Some(SpriteCB_Cloud);
        LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
        LoadSpritePalette(crate::global::Loan::of(&mut pal));
        for i in 0..NUM_CLOUDS {
            crate::gl!(sCloudSpriteIds[i] = crate::global::Link::<u16>::alloc_zeroed(4));
            *crate::gl!(sCloudSpriteIds[i]) = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const template)
                },
                sCloudStartCoords[i][0],
                sCloudStartCoords[i][1],
                4,
            ) as u16;
        }
    }
    Free(ptr.cast());
}
fn ResetCloudPos() {
    for i in 0..NUM_CLOUDS {
        let sprite: &crate::global::Global<Sprite> = {
            let gl_i17 = *crate::gl!(sCloudSpriteIds[i]);
            crate::gl!(&gSprites[gl_i17])
        };
        crate::gl!(sprite.data[1] = TRUE as i16);
        crate::gl!(sprite.x = sCloudStartCoords[i][0]);
        crate::gl!(sprite.y = sCloudStartCoords[i][1]);
    }
}
fn StartCloudMovement() {
    for i in 0..NUM_CLOUDS {
        let sprite: &crate::global::Global<Sprite> = {
            let gl_i18 = *crate::gl!(sCloudSpriteIds[i]);
            crate::gl!(&gSprites[gl_i18])
        };
        crate::gl!(sprite.data[1] = FALSE as i16);
    }
}
fn FreeCloudSprites() {
    for i in 0..NUM_CLOUDS {
        let sprite: crate::global::Loan<'_, Sprite> = {
            let gl_i19 = *crate::gl!(sCloudSpriteIds[i]);
            crate::global::Loan::to(crate::gl!(&gSprites[gl_i19]))
        };
        if !sprite.is_null() {
            DestroySprite(sprite.r());
        }
        Free(crate::gl!(sCloudSpriteIds[i]).cast());
        crate::gl!(sCloudSpriteIds[i] = crate::global::Link::NULL);
    }
}
fn SetCloudInvisibility(invisible: u8) {
    for i in 0..NUM_CLOUDS {
        crate::gl!(gSprites[*crate::gl!(sCloudSpriteIds[i])].set_invisible(invisible as u16));
    }
}
fn GetDodrioXPos(playerId: u8, numPlayers: u8) -> i16 {
    let mut x: i16 = 0;
    match numPlayers {
        1 => {
            x = 15;
        }
        2 => match playerId {
            0 => {
                x = 12;
            }
            1 => {
                x = 18;
            }
            _ => {}
        },
        3 => match playerId {
            0 => {
                x = 15;
            }
            1 => {
                x = 21;
            }
            2 => {
                x = 9;
            }
            _ => {}
        },
        4 => match playerId {
            0 => {
                x = 12;
            }
            1 => {
                x = 18;
            }
            2 => {
                x = 24;
            }
            3 => {
                x = 6;
            }
            _ => {}
        },
        5 => match playerId {
            0 => {
                x = 15;
            }
            1 => {
                x = 21;
            }
            2 => {
                x = 27;
            }
            3 => {
                x = 3;
            }
            4 => {
                x = 9;
            }
            _ => {}
        },
        _ => {}
    }
    x * 8
}
fn ResetBerryAndStatusBarSprites() {
    for i in 0..NUM_BERRY_COLUMNS {
        SetBerryInvisibility(i, TRUE);
        SetBerryYPos(i, 1);
    }
    SetStatusBarInvisibility(FALSE);
}
fn LoadWindowFrameGfx(frameId: u8) {
    LoadBgTiles(
        BG_INTERFACE,
        ((*GetWindowFrameTilesPal(frameId)).tiles).cast(),
        0x120,
        1,
    );
    LoadPalette(((*GetWindowFrameTilesPal(frameId)).pal).cast(), 160, 32);
}
fn LoadUserWindowFrameGfx() {
    LoadUserWindowBorderGfx_(0, 0xA, 176);
}
fn ResetGfxState() {
    crate::gl!((sGfx.r()).finished = FALSE as u32);
    crate::gl!((sGfx.r()).state = 0);
    crate::gl!((sGfx.r()).loadState = 0);
    crate::gl!((sGfx.r()).cursorSelection = 0);
    crate::gl!((sGfx.r()).playAgainState = PLAY_AGAIN_NONE);
}
fn DrawYesNoMessageWindow(template: &crate::global::Global<WindowTemplate>) {
    let pal: u8 = 10;
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        1,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) - 1,
        1,
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        2,
        crate::gl!(template.tilemapLeft),
        crate::gl!(template.tilemapTop) - 1,
        crate::gl!(template.width),
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        3,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop) - 1,
        1,
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        4,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop),
        1,
        crate::gl!(template.height),
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        6,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop),
        1,
        crate::gl!(template.height),
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        7,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        1,
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        8,
        crate::gl!(template.tilemapLeft),
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        crate::gl!(template.width),
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        9,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        1,
        1,
        pal,
    );
}
fn DrawMessageWindow(template: &crate::global::Global<WindowTemplate>) {
    let pal: u8 = 11;
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        10,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) - 1,
        1,
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        11,
        crate::gl!(template.tilemapLeft),
        crate::gl!(template.tilemapTop) - 1,
        crate::gl!(template.width),
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        12,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop) - 1,
        1,
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        13,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop),
        1,
        crate::gl!(template.height),
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        15,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop),
        1,
        crate::gl!(template.height),
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        16,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        1,
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        17,
        crate::gl!(template.tilemapLeft),
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        crate::gl!(template.width),
        1,
        pal,
    );
    FillBgTilemapBufferRect(
        BG_INTERFACE,
        18,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        1,
        1,
        pal,
    );
}
fn InitGameGfx(ptr: crate::global::Ref<DodrioGame_Gfx>) {
    sGfx.follow(crate::global::Loan::to(ptr));
    crate::gl!((sGfx.r()).finished = FALSE as u32);
    crate::gl!((sGfx.r()).state = 0);
    crate::gl!((sGfx.r()).loadState = 0);
    crate::gl!((sGfx.r()).cursorSelection = 0);
    crate::gl!((sGfx.r()).playAgainState = PLAY_AGAIN_NONE);
    crate::gl!((sGfx.r()).taskId = CreateTask(Some(Task_TryRunGfxFunc), 3));
    SetGfxFunc(Some(LoadGfx));
}
fn FreeAllWindowBuffers_() {
    FreeAllWindowBuffers();
}
fn SetGfxFuncById(funcId: u8) {
    for i in 0..10u8 {
        if sGfxFuncs[i].id == funcId {
            SetGfxFunc(sGfxFuncs[i].func);
        }
    }
}
pub(crate) fn Task_TryRunGfxFunc(taskId: u8) {
    if crate::gl!((sGfx.r()).finished) == 0 {
        GetGfxFunc().unwrap_or_else(|| crate::c::missing())();
    }
}
pub(crate) fn LoadGfx() {
    match crate::gl!((sGfx.r()).state) {
        0 => {
            InitBgs();
            crate::gl!((sGfx.r()).state += 1);
        }
        1 => {
            if LoadBgGfx() == TRUE as u32 {
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        2 => {
            CopyToBgTilemapBuffer(
                BG_SCENERY,
                crate::global::Rom::of(&*sBg_Tilemap).link().cast(),
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                BG_TREE_LEFT,
                crate::global::Rom::of(&*sTreeBorderLeft_Tilemap)
                    .link()
                    .cast(),
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                BG_TREE_RIGHT,
                crate::global::Rom::of(&*sTreeBorderRight_Tilemap)
                    .link()
                    .cast(),
                0,
                0,
            );
            CopyBgTilemapBufferToVram(BG_SCENERY);
            CopyBgTilemapBufferToVram(BG_TREE_LEFT);
            CopyBgTilemapBufferToVram(BG_TREE_RIGHT);
            crate::gl!((sGfx.r()).state += 1);
        }
        3 => {
            ShowBg(BG_INTERFACE);
            ShowBg(BG_SCENERY);
            ShowBg(BG_TREE_LEFT);
            ShowBg(BG_TREE_RIGHT);
            crate::gl!((sGfx.r()).state += 1);
        }
        4 => {
            LoadWindowFrameGfx(
                crate::gl!((crate::save_blocks::save2()).optionsWindowFrameType()) as u8,
            );
            LoadUserWindowFrameGfx();
            crate::gl!((sGfx.r()).state += 1);
        }
        _ => {
            crate::gl!((sGfx.r()).finished = TRUE as u32);
        }
    }
}
pub(crate) fn ShowNames() {
    let mut numPlayers: u8 = 0;
    let mut playerId: u8 = 0;
    let mut colorsId: u8 = 0;
    let mut name: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut left: u32 = 0;
    let mut window: WindowTemplate = zeroed();
    let mut coords: crate::global::Loan<'_, WinCoords> = crate::global::Link::NULL;
    match crate::gl!((sGfx.r()).state) {
        0 => {
            numPlayers = GetNumPlayers();
            coords = sNameWindowCoords[numPlayers as i32 - 1];
            window.bg = BG_INTERFACE;
            window.width = 7;
            window.height = 2;
            window.paletteNum = 13;
            window.baseBlock = 0x13;
            for i in 0..numPlayers {
                colorsId = COLORID_GRAY;
                playerId = GetPlayerIdByPos(i);
                left = (56 - GetStringWidth(FONT_NORMAL, GetPlayerName(playerId), -1) as u32) / 2;
                window.tilemapLeft = (*coords).left;
                window.tilemapTop = (*coords).top;
                crate::gl!((sGfx.r()).windowIds[i] = AddWindow(&window) as u8);
                ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[i]));
                FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[i]), 17);
                if playerId == GetMultiplayerId() {
                    colorsId = COLORID_BLUE;
                }
                name = GetPlayerName(playerId);
                AddTextPrinterParameterized3(
                    crate::gl!((sGfx.r()).windowIds[i]),
                    FONT_NORMAL,
                    left as u8,
                    1,
                    crate::global::Link::first(&sTextColorTable[colorsId]),
                    TEXT_SKIP_DRAW as i8,
                    name,
                );
                CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[i]), COPYWIN_GFX);
                window.baseBlock += 0xE;
                DrawMessageWindow(crate::global::lend(&mut window));
                coords = coords.at(1);
            }
            crate::gl!((sGfx.r()).state += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                numPlayers = GetNumPlayers();
                for i in 0..numPlayers {
                    PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[i]));
                }
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        _ => {
            if ({
                crate::gl!((sGfx.r()).state += 1);
                crate::gl!((sGfx.r()).state)
            }) > 180
            {
                numPlayers = GetNumPlayers();
                for i in 0..numPlayers {
                    ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[i]));
                    RemoveWindow(crate::gl!((sGfx.r()).windowIds[i]));
                }
                FillBgTilemapBufferRect_Palette0(
                    BG_INTERFACE,
                    0,
                    0,
                    0,
                    DISPLAY_TILE_WIDTH,
                    DISPLAY_TILE_HEIGHT,
                );
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sGfx.r()).finished = TRUE as u32);
            }
        }
    }
}
fn PrintRankedScores(numPlayers_: u8) {
    let mut ranking: u8 = 0;
    let mut rankedPlayers: u8 = 0;
    let numPlayers: u8 = numPlayers_;
    let mut name: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut numWidth: u32 = 0;
    let mut numString: CArray<u8, 32> = zeroed();
    let mut playersByRanking: CArray<u8, 5> = CArray([0, 1, 2, 3, 4]);
    let mut temp: DodrioGame_ScoreResults = zeroed();
    let mut scoreResults: CArray<DodrioGame_ScoreResults, 5> = zeroed();
    let mut i: u8 = 0;
    while i < numPlayers {
        playersByRanking[i] = i;
        GetScoreResults(crate::global::lend(&mut temp), i);
        scoreResults[i] = temp;
        i += 1;
    }
    if GetHighestScore() != 0 {
        loop {
            for i in 0..numPlayers {
                if scoreResults[i].ranking == ranking {
                    playersByRanking[rankedPlayers] = i;
                    rankedPlayers += 1;
                }
            }
            ranking = rankedPlayers;
            if rankedPlayers >= numPlayers {
                break;
            }
        }
    }
    i = 0;
    while i < numPlayers {
        if scoreResults[i].score == 0 {
            scoreResults[i].ranking = numPlayers - 1;
        }
        i += 1;
    }
    let x: u32 = 216
        - GetStringWidth(
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_SpacePoints),
            0,
        ) as u32;
    for i in 0..numPlayers {
        let mut colorsId: u8 = COLORID_GRAY;
        let playerId: u8 = playersByRanking[i];
        let points: u32 = scoreResults[playerId].score;
        AddTextPrinterParameterized(
            crate::gl!((sGfx.r()).windowIds[1]),
            FONT_NORMAL,
            sRankingTexts[scoreResults[playerId].ranking],
            8,
            sRankingYCoords[i] as u8,
            TEXT_SKIP_DRAW,
            None,
        );
        if playerId == GetMultiplayerId() {
            colorsId = COLORID_BLUE;
        }
        name = GetPlayerName(playerId);
        AddTextPrinterParameterized3(
            crate::gl!((sGfx.r()).windowIds[1]),
            FONT_NORMAL,
            28,
            sRankingYCoords[i] as u8,
            crate::global::Link::first(&sTextColorTable[colorsId]),
            TEXT_SKIP_DRAW as i8,
            name,
        );
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                crate::global::Link::new(numString.as_mut_ptr())
            },
            points as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            7,
        );
        numWidth = GetStringWidth(
            FONT_NORMAL,
            unsafe {
                /* SAFETY: a local, which `GetStringWidth` doesn't keep. */
                crate::global::Link::new(numString.as_mut_ptr())
            },
            -1,
        ) as u32;
        AddTextPrinterParameterized(
            crate::gl!((sGfx.r()).windowIds[1]),
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(numString.as_mut_ptr())
            },
            x as u8 - numWidth as u8,
            sRankingYCoords[i] as u8,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            crate::gl!((sGfx.r()).windowIds[1]),
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_SpacePoints),
            x as u8,
            sRankingYCoords[i] as u8,
            TEXT_SKIP_DRAW,
            None,
        );
    }
}
pub(crate) fn ShowResults() {
    let mut prizeState: u8 = 0;
    let numPlayers: u8 = GetNumPlayers();
    let mut name: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut strWidth: u32 = 0;
    let mut x: u32 = 0;
    match crate::gl!((sGfx.r()).state) {
        0 => {
            SetScoreResults();
            crate::gl!((sGfx.r()).timer = 0);
            crate::gl!((sGfx.r()).state += 1);
        }
        1 => {
            crate::gl!((sGfx.r()).windowIds[0] = AddWindow(&sWindowTemplates_Results[0]) as u8);
            crate::gl!((sGfx.r()).windowIds[1] = AddWindow(&sWindowTemplates_Results[1]) as u8);
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            DrawMessageWindow(
                crate::global::Rom::of(&sWindowTemplates_Results[0])
                    .link()
                    .r(),
            );
            DrawMessageWindow(
                crate::global::Rom::of(&sWindowTemplates_Results[1])
                    .link()
                    .r(),
            );
            crate::gl!((sGfx.r()).state += 1);
        }
        2 => {
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[0]), 17);
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[1]), 17);
            strWidth = GetStringWidth(
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_BerryPickingResults),
                -1,
            ) as u32;
            x = (224 - strWidth) / 2;
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[0]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_BerryPickingResults),
                x as u8,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_10P30P50P50P),
                68,
                17,
                TEXT_SKIP_DRAW,
                None,
            );
            for i in 0..numPlayers {
                let mut colorsId: u8 = COLORID_GRAY;
                if i == GetMultiplayerId() {
                    colorsId = COLORID_BLUE;
                }
                name = GetPlayerName(i);
                AddTextPrinterParameterized3(
                    crate::gl!((sGfx.r()).windowIds[1]),
                    FONT_NORMAL,
                    0,
                    sResultsYCoords[i] as u8,
                    crate::global::Link::first(&sTextColorTable[colorsId]),
                    TEXT_SKIP_DRAW as i8,
                    name,
                );
                for j in 0..4u8 {
                    let berriesPicked: u16 = Min(GetBerryResult(i, j) as u32, MAX_BERRIES) as u16;
                    let maxBerriesPicked: u16 = Min(GetHighestBerryResult(j), MAX_BERRIES) as u16;
                    ConvertIntToDecimalStringN(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        berriesPicked as i32,
                        STR_CONV_MODE_LEFT_ALIGN,
                        4,
                    );
                    let width: u32 = GetStringWidth(
                        FONT_NORMAL,
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        -1,
                    ) as u32;
                    if maxBerriesPicked == berriesPicked && maxBerriesPicked != 0 {
                        AddTextPrinterParameterized3(
                            crate::gl!((sGfx.r()).windowIds[1]),
                            FONT_NORMAL,
                            sResultsXCoords[j] as u8 - width as u8,
                            sResultsYCoords[i] as u8,
                            crate::global::Link::first(&sTextColorTable[1]),
                            TEXT_SKIP_DRAW as i8,
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        );
                    } else {
                        AddTextPrinterParameterized(
                            crate::gl!((sGfx.r()).windowIds[1]),
                            FONT_NORMAL,
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            sResultsXCoords[j] as u8 - width as u8,
                            sResultsYCoords[i] as u8,
                            TEXT_SKIP_DRAW,
                            None,
                        );
                    }
                }
            }
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[0]), COPYWIN_GFX);
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[1]), COPYWIN_GFX);
            crate::gl!((sGfx.r()).state += 1);
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            SetBerryIconsInvisibility(FALSE);
            crate::gl!((sGfx.r()).state += 1);
        }
        4 => {
            if ({
                crate::gl!((sGfx.r()).timer += 1);
                crate::gl!((sGfx.r()).timer)
            }) >= 30
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            {
                crate::gl!((sGfx.r()).timer = 0);
                PlaySE(SE_SELECT);
                SetBerryIconsInvisibility(TRUE);
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        5 => {
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[0]), 17);
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[1]), 17);
            strWidth = GetStringWidth(
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_AnnouncingRankings),
                -1,
            ) as u32;
            x = (224 - strWidth) / 2;
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[0]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_AnnouncingRankings),
                x as u8,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            crate::gl!((sGfx.r()).state += 1);
        }
        6 => {
            PrintRankedScores(numPlayers);
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[0]), COPYWIN_GFX);
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[1]), COPYWIN_GFX);
            crate::gl!((sGfx.r()).state += 1);
        }
        7 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).state += 1);
        }
        8 => {
            if ({
                crate::gl!((sGfx.r()).timer += 1);
                crate::gl!((sGfx.r()).timer)
            }) >= 30
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            {
                crate::gl!((sGfx.r()).timer = 0);
                PlaySE(SE_SELECT);
                if GetHighestScore() < PRIZE_SCORE {
                    crate::gl!((sGfx.r()).state = 127);
                } else {
                    StopMapMusic();
                    crate::gl!((sGfx.r()).state += 1);
                }
                FillBgTilemapBufferRect_Palette0(BG_INTERFACE, 0, 0, 5, DISPLAY_TILE_WIDTH, 15);
                RemoveWindow(crate::gl!((sGfx.r()).windowIds[1]));
                crate::gl!((sGfx.r()).windowIds[1] = AddWindow(&*sWindowTemplate_Prize) as u8);
                ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
                DrawMessageWindow(crate::global::Rom::of(&*sWindowTemplate_Prize).link().r());
            }
        }
        9 => {
            PlayNewMapMusic(MUS_LEVEL_UP);
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[0]), 17);
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[1]), 17);
            strWidth = GetStringWidth(
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_AnnouncingPrizes),
                -1,
            ) as u32;
            x = (224 - strWidth) / 2;
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[0]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_AnnouncingPrizes),
                x as u8,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            DynamicPlaceholderTextUtil_Reset();
            CopyItemName(
                GetPrizeItemId(),
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(
                0,
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            DynamicPlaceholderTextUtil_ExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_FirstPlacePrize),
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            prizeState = TryGivePrize();
            if prizeState != PRIZE_RECEIVED && prizeState != NO_PRIZE {
                DynamicPlaceholderTextUtil_Reset();
                CopyItemName(
                    GetPrizeItemId(),
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                );
                DynamicPlaceholderTextUtil_SetPlaceholderPtr(
                    0,
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                );
                if prizeState == PRIZE_NO_ROOM {
                    DynamicPlaceholderTextUtil_ExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Link::table(&crate::data::strings::gText_CantHoldAnyMore),
                    );
                } else if prizeState == PRIZE_FILLED_BAG {
                    DynamicPlaceholderTextUtil_ExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Link::table(&crate::data::strings::gText_FilledStorageSpace),
                    );
                }
                AddTextPrinterParameterized(
                    crate::gl!((sGfx.r()).windowIds[1]),
                    FONT_NORMAL,
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    0,
                    41,
                    TEXT_SKIP_DRAW,
                    None,
                );
            }
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[0]), COPYWIN_GFX);
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[1]), COPYWIN_GFX);
            crate::gl!((sGfx.r()).state += 1);
        }
        10 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            FadeOutAndFadeInNewMapMusic(MUS_RG_VICTORY_WILD, 20, 10);
            crate::gl!((sGfx.r()).state += 1);
        }
        11 => {
            if ({
                crate::gl!((sGfx.r()).timer += 1);
                crate::gl!((sGfx.r()).timer)
            }) >= 30
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            {
                crate::gl!((sGfx.r()).timer = 0);
                PlaySE(SE_SELECT);
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        _ => {
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            RemoveWindow(crate::gl!((sGfx.r()).windowIds[0]));
            RemoveWindow(crate::gl!((sGfx.r()).windowIds[1]));
            FillBgTilemapBufferRect_Palette0(
                BG_INTERFACE,
                0,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).finished = TRUE as u32);
        }
    }
}
pub(crate) fn Msg_WantToPlayAgain() {
    let mut y: u8 = 0;
    match crate::gl!((sGfx.r()).state) {
        0 => {
            crate::gl!((sGfx.r()).windowIds[0] = AddWindow(&sWindowTemplates_PlayAgain[0]) as u8);
            crate::gl!((sGfx.r()).windowIds[1] = AddWindow(&sWindowTemplates_PlayAgain[1]) as u8);
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            DrawMessageWindow(
                crate::global::Rom::of(&sWindowTemplates_PlayAgain[0])
                    .link()
                    .r(),
            );
            DrawYesNoMessageWindow(
                crate::global::Rom::of(&sWindowTemplates_PlayAgain[1])
                    .link()
                    .r(),
            );
            crate::gl!((sGfx.r()).state += 1);
            crate::gl!((sGfx.r()).cursorSelection = PLAY_AGAIN_NONE);
            crate::gl!((sGfx.r()).playAgainState = PLAY_AGAIN_NONE);
        }
        1 => {
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[0]), 17);
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[1]), 17);
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[0]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_WantToPlayAgain),
                0,
                5,
                TEXT_SKIP_DRAW,
                None,
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_Yes),
                8,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_No),
                8,
                17,
                TEXT_SKIP_DRAW,
                None,
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[0]), COPYWIN_GFX);
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[1]), COPYWIN_GFX);
            crate::gl!((sGfx.r()).state += 1);
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).state += 1);
        }
        3 => {
            y = crate::gl!((sGfx.r()).cursorSelection);
            if y == PLAY_AGAIN_NONE {
                y = PLAY_AGAIN_YES;
            }
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[1]), 17);
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_Yes),
                8,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_No),
                8,
                17,
                TEXT_SKIP_DRAW,
                None,
            );
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[1]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
                0,
                (y - 1) * 16 + 1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[1]), COPYWIN_FULL);
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                PlaySE(SE_SELECT);
                if crate::gl!((sGfx.r()).cursorSelection) == PLAY_AGAIN_NONE {
                    crate::gl!((sGfx.r()).cursorSelection = PLAY_AGAIN_YES);
                }
                crate::gl!((sGfx.r()).state += 1);
            } else if crate::gl!(gMain.newKeys) as i32 & 192 != 0 {
                PlaySE(SE_SELECT);
                match crate::gl!((sGfx.r()).cursorSelection) {
                    PLAY_AGAIN_NONE => {
                        crate::gl!((sGfx.r()).cursorSelection = PLAY_AGAIN_NO);
                    }
                    PLAY_AGAIN_YES => {
                        crate::gl!((sGfx.r()).cursorSelection = PLAY_AGAIN_NO);
                    }
                    PLAY_AGAIN_NO => {
                        crate::gl!((sGfx.r()).cursorSelection = PLAY_AGAIN_YES);
                    }
                    _ => {}
                }
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                PlaySE(SE_SELECT);
                crate::gl!((sGfx.r()).cursorSelection = PLAY_AGAIN_NO);
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        _ => {
            crate::gl!((sGfx.r()).playAgainState = crate::gl!((sGfx.r()).cursorSelection));
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[1]));
            RemoveWindow(crate::gl!((sGfx.r()).windowIds[0]));
            RemoveWindow(crate::gl!((sGfx.r()).windowIds[1]));
            FillBgTilemapBufferRect_Palette0(
                BG_INTERFACE,
                0,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).finished = TRUE as u32);
        }
    }
}
pub(crate) fn Msg_SavingDontTurnOff() {
    match crate::gl!((sGfx.r()).state) {
        0 => {
            DrawDialogueFrame(0, 0);
            AddTextPrinterParameterized2(
                0,
                FONT_NORMAL,
                crate::label!(gText_SavingDontTurnOffPower).link(),
                0,
                None,
                TEXT_COLOR_DARK_GRAY,
                TEXT_COLOR_WHITE,
                TEXT_COLOR_LIGHT_GRAY,
            );
            crate::gl!((sGfx.r()).state += 1);
        }
        1 => {
            CopyWindowToVram(0, COPYWIN_FULL);
            crate::gl!((sGfx.r()).state += 1);
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                CreateTask(Some(Task_LinkFullSave), 0);
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        3 => {
            if FuncIsActiveTask(Some(Task_LinkFullSave)) == 0 {
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        _ => {
            FillBgTilemapBufferRect_Palette0(
                BG_INTERFACE,
                0,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).finished = TRUE as u32);
        }
    }
}
pub(crate) fn Msg_CommunicationStandby() {
    match crate::gl!((sGfx.r()).state) {
        0 => {
            crate::gl!((sGfx.r()).windowIds[0] = AddWindow(&*sWindowTemplate_CommStandby) as u8);
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            DrawMessageWindow(
                crate::global::Rom::of(&*sWindowTemplate_CommStandby)
                    .link()
                    .r(),
            );
            crate::gl!((sGfx.r()).state += 1);
        }
        1 => {
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[0]), 17);
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[0]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_CommunicationStandby3),
                0,
                5,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[0]), COPYWIN_GFX);
            crate::gl!((sGfx.r()).state += 1);
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).state += 1);
        }
        _ => {
            crate::gl!((sGfx.r()).finished = TRUE as u32);
        }
    }
}
pub(crate) fn EraseMessage() {
    ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
    RemoveWindow(crate::gl!((sGfx.r()).windowIds[0]));
    FillBgTilemapBufferRect_Palette0(
        BG_INTERFACE,
        0,
        0,
        0,
        DISPLAY_TILE_WIDTH,
        DISPLAY_TILE_HEIGHT,
    );
    CopyBgTilemapBufferToVram(BG_INTERFACE);
    crate::gl!((sGfx.r()).finished = TRUE as u32);
}
pub(crate) fn Msg_SomeoneDroppedOut() {
    match crate::gl!((sGfx.r()).state) {
        0 => {
            crate::gl!((sGfx.r()).windowIds[0] = AddWindow(&*sWindowTemplate_DroppedOut) as u8);
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            DrawMessageWindow(
                crate::global::Rom::of(&*sWindowTemplate_DroppedOut)
                    .link()
                    .r(),
            );
            crate::gl!((sGfx.r()).state += 1);
            crate::gl!((sGfx.r()).timer = 0);
            crate::gl!((sGfx.r()).cursorSelection = 0);
            crate::gl!((sGfx.r()).playAgainState = PLAY_AGAIN_NONE);
        }
        1 => {
            FillWindowPixelBuffer(crate::gl!((sGfx.r()).windowIds[0]), 17);
            AddTextPrinterParameterized(
                crate::gl!((sGfx.r()).windowIds[0]),
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_SomeoneDroppedOut),
                0,
                5,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(crate::gl!((sGfx.r()).windowIds[0]), COPYWIN_GFX);
            crate::gl!((sGfx.r()).state += 1);
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).state += 1);
        }
        3 => {
            if ({
                crate::gl!((sGfx.r()).timer += 1);
                crate::gl!((sGfx.r()).timer)
            }) >= 120
            {
                crate::gl!((sGfx.r()).state += 1);
            }
        }
        _ => {
            crate::gl!((sGfx.r()).playAgainState = PLAY_AGAIN_DROPPED);
            ClearWindowTilemap(crate::gl!((sGfx.r()).windowIds[0]));
            RemoveWindow(crate::gl!((sGfx.r()).windowIds[0]));
            FillBgTilemapBufferRect_Palette0(
                BG_INTERFACE,
                0,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sGfx.r()).finished = TRUE as u32);
        }
    }
}
pub(crate) fn StopGfxFuncs() {
    DestroyTask(crate::gl!((sGfx.r()).taskId));
    crate::gl!((sGfx.r()).finished = TRUE as u32);
}
pub(crate) fn GfxIdle() {}
fn SetGfxFunc(func: Option<fn()>) {
    crate::gl!((sGfx.r()).state = 0);
    crate::gl!((sGfx.r()).finished = FALSE as u32);
    crate::gl!((sGfx.r()).func = func);
}
fn GetGfxFunc() -> Option<fn()> {
    crate::gl!((sGfx.r()).func)
}
fn IsGfxFuncActive() -> u32 {
    if crate::gl!((sGfx.r()).finished) == TRUE as u32 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetPlayAgainState() -> u8 {
    crate::gl!((sGfx.r()).playAgainState)
}
fn InitBgs() {
    {
        let mut _dest: crate::global::Loan<'_, u8> =
            { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
        let mut _size: u32 = VRAM_SIZE;
        loop {
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            dmaRegs.at(2).write_volatile(0x81000800);
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
            _dest = _dest.cast::<u8>().at(4096).cast();
            _size -= 0x1000;
            if _size <= 0x1000 {
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                break;
            }
        }
    }
    {
        {
            let mut _dest: crate::global::Loan<'_, u32> =
                crate::global::Link::<u32>::video((OAM as i32 as usize as *mut c_void) as usize);
            let mut _size: u32 = OAM_SIZE;
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                            (dmaRegs.at(2)).write_volatile(0x85000000 | (_size / 4));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
    }
    {
        {
            let mut _dest: crate::global::Loan<'_, u16> =
                crate::global::Link::<u16>::video((PLTT as i32 as usize as *mut c_void) as usize);
            let mut _size: u32 = PLTT_SIZE;
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                            (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
    }
    SetGpuReg(0x0, 0);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    InitStandardTextBoxWindows();
    InitTextBoxGfxAndPrinters();
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    SetBgTilemapBuffer(
        BG_SCENERY,
        crate::global::Loan::to(crate::gl!(&(sGfx.r()).tilemapBuffers[0][0])).cast(),
    );
    SetBgTilemapBuffer(
        BG_TREE_LEFT,
        crate::global::Loan::to(crate::gl!(&(sGfx.r()).tilemapBuffers[1][0])).cast(),
    );
    SetBgTilemapBuffer(
        BG_TREE_RIGHT,
        crate::global::Loan::to(crate::gl!(&(sGfx.r()).tilemapBuffers[2][0])).cast(),
    );
}
fn LoadBgGfx() -> u32 {
    match crate::gl!((sGfx.r()).loadState) {
        0 => {
            LoadPalette(crate::global::Rom::of(&*sBg_Pal).link().cast(), 0, 64);
        }
        1 => {
            ResetTempTileDataBuffers();
        }
        2 => {
            DecompressAndCopyTileDataToVram(
                BG_SCENERY,
                crate::global::Rom::of(&*sBg_Gfx).link().cast(),
                0,
                0,
                0,
            );
        }
        3 => {
            DecompressAndCopyTileDataToVram(
                BG_TREE_LEFT,
                crate::global::Rom::of(&*sTreeBorder_Gfx).link().cast(),
                0,
                0,
                0,
            );
        }
        4 => {
            if FreeTempTileDataBuffersIfPossible() == TRUE {
                return FALSE as u32;
            }
        }
        5 => {
            LoadPalette((GetTextWindowPalette(3)).cast(), 208, 32);
        }
        _ => {
            crate::gl!((sGfx.r()).loadState = 0);
            return TRUE as u32;
        }
    }
    crate::gl!((sGfx.r()).loadState += 1);
    FALSE as u32
}
