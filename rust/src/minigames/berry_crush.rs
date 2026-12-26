//! Translated from `src/berry_crush.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::berry_powder::{GetBerryPowder, GiveBerryPowder};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, HideBg,
    ResetBgsAndClearDma3BusyFlags, ShowBg, UnsetBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::digit_obj_util::{
    DigitObjUtil_CreatePrinter, DigitObjUtil_DeletePrinter, DigitObjUtil_Free,
    DigitObjUtil_HideOrShow, DigitObjUtil_Init, DigitObjUtil_PrintNumOn,
};
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::item::{HasAtLeastOneBerry, RemoveBagItem};
use crate::item_menu::{ChooseBerryForMachine, gSpecialVar_ItemId};
use crate::link::{
    GetBlockReceivedStatus, GetLinkPlayerCount, GetMultiplayerId, IsLinkTaskFinished,
    ResetBlockReceivedFlags, SendBlock, SetCloseLinkCallback, gLinkPlayers,
    gReceivedRemoteLinkPlayers, gWirelessCommType,
};
use crate::link::{gBlockRecvBuffer, gRecvCmds};
use crate::link_rfu_2::{ClearRecvCommands, Rfu_SendPacket, Rfu_SetLinkStandbyCallback, gRfu};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, DestroyWirelessStatusIndicatorSprite,
    LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::math_util::{
    MathUtil_Div16Shift, MathUtil_Div32, MathUtil_Mul16, MathUtil_Mul16Shift, MathUtil_Mul32,
};
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized3, AddTextPrinterParameterized4,
    ClearDialogWindowAndFrame, ClearStdWindowAndFrameToTransparent,
    DecompressAndCopyTileDataToVram, DisplayYesNoMenuDefaultYes, DrawDialogueFrame,
    DrawStdFrameWithCustomTileAndPalette, FreeTempTileDataBuffersIfPossible,
    InitStandardTextBoxWindows, InitTextBoxGfxAndPrinters, Menu_ProcessInputNoWrapClearOnChoose,
    ResetTempTileDataBuffers,
};
use crate::minigame_countdown::{IsMinigameCountdownRunning, StartMinigameCountdown};
use crate::overworld::{CB1_Overworld, CB2_ReturnToField, IncrementGameStat, SetMainCallback1};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, ResetPaletteFade, TransferPlttBuffer,
    UpdatePaletteFade, gPaletteFade,
};
use crate::random::Random;
use crate::save::Task_LinkFullSave;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::{PlayNewMapMusic, PlaySE};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeSpritePaletteByTag,
    FreeSpriteTilesByTag, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData,
    gReservedSpritePaletteCount, gSpriteCoordOffsetX, gSpriteCoordOffsetY,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, RunTasks};
use crate::task::{gTasks, task_set};
use crate::text::{IsTextPrinterActive, RunTextPrinters};
use crate::text_window::LoadUserWindowBorderGfx_;
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    GetWindowAttribute, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `AddCustomItemIconSprite` with this module's view of its types.
#[inline]
fn AddCustomItemIconSprite(
    a0: &crate::global::Global<SpriteTemplate>,
    a1: u16,
    a2: u16,
    a3: u16,
) -> u8 {
    crate::item_icon::AddCustomItemIconSprite(crate::global::View::of_cell(a0).cast(), a1, a2, a3)
}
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
/// `CopyToBgTilemapBufferRect` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBufferRect(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
) {
    {
        crate::bg::CopyToBgTilemapBufferRect(a0, a1.rom().cast(), a2, a3, a4, a5);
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
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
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
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const sX: usize = 0;
// Data tables (translate with cdata.py): sBitTable sSyncPressBonus sIntroOutroVibrationData sVibrationData sMessages sBgTemplates sTextColorTable sWindowTemplate_Rankings sWindowTemplates_PlayerNames sWindowTemplates_Results sResultsWindowHeights sPressingSpeedConversionTable sCrusherBase_Pal sEffects_Pal sTimerDigits_Pal sCrusherBase_Gfx sImpact_Gfx sSparkle_Gfx sTimerDigits_Gfx sCrusherTop_Tilemap sContainerCap_Tilemap sBg_Tilemap sPlayerIdToPosId sPlayerCoords sImpactCoords sSparkleCoords sPlayerBerrySpriteTags sSpriteSheets sSpritePals sAnim_CrusherBase sAnim_Impact_Small sAnim_Impact_Big sAnim_Sparkle_Small sAnim_Sparkle_Big sAnim_Timer sAnim_PlayerBerry sAffineAnim_PlayerBerry_0 sAffineAnim_PlayerBerry_1 sAnims_CrusherBase sAnims_Impact sAnims_Sparkle sAnims_Timer sAnims_PlayerBerry sAffineAnims_PlayerBerry sSpriteTemplate_CrusherBase sSpriteTemplate_Impact sSpriteTemplate_Sparkle sSpriteTemplate_Timer sSpriteTemplate_PlayerBerry sDigitObjTemplates sResultsTexts sBerryCrushCommands sSparkleThresholds sBigSparkleThresholds sReceivedPlayerBitmasks

/// `struct BerryCrushGame`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BerryCrushGame {
    pub exitCallback: Option<fn()>,
    pub cmdCallback: Option<fn(crate::global::Ref<BerryCrushGame>, crate::global::Link<u8>) -> u32>,
    pub localId: u8,
    pub playerCount: u8,
    pub taskId: u8,
    pub textSpeed: u8,
    pub cmdState: u8,
    pub unused: u8,
    pub nextCmd: u8,
    pub afterPalFadeCmd: u8,
    pub cmdTimer: u16,
    pub gameState: u16,
    pub playAgainState: u16,
    pub pressingSpeed: u16,
    pub targetAPresses: i16,
    pub totalAPresses: i16,
    pub powder: i32,
    pub targetDepth: i32,
    pub newDepth: u8,
    bits_37: u8,
    pub leaderTimer: u16,
    pub timer: u16,
    pub depth: i16,
    pub vibration: i16,
    pub bigSparkleCounter: i16,
    pub numBigSparkles: i16,
    pub numBigSparkleChecks: i16,
    pub sparkleCounter: i16,
    pub commandArgs: CArray<u8, 12>,
    pub sendCmd: CArray<u16, 6>,
    pub recvCmd: CArray<u16, 7>,
    pub localState: BerryCrushGame_LocalState,
    pub results: BerryCrushGame_Results,
    pub players: CArray<BerryCrushGame_Player, 5>,
    pub gfx: BerryCrushGame_Gfx,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushGame {}

impl BerryCrushGame {
    #[inline(always)]
    pub fn noRoomForPowder(&self) -> u8 {
        ((self.bits_37 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_noRoomForPowder(&mut self, v: u8) {
        self.bits_37 = (self.bits_37 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn newRecord(&self) -> u8 {
        ((self.bits_37 as u32 >> 1) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_newRecord(&mut self, v: u8) {
        self.bits_37 = (self.bits_37 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn playedSound(&self) -> u8 {
        ((self.bits_37 as u32 >> 2) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_playedSound(&mut self, v: u8) {
        self.bits_37 = (self.bits_37 & !(0x1 << 2)) | ((v & 0x1) << 2);
    }
    #[inline(always)]
    pub fn endGame(&self) -> u8 {
        ((self.bits_37 as u32 >> 3) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_endGame(&mut self, v: u8) {
        self.bits_37 = (self.bits_37 & !(0x1 << 3)) | ((v & 0x1) << 3);
    }
    #[inline(always)]
    pub fn bigSparkle(&self) -> u8 {
        ((self.bits_37 as u32 >> 4) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_bigSparkle(&mut self, v: u8) {
        self.bits_37 = (self.bits_37 & !(0x1 << 4)) | ((v & 0x1) << 4);
    }
    #[inline(always)]
    pub fn sparkleAmount(&self) -> u8 {
        ((self.bits_37 as u32 >> 5) & 0x7) as u8
    }
    #[inline(always)]
    pub fn set_sparkleAmount(&mut self, v: u8) {
        self.bits_37 = (self.bits_37 & !(0x7 << 5)) | ((v & 0x7) << 5);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for BerryCrushGame {}

unsafe impl Sync for BerryCrushGame {}

/// `struct BerryCrushGame_Gfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BerryCrushGame_Gfx {
    pub counter: u8,
    pub vibrationIdx: u8,
    pub numVibrations: u8,
    pub vibrating: u8,
    pub minutes: i16,
    pub secondsInt: i16,
    pub secondsFrac: i16,
    pub playerCoords: CArray<crate::global::Link<BerryCrushPlayerCoords>, 5>,
    pub coreSprite: crate::global::Link<Sprite>,
    pub impactSprites: CArray<crate::global::Link<Sprite>, 5>,
    pub berrySprites: CArray<crate::global::Link<Sprite>, 5>,
    pub sparkleSprites: CArray<crate::global::Link<Sprite>, 11>,
    pub timerSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub resultsState: u8,
    pub unused: u8,
    pub resultsWindowId: u8,
    pub nameWindowIds: CArray<u8, 5>,
    pub bgBuffers: CArray<CArray<u16, 2048>, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushGame_Gfx {}

unsafe impl Sync for BerryCrushGame_Gfx {}

/// `struct BerryCrushGame_LinkState`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BerryCrushGame_LinkState {
    pub rfuCmd: u16,
    pub sendFlag: u16,
    bits_4: u8,
    pub vibration: i8,
    pub depth: u16,
    pub timer: u16,
    pub inputFlags: u16,
    pub sparkleAmount: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushGame_LinkState {}

impl BerryCrushGame_LinkState {
    #[inline(always)]
    pub fn endGame(&self) -> u8 {
        ((self.bits_4 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_endGame(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn bigSparkle(&self) -> u8 {
        ((self.bits_4 as u32 >> 1) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_bigSparkle(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn pushedAButton(&self) -> u8 {
        ((self.bits_4 as u32 >> 2) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_pushedAButton(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1 << 2)) | ((v & 0x1) << 2);
    }
    #[inline(always)]
    pub fn playerPressedAFlags(&self) -> u8 {
        ((self.bits_4 as u32 >> 3) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_playerPressedAFlags(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1f << 3)) | ((v & 0x1f) << 3);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for BerryCrushGame_LinkState {}

unsafe impl Sync for BerryCrushGame_LinkState {}

/// `struct BerryCrushGame_Results`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BerryCrushGame_Results {
    pub powder: u32,
    pub time: u16,
    pub targetPressesPerSec: u16,
    pub silkiness: u16,
    pub totalAPresses: u16,
    pub stats: CArray<CArray<u16, 5>, 2>,
    pub playerIdsRanked: CArray<CArray<u8, 8>, 2>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushGame_Results {}

unsafe impl Sync for BerryCrushGame_Results {}

/// `struct BerryCrushPlayerCoords`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BerryCrushPlayerCoords {
    pub playerId: u8,
    pub windowGfxX: u8,
    pub windowGfxY: u8,
    pub impactXOffset: i16,
    pub impactYOffset: i16,
    pub berryXOffset: i16,
    pub berryXDest: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushPlayerCoords {}

unsafe impl Sync for BerryCrushPlayerCoords {}

/// `struct BerryCrushGame_LocalState`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BerryCrushGame_LocalState {
    pub sendFlag: u16,
    bits_2: u8,
    pub vibration: i8,
    pub depth: u16,
    pub timer: u16,
    pub inputFlags: u16,
    pub sparkleAmount: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushGame_LocalState {}

impl BerryCrushGame_LocalState {
    #[inline(always)]
    pub fn endGame(&self) -> u8 {
        ((self.bits_2 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_endGame(&mut self, v: u8) {
        self.bits_2 = (self.bits_2 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn bigSparkle(&self) -> u8 {
        ((self.bits_2 as u32 >> 1) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_bigSparkle(&mut self, v: u8) {
        self.bits_2 = (self.bits_2 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn pushedAButton(&self) -> u8 {
        ((self.bits_2 as u32 >> 2) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_pushedAButton(&mut self, v: u8) {
        self.bits_2 = (self.bits_2 & !(0x1 << 2)) | ((v & 0x1) << 2);
    }
    #[inline(always)]
    pub fn playerPressedAFlags(&self) -> u8 {
        ((self.bits_2 as u32 >> 3) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_playerPressedAFlags(&mut self, v: u8) {
        self.bits_2 = (self.bits_2 & !(0x1f << 3)) | ((v & 0x1f) << 3);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for BerryCrushGame_LocalState {}

unsafe impl Sync for BerryCrushGame_LocalState {}

/// `struct BerryCrushGame_Player`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BerryCrushGame_Player {
    pub name: CArray<u8, 12>,
    pub berryId: u16,
    pub inputTime: u16,
    pub neatInputStreak: u16,
    pub timeSincePrevInput: u16,
    pub maxNeatInputStreak: u16,
    pub numAPresses: u16,
    pub numSyncedAPresses: u16,
    pub timePressingA: u16,
    pub inputFlags: u8,
    pub inputState: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryCrushGame_Player {}

unsafe impl Sync for BerryCrushGame_Player {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<BerryCrushGame>() == 16832);
    assert!(offset_of!(BerryCrushGame, exitCallback) == 0);
    assert!(offset_of!(BerryCrushGame, cmdCallback) == 4);
    assert!(offset_of!(BerryCrushGame, localId) == 8);
    assert!(offset_of!(BerryCrushGame, playerCount) == 9);
    assert!(offset_of!(BerryCrushGame, taskId) == 10);
    assert!(offset_of!(BerryCrushGame, textSpeed) == 11);
    assert!(offset_of!(BerryCrushGame, cmdState) == 12);
    assert!(offset_of!(BerryCrushGame, unused) == 13);
    assert!(offset_of!(BerryCrushGame, nextCmd) == 14);
    assert!(offset_of!(BerryCrushGame, afterPalFadeCmd) == 15);
    assert!(offset_of!(BerryCrushGame, cmdTimer) == 16);
    assert!(offset_of!(BerryCrushGame, gameState) == 18);
    assert!(offset_of!(BerryCrushGame, playAgainState) == 20);
    assert!(offset_of!(BerryCrushGame, pressingSpeed) == 22);
    assert!(offset_of!(BerryCrushGame, targetAPresses) == 24);
    assert!(offset_of!(BerryCrushGame, totalAPresses) == 26);
    assert!(offset_of!(BerryCrushGame, powder) == 28);
    assert!(offset_of!(BerryCrushGame, targetDepth) == 32);
    assert!(offset_of!(BerryCrushGame, newDepth) == 36);
    assert!(offset_of!(BerryCrushGame, bits_37) == 37);
    assert!(offset_of!(BerryCrushGame, leaderTimer) == 38);
    assert!(offset_of!(BerryCrushGame, timer) == 40);
    assert!(offset_of!(BerryCrushGame, depth) == 42);
    assert!(offset_of!(BerryCrushGame, vibration) == 44);
    assert!(offset_of!(BerryCrushGame, bigSparkleCounter) == 46);
    assert!(offset_of!(BerryCrushGame, numBigSparkles) == 48);
    assert!(offset_of!(BerryCrushGame, numBigSparkleChecks) == 50);
    assert!(offset_of!(BerryCrushGame, sparkleCounter) == 52);
    assert!(offset_of!(BerryCrushGame, commandArgs) == 54);
    assert!(offset_of!(BerryCrushGame, sendCmd) == 66);
    assert!(offset_of!(BerryCrushGame, recvCmd) == 78);
    assert!(offset_of!(BerryCrushGame, localState) == 92);
    assert!(offset_of!(BerryCrushGame, results) == 104);
    assert!(offset_of!(BerryCrushGame, players) == 152);
    assert!(offset_of!(BerryCrushGame, gfx) == 312);
    assert!(size_of::<BerryCrushGame_Gfx>() == 16520);
    assert!(offset_of!(BerryCrushGame_Gfx, counter) == 0);
    assert!(offset_of!(BerryCrushGame_Gfx, vibrationIdx) == 1);
    assert!(offset_of!(BerryCrushGame_Gfx, numVibrations) == 2);
    assert!(offset_of!(BerryCrushGame_Gfx, vibrating) == 3);
    assert!(offset_of!(BerryCrushGame_Gfx, minutes) == 4);
    assert!(offset_of!(BerryCrushGame_Gfx, secondsInt) == 6);
    assert!(offset_of!(BerryCrushGame_Gfx, secondsFrac) == 8);
    assert!(offset_of!(BerryCrushGame_Gfx, playerCoords) == 12);
    assert!(offset_of!(BerryCrushGame_Gfx, coreSprite) == 32);
    assert!(offset_of!(BerryCrushGame_Gfx, impactSprites) == 36);
    assert!(offset_of!(BerryCrushGame_Gfx, berrySprites) == 56);
    assert!(offset_of!(BerryCrushGame_Gfx, sparkleSprites) == 76);
    assert!(offset_of!(BerryCrushGame_Gfx, timerSprites) == 120);
    assert!(offset_of!(BerryCrushGame_Gfx, resultsState) == 128);
    assert!(offset_of!(BerryCrushGame_Gfx, unused) == 129);
    assert!(offset_of!(BerryCrushGame_Gfx, resultsWindowId) == 130);
    assert!(offset_of!(BerryCrushGame_Gfx, nameWindowIds) == 131);
    assert!(offset_of!(BerryCrushGame_Gfx, bgBuffers) == 136);
    assert!(size_of::<BerryCrushGame_LinkState>() == 16);
    assert!(offset_of!(BerryCrushGame_LinkState, rfuCmd) == 0);
    assert!(offset_of!(BerryCrushGame_LinkState, sendFlag) == 2);
    assert!(offset_of!(BerryCrushGame_LinkState, bits_4) == 4);
    assert!(offset_of!(BerryCrushGame_LinkState, vibration) == 5);
    assert!(offset_of!(BerryCrushGame_LinkState, depth) == 6);
    assert!(offset_of!(BerryCrushGame_LinkState, timer) == 8);
    assert!(offset_of!(BerryCrushGame_LinkState, inputFlags) == 10);
    assert!(offset_of!(BerryCrushGame_LinkState, sparkleAmount) == 12);
    assert!(size_of::<BerryCrushGame_Results>() == 48);
    assert!(offset_of!(BerryCrushGame_Results, powder) == 0);
    assert!(offset_of!(BerryCrushGame_Results, time) == 4);
    assert!(offset_of!(BerryCrushGame_Results, targetPressesPerSec) == 6);
    assert!(offset_of!(BerryCrushGame_Results, silkiness) == 8);
    assert!(offset_of!(BerryCrushGame_Results, totalAPresses) == 10);
    assert!(offset_of!(BerryCrushGame_Results, stats) == 12);
    assert!(offset_of!(BerryCrushGame_Results, playerIdsRanked) == 32);
    assert!(size_of::<BerryCrushPlayerCoords>() == 12);
    assert!(offset_of!(BerryCrushPlayerCoords, playerId) == 0);
    assert!(offset_of!(BerryCrushPlayerCoords, windowGfxX) == 1);
    assert!(offset_of!(BerryCrushPlayerCoords, windowGfxY) == 2);
    assert!(offset_of!(BerryCrushPlayerCoords, impactXOffset) == 4);
    assert!(offset_of!(BerryCrushPlayerCoords, impactYOffset) == 6);
    assert!(offset_of!(BerryCrushPlayerCoords, berryXOffset) == 8);
    assert!(offset_of!(BerryCrushPlayerCoords, berryXDest) == 10);
    assert!(size_of::<BerryCrushGame_LocalState>() == 12);
    assert!(offset_of!(BerryCrushGame_LocalState, sendFlag) == 0);
    assert!(offset_of!(BerryCrushGame_LocalState, bits_2) == 2);
    assert!(offset_of!(BerryCrushGame_LocalState, vibration) == 3);
    assert!(offset_of!(BerryCrushGame_LocalState, depth) == 4);
    assert!(offset_of!(BerryCrushGame_LocalState, timer) == 6);
    assert!(offset_of!(BerryCrushGame_LocalState, inputFlags) == 8);
    assert!(offset_of!(BerryCrushGame_LocalState, sparkleAmount) == 10);
    assert!(size_of::<BerryCrushGame_Player>() == 32);
    assert!(offset_of!(BerryCrushGame_Player, name) == 0);
    assert!(offset_of!(BerryCrushGame_Player, berryId) == 12);
    assert!(offset_of!(BerryCrushGame_Player, inputTime) == 14);
    assert!(offset_of!(BerryCrushGame_Player, neatInputStreak) == 16);
    assert!(offset_of!(BerryCrushGame_Player, timeSincePrevInput) == 18);
    assert!(offset_of!(BerryCrushGame_Player, maxNeatInputStreak) == 20);
    assert!(offset_of!(BerryCrushGame_Player, numAPresses) == 22);
    assert!(offset_of!(BerryCrushGame_Player, numSyncedAPresses) == 24);
    assert!(offset_of!(BerryCrushGame_Player, timePressingA) == 26);
    assert!(offset_of!(BerryCrushGame_Player, inputFlags) == 28);
    assert!(offset_of!(BerryCrushGame_Player, inputState) == 29);
};

const CMD_ASK_PICK_BERRY: u16 = 7;
const CMD_ASK_PLAY_AGAIN: u16 = 20;
const CMD_CALC_RESULTS: u16 = 17;
const CMD_CLOSE_LINK: u16 = 24;
const CMD_COMM_PLAY_AGAIN: u8 = 21;
const CMD_COUNTDOWN: u16 = 12;
const CMD_DROP_BERRIES: u16 = 10;
const CMD_DROP_LID: u16 = 11;
const CMD_FADE: u8 = 1;
const CMD_FINISH_GAME: u16 = 15;
const CMD_HIDE_GAME: u16 = 5;
const CMD_NONE: u16 = 0;
const CMD_PICK_BERRY: u8 = 8;
const CMD_PLAY_AGAIN_NO: u16 = 23;
const CMD_PLAY_AGAIN_YES: u16 = 22;
const CMD_PLAY_GAME_LEADER: u16 = 13;
const CMD_PLAY_GAME_MEMBER: u16 = 14;
const CMD_PRINT_MSG: u16 = 3;
const CMD_QUIT: u8 = 25;
const CMD_READY_BEGIN: u8 = 6;
const CMD_SAVE: u8 = 19;
const CMD_SHOW_GAME: u16 = 4;
const CMD_SHOW_RESULTS: u16 = 18;
const CMD_TIMES_UP: u16 = 16;
const CMD_WAIT_BERRIES: u8 = 9;
const CMD_WAIT_FADE: u8 = 2;
const COLORID_BLACK: i32 = 1;
const COLORID_BLUE: u8 = 3;
const COLORID_GRAY: i32 = 0;
const COLORID_GREEN: u8 = 4;
const COLORID_LIGHT_GRAY: i32 = 2;
const COLORID_RED: i32 = 5;
const CRUSHER_START_Y: i16 = -104;
const F_INPUT_HIT_A: u16 = 1;
const F_INPUT_HIT_B: u8 = 2;
const F_INPUT_HIT_SYNC: i32 = 4;
const F_MOVE_HORIZ: i32 = 32768;
const F_MSG_CLEAR: u8 = 1;
const F_MSG_EXPAND: i32 = 2;
const GFXTAG_IMPACT: u16 = 2;
const GFXTAG_SPARKLE: u16 = 3;
const INPUT_FLAGS_PER_PLAYER: u32 = 3;
const INPUT_FLAG_MASK: u16 = 7;
const INPUT_STATE_HIT: u8 = 1;
const INPUT_STATE_HIT_SYNC: u8 = 2;
const INPUT_STATE_NONE: u8 = 0;
const MASK_TARGET_Y: i16 = 32767;
const MAX_TIME: u16 = 36000;
const MSG_COMM_STANDBY: u8 = 8;
const MSG_DROPPED: i32 = 6;
const MSG_NO_BERRIES: i32 = 5;
const MSG_PICK_BERRY: u8 = 0;
const MSG_PLAY_AGAIN: u8 = 4;
const MSG_POWDER: u8 = 2;
const MSG_TIMES_UP: u8 = 7;
const MSG_WAIT_PICK: u8 = 1;
const NUM_RANDOM_RESULTS_PAGES: i32 = 3;
const NUM_RESULTS_PAGES: i32 = 3;
const PALTAG_EFFECT: u16 = 2;
const PLAY_AGAIN_NO: u16 = 1;
const PLAY_AGAIN_NO_BERRIES: u16 = 3;
const PLAY_AGAIN_YES: u16 = 0;
const RESULTS_PAGE_COOPERATIVE: u8 = 1;
const RESULTS_PAGE_CRUSHING: u8 = 2;
const RESULTS_PAGE_NEATNESS: u8 = 0;
const RESULTS_PAGE_POWER: u8 = 2;
const RESULTS_PAGE_PRESSES: u8 = 0;
const RESULTS_PAGE_RANDOM: u8 = 1;
const RUN_CMD: u8 = 0;
const SCHEDULE_CMD: u8 = 1;
const SEND_GAME_STATE: u16 = 2;
const STATE_COUNTDOWN: u16 = 6;
const STATE_DROP_BERRIES: u16 = 4;
const STATE_DROP_LID: u16 = 5;
const STATE_FINISHED: u16 = 8;
const STATE_INIT: u16 = 1;
const STATE_PICK_BERRY: u16 = 3;
const STATE_PLAYING: u16 = 7;
const STATE_PLAY_AGAIN: u16 = 15;
const STATE_RESET: u16 = 2;
const STATE_RESULTS_CRUSHING: u16 = 13;
const STATE_RESULTS_PRESSES: u16 = 11;
const STATE_RESULTS_RANDOM: u16 = 12;
const STATE_TIMES_UP: u16 = 9;
const TAG_COUNTDOWN: u16 = 4096;
const TAG_CRUSHER_BASE: u16 = 1;
const TAG_TIMER_DIGITS: u16 = 4;

static sBerryCrushCommands: Table<
    CArray<Option<fn(crate::global::Ref<BerryCrushGame>, crate::global::Link<u8>) -> u32>, 26>,
> = Table((&raw const crate::data::berry_crush::sBerryCrushCommands).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::berry_crush::sBgTemplates).cast());
static sBg_Tilemap: Table<CArray<u8, 552>> =
    Table((&raw const crate::data::berry_crush::sBg_Tilemap).cast());
static sBigSparkleThresholds: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::berry_crush::sBigSparkleThresholds).cast());
static sBitTable: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::berry_crush::sBitTable).cast());
static sContainerCap_Tilemap: Table<CArray<u8, 408>> =
    Table((&raw const crate::data::berry_crush::sContainerCap_Tilemap).cast());
static sCrusherTop_Tilemap: Table<CArray<u8, 304>> =
    Table((&raw const crate::data::berry_crush::sCrusherTop_Tilemap).cast());
static sDigitObjTemplates: Table<CArray<DigitObjUtilTemplate, 3>> =
    Table((&raw const crate::data::berry_crush::sDigitObjTemplates).cast());
static sImpactCoords: Table<CArray<CArray<i8, 2>, 3>> =
    Table((&raw const crate::data::berry_crush::sImpactCoords).cast());
static sIntroOutroVibrationData: Table<CArray<CArray<i8, 7>, 5>> =
    Table((&raw const crate::data::berry_crush::sIntroOutroVibrationData).cast());
static sMessages: Table<CArray<crate::global::Link<u8>, 9>> =
    Table((&raw const crate::data::berry_crush::sMessages).cast());
static sPlayerBerrySpriteTags: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::berry_crush::sPlayerBerrySpriteTags).cast());
static sPlayerCoords: Table<CArray<BerryCrushPlayerCoords, 5>> =
    Table((&raw const crate::data::berry_crush::sPlayerCoords).cast());
static sPlayerIdToPosId: Table<CArray<CArray<u8, 5>, 4>> =
    Table((&raw const crate::data::berry_crush::sPlayerIdToPosId).cast());
static sPressingSpeedConversionTable: Table<CArray<u32, 8>> =
    Table((&raw const crate::data::berry_crush::sPressingSpeedConversionTable).cast());
static sReceivedPlayerBitmasks: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::berry_crush::sReceivedPlayerBitmasks).cast());
static sResultsTexts: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::berry_crush::sResultsTexts).cast());
static sResultsWindowHeights: Table<CArray<CArray<u8, 4>, 2>> =
    Table((&raw const crate::data::berry_crush::sResultsWindowHeights).cast());
static sSparkleCoords: Table<CArray<CArray<i8, 2>, 11>> =
    Table((&raw const crate::data::berry_crush::sSparkleCoords).cast());
static sSparkleThresholds: Table<CArray<CArray<u8, 4>, 4>> =
    Table((&raw const crate::data::berry_crush::sSparkleThresholds).cast());
static sSpritePals: Table<CArray<SpritePalette, 4>> =
    Table((&raw const crate::data::berry_crush::sSpritePals).cast());
static sSpriteSheets: Table<CArray<CompressedSpriteSheet, 5>> =
    Table((&raw const crate::data::berry_crush::sSpriteSheets).cast());
static sSpriteTemplate_CrusherBase: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_crush::sSpriteTemplate_CrusherBase).cast());
static sSpriteTemplate_Impact: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_crush::sSpriteTemplate_Impact).cast());
static sSpriteTemplate_PlayerBerry: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_crush::sSpriteTemplate_PlayerBerry).cast());
static sSpriteTemplate_Sparkle: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_crush::sSpriteTemplate_Sparkle).cast());
static sSpriteTemplate_Timer: Table<SpriteTemplate> =
    Table((&raw const crate::data::berry_crush::sSpriteTemplate_Timer).cast());
static sSyncPressBonus: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::berry_crush::sSyncPressBonus).cast());
static sTextColorTable: Table<CArray<CArray<u8, 3>, 6>> =
    Table((&raw const crate::data::berry_crush::sTextColorTable).cast());
static sVibrationData: Table<CArray<CArray<u8, 4>, 5>> =
    Table((&raw const crate::data::berry_crush::sVibrationData).cast());
static sWindowTemplate_Rankings: Table<WindowTemplate> =
    Table((&raw const crate::data::berry_crush::sWindowTemplate_Rankings).cast());
static sWindowTemplates_PlayerNames: Table<CArray<WindowTemplate, 6>> =
    Table((&raw const crate::data::berry_crush::sWindowTemplates_PlayerNames).cast());
static sWindowTemplates_Results: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::berry_crush::sWindowTemplates_Results).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGame: crate::global::Slot<BerryCrushGame> = crate::global::Slot::new();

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
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

fn GetBerryCrushGame() -> crate::global::Link<BerryCrushGame> {
    sGame.link()
}
fn QuitBerryCrush(mut exitCallback: Option<fn()>) -> u32 {
    if sGame.link().is_null() {
        return 2;
    }
    if exitCallback.is_none() {
        exitCallback = crate::gl!((sGame.r()).exitCallback);
    }
    DestroyTask(crate::gl!((sGame.r()).taskId));
    Free(sGame.link().cast());
    sGame.clear();
    SetMainCallback2(exitCallback);
    if exitCallback == Some(CB2_ReturnToField as fn()) {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_autoScroll(TRUE);
        PlayNewMapMusic(MUS_POKE_CENTER);
        SetMainCallback1(Some(CB1_Overworld));
    }
    0
}
pub fn StartBerryCrush(exitCallback: Option<fn()>) {
    if gReceivedRemoteLinkPlayers.get() == 0 || gWirelessCommType.get() == 0 {
        SetMainCallback2(exitCallback);
        crate::gl!(gRfu.errorParam0 = 0);
        crate::gl!(gRfu.errorParam1 = 0);
        crate::gl!(&gRfu.errorState).write_volatile(RFU_ERROR_STATE_OCCURRED);
        return;
    }
    let playerCount: u8 = GetLinkPlayerCount();
    let multiplayerId: u8 = GetMultiplayerId();
    if playerCount < 2 || multiplayerId >= playerCount {
        SetMainCallback2(exitCallback);
        crate::gl!(gRfu.errorParam0 = 0);
        crate::gl!(gRfu.errorParam1 = 0);
        crate::gl!(&gRfu.errorState).write_volatile(RFU_ERROR_STATE_OCCURRED);
        return;
    }
    sGame.alloc_zeroed(16832);
    if sGame.link().is_null() {
        SetMainCallback2(exitCallback);
        crate::gl!(gRfu.errorParam0 = 0);
        crate::gl!(gRfu.errorParam1 = 0);
        crate::gl!(&gRfu.errorState).write_volatile(RFU_ERROR_STATE_OCCURRED);
        return;
    }
    crate::gl!((sGame.r()).exitCallback = exitCallback);
    crate::gl!((sGame.r()).localId = multiplayerId);
    crate::gl!((sGame.r()).playerCount = playerCount);
    SetNamesAndTextSpeed(sGame.r());
    crate::gl!((sGame.r()).gameState = STATE_INIT);
    crate::gl!((sGame.r()).nextCmd = CMD_FADE);
    crate::gl!((sGame.r()).afterPalFadeCmd = CMD_READY_BEGIN);
    SetPaletteFadeArgs(
        crate::global::Loan::to(crate::gl!(&(sGame.r()).commandArgs[0])),
        TRUE,
        PALETTES_ALL,
        0,
        16,
        0,
        0,
    );
    RunOrScheduleCommand(
        CMD_SHOW_GAME,
        1,
        crate::global::Loan::to(crate::gl!(&(sGame.r()).commandArgs[0])),
    );
    SetMainCallback2(Some(MainCB));
    crate::gl!((sGame.r()).taskId = CreateTask(Some(MainTask), 8));
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_autoScroll(FALSE);
}
pub(crate) fn GetBerryFromBag() {
    if gSpecialVar_ItemId.get() < ITEM_CHERI_BERRY || gSpecialVar_ItemId.get() > 176 {
        gSpecialVar_ItemId.set(ITEM_CHERI_BERRY);
    } else {
        RemoveBagItem(gSpecialVar_ItemId.get(), 1);
    }
    crate::gl!(
        (sGame.r()).players[crate::gl!((sGame.r()).localId)].berryId =
            gSpecialVar_ItemId.get() - ITEM_CHERI_BERRY
    );
    crate::gl!((sGame.r()).nextCmd = CMD_FADE);
    crate::gl!((sGame.r()).afterPalFadeCmd = CMD_WAIT_BERRIES);
    SetPaletteFadeArgs(
        crate::global::Loan::to(crate::gl!(&(sGame.r()).commandArgs[0])),
        0,
        PALETTES_ALL,
        0,
        16,
        0,
        0,
    );
    RunOrScheduleCommand(
        CMD_SHOW_GAME,
        1,
        crate::global::Loan::to(crate::gl!(&(sGame.r()).commandArgs[0])),
    );
    crate::gl!((sGame.r()).taskId = CreateTask(Some(MainTask), 8));
    SetMainCallback2(Some(MainCB));
}
pub(crate) fn ChooseBerry() {
    DestroyTask(crate::gl!((sGame.r()).taskId));
    ChooseBerryForMachine(Some(GetBerryFromBag));
}
fn BerryCrush_SetVBlankCB() {
    SetVBlankCallback(Some(VBlankCB));
}
fn BerryCrush_InitVBlankCB() {
    SetVBlankCallback(None);
}
fn SaveResults() {
    let mut time: u32 = 0;
    time = crate::gl!((sGame.r()).results.time) as u32;
    time = (time as i32 as u32) << 8;
    time = MathUtil_Div32(time as i32, 15360) as u32;
    let mut presses: u32 = crate::gl!((sGame.r()).results.totalAPresses) as u32;
    presses = (presses as i32 as u32) << 8;
    presses = MathUtil_Div32(presses as i32, time as i32) as u32 & 0xFFFF;
    crate::gl!((sGame.r()).pressingSpeed = presses as u16);
    match crate::gl!((sGame.r()).playerCount) {
        2 => {
            if crate::gl!((sGame.r()).pressingSpeed)
                > crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[0])
            {
                crate::gl!((sGame.r()).set_newRecord(TRUE));
                crate::gl!(
                    (crate::save_blocks::save2()).berryCrush.pressingSpeeds[0] =
                        crate::gl!((sGame.r()).pressingSpeed)
                );
            }
        }
        3 => {
            if crate::gl!((sGame.r()).pressingSpeed)
                > crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[1])
            {
                crate::gl!((sGame.r()).set_newRecord(TRUE));
                crate::gl!(
                    (crate::save_blocks::save2()).berryCrush.pressingSpeeds[1] =
                        crate::gl!((sGame.r()).pressingSpeed)
                );
            }
        }
        4 => {
            if crate::gl!((sGame.r()).pressingSpeed)
                > crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[2])
            {
                crate::gl!((sGame.r()).set_newRecord(TRUE));
                crate::gl!(
                    (crate::save_blocks::save2()).berryCrush.pressingSpeeds[2] =
                        crate::gl!((sGame.r()).pressingSpeed)
                );
            }
        }
        5 if crate::gl!((sGame.r()).pressingSpeed)
            > crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[3]) =>
        {
            crate::gl!((sGame.r()).set_newRecord(TRUE));
            crate::gl!(
                (crate::save_blocks::save2()).berryCrush.pressingSpeeds[3] =
                    crate::gl!((sGame.r()).pressingSpeed)
            );
        }
        _ => {}
    }
    crate::gl!((sGame.r()).powder = crate::gl!((sGame.r()).results.powder) as i32);
    if GiveBerryPowder(crate::gl!((sGame.r()).powder) as u32) != 0 {
        return;
    }
    crate::gl!((sGame.r()).set_noRoomForPowder(TRUE));
}
pub(crate) fn VBlankCB() {
    TransferPlttBuffer();
    LoadOam();
    ProcessSpriteCopyRequests();
}
pub(crate) fn MainCB() {
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
}
pub(crate) fn MainTask(taskId: u8) {
    if crate::gl!((sGame.r()).cmdCallback).is_some() {
        crate::gl!((sGame.r()).cmdCallback).unwrap_or_else(|| crate::c::missing())(
            sGame.r(),
            crate::global::Loan::to(crate::gl!(&(sGame.r()).commandArgs[0])),
        );
    }
    UpdateGame(sGame.r());
}
fn SetNamesAndTextSpeed(game: &crate::global::Global<BerryCrushGame>) {
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&game.players[i].name[0])),
            crate::global::Loan::to(crate::gl!(&gLinkPlayers[i].name[0])),
        );
        i += 1;
    }
    while i < MAX_RFU_PLAYERS as u8 {
        crate::c::fill(
            crate::global::Loan::to(crate::gl!(&game.players[i].name[0])).cast::<u8>(),
            1,
            PLAYER_NAME_LENGTH as u32,
        );
        crate::gl!(game.players[i].name[7] = EOS);
        i += 1;
    }
    match crate::gl!((crate::save_blocks::save2()).optionsTextSpeed()) {
        OPTIONS_TEXT_SPEED_SLOW => {
            crate::gl!(game.textSpeed = 8);
        }
        OPTIONS_TEXT_SPEED_MID => {
            crate::gl!(game.textSpeed = 4);
        }
        OPTIONS_TEXT_SPEED_FAST => {
            crate::gl!(game.textSpeed = 1);
        }
        _ => {}
    }
}
fn ShowGameDisplay() -> i32 {
    let mut game: crate::global::Loan<'_, BerryCrushGame> = GetBerryCrushGame();
    if game.is_null() {
        return -1;
    }
    match (*game).cmdState {
        0 => {
            SetVBlankCallback(None);
            SetHBlankCallback(None);
            SetGpuReg(0x0, 0);
            ScanlineEffect_Stop();
            ResetTempTileDataBuffers();
        }
        1 => {
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::video(OAM as usize).cast(),
                        0x1000200,
                    );
                }
            }
            gReservedSpritePaletteCount.set(0);
            DigitObjUtil_Init(3);
        }
        2 => {
            ResetPaletteFade();
            ResetSpriteData();
            FreeAllSpritePalettes();
        }
        3 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
            SetBgTilemapBuffer(1, {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((*game).gfx.bgBuffers[0].as_mut_ptr() as *mut c_void).cast(),
                    )
                }
            });
            SetBgTilemapBuffer(2, {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((*game).gfx.bgBuffers[2].as_mut_ptr() as *mut c_void).cast(),
                    )
                }
            });
            SetBgTilemapBuffer(3, {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((*game).gfx.bgBuffers[3].as_mut_ptr() as *mut c_void).cast(),
                    )
                }
            });
            ChangeBgX(0, 0, BG_COORD_SET);
            ChangeBgY(0, 0, BG_COORD_SET);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        }
        4 => {
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 64);
            FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 32, 32);
        }
        5 => {
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            DecompressAndCopyTileDataToVram(
                1,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gBerryCrush_Crusher_Gfx,
                    )
                    .cast()
                },
                0,
                0,
                0,
            );
        }
        6 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return 0;
            }
            InitStandardTextBoxWindows();
            InitTextBoxGfxAndPrinters();
            CreatePlayerNameWindows(game.r());
            DrawPlayerNameWindows(game.r());
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
        }
        7 => {
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(
                        &crate::data::graphics::gBerryCrush_Crusher_Pal,
                    )
                    .cast()
                },
                0,
                384,
            );
            CopyToBgTilemapBuffer(
                1,
                crate::global::Rom::of(&*sCrusherTop_Tilemap).link().cast(),
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                2,
                crate::global::Rom::of(&*sContainerCap_Tilemap)
                    .link()
                    .cast(),
                0,
                0,
            );
            CopyToBgTilemapBuffer(3, crate::global::Rom::of(&*sBg_Tilemap).link().cast(), 0, 0);
            CopyPlayerNameWindowGfxToBg(game.r());
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
        }
        8 => {
            LoadWirelessStatusIndicatorSpriteGfx();
            CreateWirelessStatusIndicatorSprite(0, 0);
            CreateGameSprites(game.r());
            SetGpuReg(
                REG_OFFSET_BG1VOFS,
                (gSpriteCoordOffsetY.get() as u16).wrapping_neg(),
            );
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
        }
        9 => {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            BlendPalettes(PALETTES_ALL, 16, 0);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            SetGpuRegBits(REG_OFFSET_DISPCNT, 4160);
            BerryCrush_SetVBlankCB();
            (*game).cmdState = 0;
            return 1;
        }
        _ => {}
    }
    (*game).cmdState += 1;
    0
}
fn HideGameDisplay() -> i32 {
    let mut game: crate::global::Loan<'_, BerryCrushGame> = GetBerryCrushGame();
    if game.is_null() {
        return -1;
    }
    'l1: {
        let sw1: u8 = (*game).cmdState;
        let mut fall = false;
        if sw1 == 0 {
            Rfu_SetLinkStandbyCallback();
            break 'l1;
        }
        if sw1 == 1 {
            fall = true;
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
        }
        if fall || sw1 == 2 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            UpdatePaletteFade();
            break 'l1;
        }
        if sw1 == 3 {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            break 'l1;
        }
        if sw1 == 4 {
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 32, 32);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            break 'l1;
        }
        if sw1 == 5 {
            FreeAllWindowBuffers();
            HideBg(0);
            UnsetBgTilemapBuffer(0);
            HideBg(1);
            UnsetBgTilemapBuffer(1);
            HideBg(2);
            UnsetBgTilemapBuffer(2);
            HideBg(3);
            UnsetBgTilemapBuffer(3);
            ClearGpuRegBits(REG_OFFSET_DISPCNT, 4160);
            break 'l1;
        }
        if sw1 == 6 {
            DestroyWirelessStatusIndicatorSprite();
            DestroyGameSprites(game.r());
            DigitObjUtil_Free();
            break 'l1;
        }
        if sw1 == 7 {
            (*game).cmdState = 0;
            return 1;
        }
    }
    (*game).cmdState += 1;
    0
}
pub(crate) fn UpdateGame(game: &crate::global::Global<BerryCrushGame>) -> i32 {
    gSpriteCoordOffsetY.set(crate::gl!(game.depth) + crate::gl!(game.vibration));
    SetGpuReg(
        REG_OFFSET_BG1VOFS,
        (gSpriteCoordOffsetY.get() as u16).wrapping_neg(),
    );
    if crate::gl!(game.gameState) == STATE_PLAYING {
        PrintTimer(crate::gl!(&game.gfx), crate::gl!(game.timer));
    }
    0
}
fn ResetCrusherPos(game: &crate::global::Global<BerryCrushGame>) {
    crate::gl!(game.depth = CRUSHER_START_Y);
    crate::gl!(game.vibration = 0);
    gSpriteCoordOffsetX.set(0);
    gSpriteCoordOffsetY.set(CRUSHER_START_Y);
}
pub(crate) fn CreateBerrySprites(
    game: &crate::global::Global<BerryCrushGame>,
    gfx: &crate::global::Global<BerryCrushGame_Gfx>,
) {
    let mut spriteId: u8 = 0;
    let mut distance: i16 = 0;
    let mut var1: i16 = 0;
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    let mut speed: i16 = 0;
    let mut var2: u32 = 0;
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        spriteId = AddCustomItemIconSprite(
            crate::global::Rom::of(&*sSpriteTemplate_PlayerBerry)
                .link()
                .r(),
            sPlayerBerrySpriteTags[i],
            sPlayerBerrySpriteTags[i],
            crate::gl!(game.players[i].berryId) + ITEM_CHERI_BERRY,
        );
        crate::gl!(gfx.berrySprites[i] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
        (*crate::gl!(gfx.berrySprites[i])).oam.set_priority(3);
        (*crate::gl!(gfx.berrySprites[i])).set_affineAnimPaused(TRUE);
        (*crate::gl!(gfx.berrySprites[i])).x =
            (*crate::gl!(gfx.playerCoords[i])).berryXOffset + 120;
        (*crate::gl!(gfx.berrySprites[i])).y = -16;
        data = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((*crate::gl!(gfx.berrySprites[i])).data.as_mut_ptr())
        };
        speed = 512;
        *data.at(1) = speed;
        *data.at(2) = 32;
        *data.at(7) = 112;
        distance = (*crate::gl!(gfx.playerCoords[i])).berryXDest
            - (*crate::gl!(gfx.playerCoords[i])).berryXOffset;
        *data.at(6) = distance / 4;
        distance *= 128;
        var2 = speed as u32 + 32;
        var2 /= 2;
        var1 = MathUtil_Div16Shift(7, (63_f32 * 256_f32) as i16, var2 as i16);
        *data = (*crate::gl!(gfx.berrySprites[i])).x as u16 as i16 * 128;
        *data.at(3) = MathUtil_Div16Shift(7, distance, var1);
        var1 = MathUtil_Mul16Shift(7, var1, 85);
        *data.at(4) = 0;
        *data.at(5) = MathUtil_Div16Shift(7, (63_f32 * 256_f32) as i16, var1);
        *data.at(7) |= F_MOVE_HORIZ as i16;
        if (*crate::gl!(gfx.playerCoords[i])).berryXOffset < 0 {
            StartSpriteAffineAnim(crate::gl!(gfx.berrySprites[i]).r(), 1);
        }
        i += 1;
    }
}
pub(crate) fn SpriteCB_DropBerryIntoCrusher(sprite: &crate::global::Global<Sprite>) {
    let data: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(&sprite.data[0]));
    *data.at(1) += *data.at(2);
    crate::gl!(sprite.y2 += *data.at(1) >> 8);
    if *data.at(7) as i32 & F_MOVE_HORIZ != 0 {
        crate::gl!(sprite.data[sX] += *data.at(3));
        *data.at(4) += *data.at(5);
        crate::gl!(sprite.x2 = Sin(*data.at(4) >> 7, *data.at(6)));
        if *data.at(7) as i32 & F_MOVE_HORIZ != 0 && *data.at(4) >> 7 > 126 {
            crate::gl!(sprite.x2 = 0);
            *data.at(7) &= MASK_TARGET_Y;
        }
    }
    crate::gl!(sprite.x = *data >> 7);
    if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32
        >= *data.at(7) as i32 & MASK_TARGET_Y as i32
    {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        FreeSpriteOamMatrix(sprite);
        DestroySprite(sprite);
    }
}
fn BerryCrushFreeBerrySpriteGfx(
    game: &crate::global::Global<BerryCrushGame>,
    gfx: &crate::global::Global<BerryCrushGame_Gfx>,
) {
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        FreeSpritePaletteByTag(sPlayerBerrySpriteTags[i]);
        FreeSpriteTilesByTag(sPlayerBerrySpriteTags[i]);
        i += 1;
    }
}
fn UpdateInputEffects(
    game: &crate::global::Global<BerryCrushGame>,
    gfx: &crate::global::Global<BerryCrushGame_Gfx>,
) {
    let mut temp1: u16 = 0;
    let mut xModifier: u16 = 0;
    let mut numPlayersPressed: u8 = 0;
    let linkState: &crate::global::Global<BerryCrushGame_LinkState> =
        crate::global::Loan::to(crate::gl!(&game.recvCmd[0])).seen();
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        temp1 = shr_i32(
            crate::gl!(linkState.inputFlags) as i32,
            i as u32 * INPUT_FLAGS_PER_PLAYER,
        ) as u16;
        temp1 &= INPUT_FLAG_MASK;
        if temp1 != 0 {
            numPlayersPressed += 1;
            if temp1 as i32 & F_INPUT_HIT_SYNC != 0 {
                StartSpriteAnim(crate::gl!(gfx.impactSprites[i]).r(), 1);
            } else {
                StartSpriteAnim(crate::gl!(gfx.impactSprites[i]).r(), 0);
            }
            (*crate::gl!(gfx.impactSprites[i])).set_invisible(FALSE as u16);
            (*crate::gl!(gfx.impactSprites[i])).set_animPaused(FALSE);
            (*crate::gl!(gfx.impactSprites[i])).x2 =
                sImpactCoords[(temp1 % 4) as i32 - 1][0] as i16;
            (*crate::gl!(gfx.impactSprites[i])).y2 =
                sImpactCoords[(temp1 % 4) as i32 - 1][1] as i16;
        }
        i += 1;
    }
    if numPlayersPressed == 0 {
        crate::gl!(game.set_playedSound(FALSE));
    } else {
        temp1 = (crate::gl!(game.timer) as i32 % 3) as u8 as u16;
        xModifier = temp1;
        i = 0;
        while (i as i32) < crate::gl!(linkState.sparkleAmount) as i32 * 2 + 3 {
            if (*crate::gl!(gfx.sparkleSprites[i])).invisible() != 0 {
                (*crate::gl!(gfx.sparkleSprites[i])).callback = Some(SpriteCB_Sparkle_Init);
                (*crate::gl!(gfx.sparkleSprites[i])).x = sSparkleCoords[i][0] as i16 + 120;
                (*crate::gl!(gfx.sparkleSprites[i])).y =
                    sSparkleCoords[i][1] as i16 + 136 - temp1 as i16 * 4;
                (*crate::gl!(gfx.sparkleSprites[i])).x2 = sSparkleCoords[i][0] as i16
                    + div_i32(sSparkleCoords[i][0] as i32, xModifier as i32 * 4) as i16;
                (*crate::gl!(gfx.sparkleSprites[i])).y2 = sSparkleCoords[i][1] as i16;
                if crate::gl!(linkState.bigSparkle()) != 0 {
                    StartSpriteAnim(crate::gl!(gfx.sparkleSprites[i]).r(), 1);
                } else {
                    StartSpriteAnim(crate::gl!(gfx.sparkleSprites[i]).r(), 0);
                }
                temp1 += 1;
                if temp1 > 3 {
                    temp1 = 0;
                }
            }
            i += 1;
        }
        if crate::gl!(game.playedSound()) != 0 {
            crate::gl!(game.set_playedSound(FALSE));
        } else {
            if numPlayersPressed == 1 {
                PlaySE(SE_MUD_BALL);
            } else {
                PlaySE(SE_BREAKABLE_DOOR);
            }
            crate::gl!(game.set_playedSound(TRUE));
        }
    }
}
fn AreEffectsFinished(
    game: &crate::global::Global<BerryCrushGame>,
    gfx: &crate::global::Global<BerryCrushGame_Gfx>,
) -> u32 {
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        if (*crate::gl!(gfx.impactSprites[i])).invisible() == 0 {
            return FALSE as u32;
        }
        i += 1;
    }
    for i in 0..11u8 {
        if (*crate::gl!(gfx.sparkleSprites[i])).invisible() == 0 {
            return FALSE as u32;
        }
    }
    if crate::gl!(game.vibration) != 0 {
        crate::gl!(game.vibration = 0);
    }
    TRUE as u32
}
fn FramesToMinSec(gfx: &crate::global::Global<BerryCrushGame_Gfx>, frames: u16) {
    let mut fractionalFrames: u32 = 0;
    crate::gl!(gfx.minutes = (frames as i32 / 3600) as i16);
    crate::gl!(gfx.secondsInt = (frames as i32 % 3600 / 60) as i16);
    let r3: i16 = MathUtil_Mul16((frames as i32 % 60) as i16 * 256, 4);
    for i in 0..8u8 {
        if shr_i32(r3 as i32, 7 - i as u32) & 1 != 0 {
            fractionalFrames += sPressingSpeedConversionTable[i];
        }
    }
    crate::gl!(gfx.secondsFrac = (fractionalFrames / 0xf4240) as i16);
}
fn PrintTextCentered(windowId: u8, mut left: u8, colorId: u8, string: crate::global::Link<u8>) {
    left = left * 4 - (GetStringWidth(FONT_SHORT, string, -1) / 2) as u8;
    AddTextPrinterParameterized3(
        windowId,
        FONT_SHORT,
        left,
        0,
        crate::global::Link::first(&sTextColorTable[colorId]),
        0,
        string,
    );
}
fn PrintResultsText(game: crate::global::Ref<BerryCrushGame>, page: u8, sp14: u8, mut baseY: u8) {
    let mut j: u8 = 0;
    let mut playerId: u8 = 0;
    let mut ranking: u8 = 0;
    let mut x: i32 = 0;
    let mut stat: u8 = 0;
    let results: &crate::global::Global<BerryCrushGame_Results> = crate::gl!(&game.results);
    let mut xOffset: u32 = 0;
    baseY -= 16;
    if page == RESULTS_PAGE_CRUSHING {
        baseY -= 42;
    }
    let mut y: i32 = baseY as i32 - 14 * crate::gl!(game.playerCount) as i32;
    if y > 0 {
        y = y / 2 + 16;
    } else {
        y = 16;
    }
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        DynamicPlaceholderTextUtil_Reset();
        match page {
            RESULTS_PAGE_PRESSES => {
                playerId = crate::gl!(results.playerIdsRanked[page][i]);
                if i != 0
                    && crate::gl!(results.stats[page][i])
                        != crate::gl!(results.stats[page][i as i32 - 1])
                {
                    ranking = i;
                }
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::gl!(results.stats[page][i]) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    4,
                );
                StringAppend(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sResultsTexts[page],
                );
            }
            RESULTS_PAGE_RANDOM => {
                playerId = crate::gl!(results.playerIdsRanked[page][i]);
                if i != 0
                    && crate::gl!(results.stats[page][i])
                        != crate::gl!(results.stats[page][i as i32 - 1])
                {
                    ranking = i;
                }
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    (crate::gl!(results.stats[page][i]) >> 4) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    3,
                );
                xOffset = 0;
                stat = crate::gl!(results.stats[page][i]) as u8 & 15;
                for j in 0..4u8 {
                    if shr_i32(stat as i32, 3 - j as u32) & 1 != 0 {
                        xOffset += sPressingSpeedConversionTable[j];
                    }
                }
                stat = (xOffset / 0xf4240) as u8;
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    stat as i32,
                    STR_CONV_MODE_LEADING_ZEROS,
                    2,
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sResultsTexts[page],
                );
            }
            RESULTS_PAGE_CRUSHING => {
                playerId = i;
                ranking = i;
                j = crate::gl!(game.players[i].berryId) as u8;
                if j >= 44 {
                    j = 0;
                }
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::first(
                        &(*crate::c::view::<CArray<Berry, 0>, _>(&crate::data::berry::gBerries))[j]
                            .name,
                    ),
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sResultsTexts[page],
                );
            }
            _ => {}
        }
        x = GetStringRightAlignXOffset(
            FONT_SHORT as i32,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sp14 as i32 - 4,
        );
        AddTextPrinterParameterized3(
            crate::gl!(game.gfx.resultsWindowId),
            FONT_SHORT,
            x as u8,
            y as u8,
            crate::global::Link::first(&sTextColorTable[0]),
            0,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
        if playerId == crate::gl!(game.localId) {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Link::table(&crate::data::strings::gText_1DotBlueF700),
            );
        } else {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Link::table(&crate::data::strings::gText_1DotF700),
            );
        }
        crate::gl!(gStringVar3[0] = ranking + CHAR_1);
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            0,
            crate::global::Loan::to(crate::gl!(&game.players[playerId].name[0])),
        );
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        );
        AddTextPrinterParameterized3(
            crate::gl!(game.gfx.resultsWindowId),
            FONT_SHORT,
            4,
            y as u8,
            crate::global::Link::first(&sTextColorTable[0]),
            0,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
        y += 14;
        i += 1;
    }
}
fn PrintCrushingResults(game: &crate::global::Global<BerryCrushGame>) {
    let mut x: u8 = 0;
    let mut pressingSpeedFrac: u32 = 0;
    let results: &crate::global::Global<BerryCrushGame_Results> = crate::gl!(&game.results);
    let mut y: u8 =
        GetWindowAttribute(crate::gl!(game.gfx.resultsWindowId), WINDOW_HEIGHT) as u8 * 8 - 42;
    FramesToMinSec(crate::gl!(&game.gfx), crate::gl!(results.time));
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_TimeColon),
    );
    x = 176
        - GetStringWidth(
            FONT_SHORT,
            crate::global::Link::table(&crate::data::strings::gText_SpaceSec),
            -1,
        ) as u8;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_SpaceSec),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!(game.gfx.secondsInt) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::gl!(game.gfx.secondsFrac) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_XDotY2),
    );
    x -= GetStringWidth(
        FONT_SHORT,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        -1,
    ) as u8;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    x -= GetStringWidth(
        FONT_SHORT,
        crate::global::Link::table(&crate::data::strings::gText_SpaceMin),
        -1,
    ) as u8;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_SpaceMin),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!(game.gfx.minutes) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        1,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_StrVar1),
    );
    x -= GetStringWidth(
        FONT_SHORT,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        -1,
    ) as u8;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    y += 14;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        0,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_PressingSpeed),
    );
    x = 176
        - GetStringWidth(
            FONT_SHORT,
            crate::global::Link::table(&crate::data::strings::gText_TimesPerSec),
            -1,
        ) as u8;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_TimesPerSec),
    );
    for i in 0..8u8 {
        if shr_i32(crate::gl!(game.pressingSpeed) as u8 as i32, 7 - i as u32) & 1 != 0 {
            pressingSpeedFrac += crate::global::Link::first(&*sPressingSpeedConversionTable)
                .at(i)
                .read();
        }
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        (crate::gl!(game.pressingSpeed) >> 8) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        (pressingSpeedFrac / 0xf4240) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_XDotY3),
    );
    x -= GetStringWidth(
        FONT_SHORT,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        -1,
    ) as u8;
    if crate::gl!(game.newRecord()) != 0 {
        AddTextPrinterParameterized3(
            crate::gl!(game.gfx.resultsWindowId),
            FONT_SHORT,
            x,
            y,
            crate::global::Link::first(&sTextColorTable[5]),
            0,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
    } else {
        AddTextPrinterParameterized3(
            crate::gl!(game.gfx.resultsWindowId),
            FONT_SHORT,
            x,
            y,
            crate::global::Link::first(&sTextColorTable[0]),
            0,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
    }
    y += 14;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        0,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_Silkiness),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!(results.silkiness) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_Var1Percent),
    );
    x = 176
        - GetStringWidth(
            FONT_SHORT,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            -1,
        ) as u8;
    AddTextPrinterParameterized3(
        crate::gl!(game.gfx.resultsWindowId),
        FONT_SHORT,
        x,
        y,
        crate::global::Link::first(&sTextColorTable[0]),
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
}
fn OpenResultsWindow(
    game: crate::global::Ref<BerryCrushGame>,
    gfx: &crate::global::Global<BerryCrushGame_Gfx>,
) -> u32 {
    let mut playerCountIdx: u8 = 0;
    let mut template: WindowTemplate = zeroed();
    match crate::gl!(gfx.resultsState) {
        0 => {
            playerCountIdx = crate::gl!(game.playerCount) - 2;
            HideTimer(gfx);
            memcpy(
                crate::global::Loan::of(&mut template).cast(),
                {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            (&raw const sWindowTemplates_Results
                                [crate::gl!(game.gameState) as i32 - STATE_RESULTS_PRESSES as i32])
                                .cast_mut() as *mut u8,
                        )
                    }
                },
                8,
            );
            if crate::gl!(game.gameState) == STATE_RESULTS_CRUSHING {
                template.height = sResultsWindowHeights[1][playerCountIdx];
            } else {
                template.height = sResultsWindowHeights[0][playerCountIdx];
            }
            crate::gl!(gfx.resultsWindowId = AddWindow(&template) as u8);
        }
        1 => {
            PutWindowTilemap(crate::gl!(gfx.resultsWindowId));
            FillWindowPixelBuffer(crate::gl!(gfx.resultsWindowId), 0);
        }
        2 => {
            LoadUserWindowBorderGfx_(crate::gl!(gfx.resultsWindowId), 541, 208);
            DrawStdFrameWithCustomTileAndPalette(crate::gl!(gfx.resultsWindowId), FALSE, 541, 13);
        }
        3 => {
            playerCountIdx = crate::gl!(game.playerCount) - 2;
            match crate::gl!(game.gameState) {
                STATE_RESULTS_PRESSES => {
                    PrintTextCentered(
                        crate::gl!(gfx.resultsWindowId),
                        20,
                        COLORID_BLUE,
                        crate::global::Link::table(&crate::data::strings::gText_PressesRankings),
                    );
                    PrintResultsText(
                        game,
                        RESULTS_PAGE_PRESSES,
                        0xA0,
                        8 * sResultsWindowHeights[0][playerCountIdx],
                    );
                    crate::gl!(gfx.resultsState = 5);
                    return FALSE as u32;
                }
                STATE_RESULTS_RANDOM => {
                    PrintTextCentered(
                        crate::gl!(gfx.resultsWindowId),
                        20,
                        COLORID_GREEN,
                        sResultsTexts[crate::gl!(game.results.playerIdsRanked[0][7]) as i32
                            + NUM_RESULTS_PAGES],
                    );
                    PrintResultsText(
                        game,
                        RESULTS_PAGE_RANDOM,
                        0xA0,
                        8 * sResultsWindowHeights[0][playerCountIdx],
                    );
                    crate::gl!(gfx.resultsState = 5);
                    return FALSE as u32;
                }
                STATE_RESULTS_CRUSHING => {
                    PrintTextCentered(
                        crate::gl!(gfx.resultsWindowId),
                        22,
                        COLORID_BLUE,
                        crate::global::Link::table(&crate::data::strings::gText_CrushingResults),
                    );
                    PrintResultsText(
                        game,
                        RESULTS_PAGE_CRUSHING,
                        0xB0,
                        8 * sResultsWindowHeights[1][playerCountIdx],
                    );
                }
                _ => {}
            }
        }
        4 => {
            PrintCrushingResults(game);
        }
        5 => {
            CopyWindowToVram(crate::gl!(gfx.resultsWindowId), COPYWIN_FULL);
            crate::gl!(gfx.resultsState = 0);
            return TRUE as u32;
        }
        _ => {}
    }
    crate::gl!(gfx.resultsState += 1);
    FALSE as u32
}
fn CloseResultsWindow(game: crate::global::Ref<BerryCrushGame>) {
    ClearStdWindowAndFrameToTransparent(crate::gl!(game.gfx.resultsWindowId), TRUE);
    RemoveWindow(crate::gl!(game.gfx.resultsWindowId));
    DrawPlayerNameWindows(game);
}
pub(crate) fn Task_ShowRankings(taskId: u8) {
    let mut xPos: u8 = 0;
    let mut yPos: u8 = 0;
    let mut score: u32 = 0;
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        let sw1: i16 = *data;
        let fall = false;
        if sw1 == 0 {
            *data.at(1) = AddWindow(&*sWindowTemplate_Rankings) as i16;
            PutWindowTilemap(*data.at(1) as u8);
            FillWindowPixelBuffer(*data.at(1) as u8, 0);
            LoadUserWindowBorderGfx_(*data.at(1) as u8, 541, 208);
            DrawStdFrameWithCustomTileAndPalette(*data.at(1) as u8, FALSE, 541, 13);
            break 'l1;
        }
        if sw1 == 1 {
            xPos = 96
                - (GetStringWidth(
                    FONT_NORMAL,
                    crate::global::Link::table(&crate::data::strings::gText_BerryCrush2),
                    -1,
                ) / 2) as u8;
            AddTextPrinterParameterized3(
                *data.at(1) as u8,
                FONT_NORMAL,
                xPos,
                1,
                crate::global::Link::first(&sTextColorTable[3]),
                0,
                crate::global::Link::table(&crate::data::strings::gText_BerryCrush2),
            );
            xPos = 96
                - (GetStringWidth(
                    FONT_NORMAL,
                    crate::global::Link::table(&crate::data::strings::gText_PressingSpeedRankings),
                    -1,
                ) / 2) as u8;
            AddTextPrinterParameterized3(
                *data.at(1) as u8,
                FONT_NORMAL,
                xPos,
                17,
                crate::global::Link::first(&sTextColorTable[3]),
                0,
                crate::global::Link::table(&crate::data::strings::gText_PressingSpeedRankings),
            );
            yPos = 41;
            for i in 0..4u8 {
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    i as i32 + 2,
                    STR_CONV_MODE_LEFT_ALIGN,
                    1,
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Var1Players),
                );
                AddTextPrinterParameterized3(
                    *data.at(1) as u8,
                    FONT_NORMAL,
                    0,
                    yPos,
                    crate::global::Link::first(&sTextColorTable[0]),
                    0,
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                );
                xPos = 192
                    - GetStringWidth(
                        FONT_NORMAL,
                        crate::global::Link::table(&crate::data::strings::gText_TimesPerSec),
                        -1,
                    ) as u8;
                AddTextPrinterParameterized3(
                    *data.at(1) as u8,
                    FONT_NORMAL,
                    xPos,
                    yPos,
                    crate::global::Link::first(&sTextColorTable[0]),
                    0,
                    crate::global::Link::table(&crate::data::strings::gText_TimesPerSec),
                );
                for j in 0..8u8 {
                    if shr_i32(*data.at(2 + i as i32) as i32 & 0xFF, 7 - j as u32) & 1 != 0 {
                        score += sPressingSpeedConversionTable[j];
                    }
                }
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    (*data.at(2 + i as i32) as u16 >> 8) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    3,
                );
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    (score / 0xf4240) as i32,
                    STR_CONV_MODE_LEADING_ZEROS,
                    2,
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_XDotY3),
                );
                xPos -= GetStringWidth(
                    FONT_NORMAL,
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    -1,
                ) as u8;
                AddTextPrinterParameterized3(
                    *data.at(1) as u8,
                    FONT_NORMAL,
                    xPos,
                    yPos,
                    crate::global::Link::first(&sTextColorTable[0]),
                    0,
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                );
                yPos += 16;
                score = 0;
            }
            CopyWindowToVram(*data.at(1) as u8, COPYWIN_FULL);
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                break 'l1;
            } else {
                return;
            }
        }
        if fall || sw1 == 3 {
            ClearStdWindowAndFrameToTransparent(*data.at(1) as u8, TRUE);
            ClearWindowTilemap(*data.at(1) as u8);
            RemoveWindow(*data.at(1) as u8);
            DestroyTask(taskId);
            ScriptContext_Enable();
            UnlockPlayerFieldControls();
            *data = 0;
            return;
        }
    }
    *data += 1;
}
#[unsafe(no_mangle)]
pub fn ShowBerryCrushRankings() {
    LockPlayerFieldControls();
    let taskId: u8 = CreateTask(Some(Task_ShowRankings), 0);
    task_set(
        taskId,
        2,
        crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[0]) as i16,
    );
    task_set(
        taskId,
        3,
        crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[1]) as i16,
    );
    task_set(
        taskId,
        4,
        crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[2]) as i16,
    );
    task_set(
        taskId,
        5,
        crate::gl!((crate::save_blocks::save2()).berryCrush.pressingSpeeds[3]) as i16,
    );
}
fn PrintTimer(gfx: &crate::global::Global<BerryCrushGame_Gfx>, timer: u16) {
    FramesToMinSec(gfx, timer);
    DigitObjUtil_PrintNumOn(0, crate::gl!(gfx.minutes) as i32);
    DigitObjUtil_PrintNumOn(1, crate::gl!(gfx.secondsInt) as i32);
    DigitObjUtil_PrintNumOn(2, crate::gl!(gfx.secondsFrac) as i32);
}
fn HideTimer(gfx: &crate::global::Global<BerryCrushGame_Gfx>) {
    (*crate::gl!(gfx.timerSprites[0])).set_invisible(TRUE as u16);
    (*crate::gl!(gfx.timerSprites[1])).set_invisible(1);
    DigitObjUtil_HideOrShow(2, TRUE as u32);
    DigitObjUtil_HideOrShow(1, 1);
    DigitObjUtil_HideOrShow(0, TRUE as u32);
}
fn CreatePlayerNameWindows(game: &crate::global::Global<BerryCrushGame>) {
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        crate::gl!(
            game.gfx.playerCoords[i] = crate::global::Rom::of(
                &sPlayerCoords[sPlayerIdToPosId[crate::gl!(game.playerCount) as i32 - 2][i]]
            )
            .link()
        );
        crate::gl!(
            game.gfx.nameWindowIds[i] = AddWindow(
                &sWindowTemplates_PlayerNames[(*crate::gl!(game.gfx.playerCoords[i])).playerId],
            ) as u8
        );
        PutWindowTilemap(crate::gl!(game.gfx.nameWindowIds[i]));
        FillWindowPixelBuffer(crate::gl!(game.gfx.nameWindowIds[i]), 0);
        i += 1;
    }
}
pub(crate) fn DrawPlayerNameWindows(game: crate::global::Ref<BerryCrushGame>) {
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        PutWindowTilemap(crate::gl!(game.gfx.nameWindowIds[i]));
        if i == crate::gl!(game.localId) {
            AddTextPrinterParameterized4(
                crate::gl!(game.gfx.nameWindowIds[i]),
                FONT_SHORT,
                36 - (GetStringWidth(
                    FONT_SHORT,
                    crate::global::Loan::to(crate::gl!(&game.players[i].name[0])),
                    0,
                ) / 2) as u8,
                1,
                0,
                0,
                crate::global::Link::first(&sTextColorTable[1]),
                0,
                crate::global::Loan::to(crate::gl!(&game.players[i].name[0])),
            );
        } else {
            AddTextPrinterParameterized4(
                crate::gl!(game.gfx.nameWindowIds[i]),
                FONT_SHORT,
                36 - (GetStringWidth(
                    FONT_SHORT,
                    crate::global::Loan::to(crate::gl!(&game.players[i].name[0])),
                    0,
                ) / 2) as u8,
                1,
                0,
                0,
                crate::global::Link::first(&sTextColorTable[2]),
                0,
                crate::global::Loan::to(crate::gl!(&game.players[i].name[0])),
            );
        }
        CopyWindowToVram(crate::gl!(game.gfx.nameWindowIds[i]), COPYWIN_FULL);
        i += 1;
    }
    CopyBgTilemapBufferToVram(0);
}
fn CopyPlayerNameWindowGfxToBg(game: &crate::global::Global<BerryCrushGame>) {
    let mut i: u8 = 0;
    LZ77UnCompWram(
        crate::global::Link::table(&crate::data::graphics::gBerryCrush_TextWindows_Tilemap),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    let windowGfx: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0]));
    while i < crate::gl!(game.playerCount) {
        CopyToBgTilemapBufferRect(
            3,
            (windowGfx.at((*crate::gl!(game.gfx.playerCoords[i])).playerId as i32 * 40)).cast(),
            (*crate::gl!(game.gfx.playerCoords[i])).windowGfxX,
            (*crate::gl!(game.gfx.playerCoords[i])).windowGfxY,
            10,
            2,
        );
        i += 1;
    }
    CopyBgTilemapBufferToVram(3);
}
fn CreateGameSprites(game: &crate::global::Global<BerryCrushGame>) {
    crate::gl!(game.depth = CRUSHER_START_Y);
    crate::gl!(game.vibration = 0);
    gSpriteCoordOffsetX.set(0);
    gSpriteCoordOffsetY.set(CRUSHER_START_Y);
    for i in 0..4u8 {
        LoadCompressedSpriteSheet(crate::global::Rom::of(&sSpriteSheets[i]).link().r());
    }
    LoadSpritePalettes(crate::global::Link::first(&sSpritePals));
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_CrusherBase),
        120,
        88,
        5,
    );
    crate::gl!(game.gfx.coreSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
    (*crate::gl!(game.gfx.coreSprite)).oam.set_priority(3);
    (*crate::gl!(game.gfx.coreSprite)).set_coordOffsetEnabled(TRUE as u16);
    (*crate::gl!(game.gfx.coreSprite)).set_animPaused(TRUE);
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Impact),
            (*crate::gl!(game.gfx.playerCoords[i])).impactXOffset + 120,
            (*crate::gl!(game.gfx.playerCoords[i])).impactYOffset + 32,
            0,
        );
        crate::gl!(
            game.gfx.impactSprites[i] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!(game.gfx.impactSprites[i])).oam.set_priority(1);
        (*crate::gl!(game.gfx.impactSprites[i])).set_invisible(TRUE as u16);
        (*crate::gl!(game.gfx.impactSprites[i])).set_coordOffsetEnabled(TRUE as u16);
        (*crate::gl!(game.gfx.impactSprites[i])).set_animPaused(TRUE);
        i += 1;
    }
    for i in 0..11u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Sparkle),
            sSparkleCoords[i][0] as i16 + 120,
            sSparkleCoords[i][1] as i16 + 136,
            6,
        );
        crate::gl!(
            game.gfx.sparkleSprites[i] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!(game.gfx.sparkleSprites[i]))
            .oam
            .set_priority(3);
        (*crate::gl!(game.gfx.sparkleSprites[i])).set_invisible(TRUE as u16);
        (*crate::gl!(game.gfx.sparkleSprites[i])).set_animPaused(TRUE);
        (*crate::gl!(game.gfx.sparkleSprites[i])).data[0] = i as i16;
    }
    for i in 0..2u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Timer),
            24 * i as i16 + 176,
            8,
            0,
        );
        crate::gl!(
            game.gfx.timerSprites[i] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!(game.gfx.timerSprites[i])).oam.set_priority(0);
        (*crate::gl!(game.gfx.timerSprites[i])).set_invisible(FALSE as u16);
        (*crate::gl!(game.gfx.timerSprites[i])).set_animPaused(FALSE);
    }
    DigitObjUtil_CreatePrinter(
        0,
        0,
        crate::global::Rom::of(&sDigitObjTemplates[0]).link().r(),
    );
    DigitObjUtil_CreatePrinter(
        1,
        0,
        crate::global::Rom::of(&sDigitObjTemplates[1]).link().r(),
    );
    DigitObjUtil_CreatePrinter(
        2,
        0,
        crate::global::Rom::of(&sDigitObjTemplates[2]).link().r(),
    );
    if crate::gl!(game.gameState) == STATE_INIT {
        HideTimer(crate::gl!(&game.gfx));
    }
}
fn DestroyGameSprites(game: &crate::global::Global<BerryCrushGame>) {
    FreeSpriteTilesByTag(TAG_TIMER_DIGITS);
    FreeSpriteTilesByTag(GFXTAG_SPARKLE);
    FreeSpriteTilesByTag(GFXTAG_IMPACT);
    FreeSpriteTilesByTag(TAG_CRUSHER_BASE);
    FreeSpritePaletteByTag(TAG_TIMER_DIGITS);
    FreeSpritePaletteByTag(PALTAG_EFFECT);
    FreeSpritePaletteByTag(TAG_CRUSHER_BASE);
    for i in 0..2u8 {
        DestroySprite(crate::gl!(game.gfx.timerSprites[i]).r());
    }
    DigitObjUtil_DeletePrinter(2);
    DigitObjUtil_DeletePrinter(1);
    DigitObjUtil_DeletePrinter(0);
    for i in 0..11u8 {
        DestroySprite(crate::gl!(game.gfx.sparkleSprites[i]).r());
    }
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        DestroySprite(crate::gl!(game.gfx.impactSprites[i]).r());
        i += 1;
    }
    if (*crate::gl!(game.gfx.coreSprite)).inUse() != 0 {
        DestroySprite(crate::gl!(game.gfx.coreSprite).r());
    }
}
pub(crate) fn SpriteCB_Impact(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.set_animPaused(TRUE));
    }
}
pub(crate) fn SpriteCB_Sparkle_End(sprite: &crate::global::Global<Sprite>) {
    for i in 0..8u8 {
        crate::gl!(sprite.data[i] = 0);
    }
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.set_animPaused(TRUE));
    crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
}
pub(crate) fn SpriteCB_Sparkle(sprite: &crate::global::Global<Sprite>) {
    let data: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(&sprite.data[0]));
    *data.at(1) += *data.at(2);
    crate::gl!(sprite.y2 += *data.at(1) >> 8);
    if *data.at(7) as i32 & F_MOVE_HORIZ != 0 {
        crate::gl!(sprite.data[sX] += *data.at(3));
        *data.at(4) += *data.at(5);
        crate::gl!(sprite.x2 = Sin(*data.at(4) >> 7, *data.at(6)));
        if *data.at(7) as i32 & F_MOVE_HORIZ != 0 && *data.at(4) >> 7 > 126 {
            crate::gl!(sprite.x2 = 0);
            *data.at(7) &= MASK_TARGET_Y;
        }
    }
    crate::gl!(sprite.x = *data >> 7);
    if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32
        > *data.at(7) as i32 & MASK_TARGET_Y as i32
    {
        crate::gl!(sprite.callback = Some(SpriteCB_Sparkle_End));
    }
}
pub(crate) fn SpriteCB_Sparkle_Init(sprite: &crate::global::Global<Sprite>) {
    let data: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(&sprite.data[0]));
    let zero: u32 = 0;
    let mut var: i32 = 640;
    *data.at(1) = var as i16;
    *data.at(2) = 32;
    *data.at(7) = 168;
    let xMult: i16 = crate::gl!(sprite.x2) * 128;
    let xDiv: i16 = MathUtil_Div16Shift(
        7,
        (168 - crate::gl!(sprite.y)) << 7,
        ((var + 32) >> 1) as i16,
    );
    crate::gl!(sprite.data[sX] = crate::gl!(sprite.x) << 7);
    *data.at(3) = MathUtil_Div16Shift(7, xMult, xDiv);
    var = MathUtil_Mul16Shift(7, xDiv, 85) as i32;
    *data.at(4) = zero as i16;
    *data.at(5) = MathUtil_Div16Shift(7, (63_f32 * 256_f32) as i16, var as i16);
    *data.at(6) = crate::gl!(sprite.x2) / 4;
    *data.at(7) |= F_MOVE_HORIZ as i16;
    crate::gl!(sprite.y2 = zero as i16);
    crate::gl!(sprite.x2 = zero as i16);
    crate::gl!(sprite.callback = Some(SpriteCB_Sparkle));
    crate::gl!(sprite.set_animPaused(FALSE));
    crate::gl!(sprite.set_invisible(FALSE as u16));
}
fn RunOrScheduleCommand(mut cmdId: u16, mode: u8, args: crate::global::Link<u8>) {
    let game: &crate::global::Global<BerryCrushGame> = GetBerryCrushGame().r();
    if cmdId >= 26 {
        cmdId = CMD_NONE;
    }
    match mode {
        RUN_CMD => {
            if cmdId != CMD_NONE {
                sBerryCrushCommands[cmdId].unwrap_or_else(|| crate::c::missing())(game, args);
            }
            if crate::gl!(game.nextCmd) >= 26 {
                crate::gl!(game.nextCmd = CMD_NONE as u8);
            }
            crate::gl!(game.cmdCallback = sBerryCrushCommands[crate::gl!(game.nextCmd)]);
        }
        SCHEDULE_CMD => {
            crate::gl!(game.cmdCallback = sBerryCrushCommands[cmdId]);
        }
        _ => {}
    }
}
pub(crate) fn Cmd_BeginNormalPaletteFade(
    game: &crate::global::Global<BerryCrushGame>,
    mut args: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut selectedPals: CArray<u32, 2> = zeroed();
    selectedPals[0] = *args as u32;
    selectedPals[1] = *args.at(1) as u32;
    selectedPals[1] <<= 8;
    selectedPals[0] |= selectedPals[1];
    selectedPals[1] = *args.at(2) as u32;
    selectedPals[1] <<= 16;
    selectedPals[0] |= selectedPals[1];
    selectedPals[1] = *args.at(3) as u32;
    selectedPals[1] <<= 24;
    selectedPals[0] |= selectedPals[1];
    *args = *args.at(9);
    let mut color: u16 = *args.at(8) as u16;
    color <<= 8;
    color |= *args.at(7) as u16;
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
    BeginNormalPaletteFade(
        selectedPals[0],
        *args.at(4) as i8,
        *args.at(5),
        *args.at(6),
        color,
    );
    UpdatePaletteFade();
    crate::gl!(game.nextCmd = CMD_WAIT_FADE);
    0
}
pub(crate) fn Cmd_WaitPaletteFade(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            if *args != 0 {
                crate::gl!(game.cmdState += 1);
            } else {
                crate::gl!(game.cmdState = 3);
            }
            return 0;
        }
        1 => {
            Rfu_SetLinkStandbyCallback();
            crate::gl!(game.cmdState += 1);
            return 0;
        }
        2 => {
            if IsLinkTaskFinished() != 0 {
                crate::gl!(game.cmdState += 1);
                return 0;
            }
            return 0;
        }
        3 => {
            RunOrScheduleCommand(
                crate::gl!(game.afterPalFadeCmd) as u16,
                SCHEDULE_CMD,
                crate::global::Link::NULL,
            );
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {
            crate::gl!(game.cmdState += 1);
            return 0;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Cmd_PrintMessage(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut keys: u16 = *args.at(3) as u16;
    keys <<= 8;
    keys |= *args.at(2) as u16;
    'l1: {
        match crate::gl!(game.cmdState) {
            0 => {
                DrawDialogueFrame(0, 0);
                if *args.at(1) as i32 & F_MSG_EXPAND != 0 {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        sMessages[*args],
                    );
                    AddTextPrinterParameterized2(
                        0,
                        FONT_NORMAL,
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::gl!(game.textSpeed),
                        None,
                        TEXT_COLOR_DARK_GRAY,
                        TEXT_COLOR_WHITE,
                        TEXT_COLOR_LIGHT_GRAY,
                    );
                } else {
                    AddTextPrinterParameterized2(
                        0,
                        FONT_NORMAL,
                        sMessages[*args],
                        crate::gl!(game.textSpeed),
                        None,
                        TEXT_COLOR_DARK_GRAY,
                        TEXT_COLOR_WHITE,
                        TEXT_COLOR_LIGHT_GRAY,
                    );
                }
                CopyWindowToVram(0, COPYWIN_FULL);
            }
            1 => {
                if IsTextPrinterActive(0) == 0 {
                    if keys == 0 {
                        crate::gl!(game.cmdState += 1);
                    }
                    break 'l1;
                }
                return 0;
            }
            2 => {
                if crate::gl!(gMain.newKeys) as i32 & keys as i32 == 0 {
                    return 0;
                }
            }
            3 => {
                if *args.at(1) as i32 & 1 != 0 {
                    ClearDialogWindowAndFrame(0, TRUE);
                }
                RunOrScheduleCommand(
                    crate::gl!(game.nextCmd) as u16,
                    SCHEDULE_CMD,
                    crate::global::Link::NULL,
                );
                crate::gl!(game.cmdState = *args.at(4));
                return 0;
            }
            _ => {}
        }
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_ShowGameDisplay(
    game: crate::global::Ref<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    if ShowGameDisplay() != 0 {
        RunOrScheduleCommand(
            crate::gl!(game.nextCmd) as u16,
            RUN_CMD,
            crate::global::Loan::to(crate::gl!(&game.commandArgs[0])),
        );
    }
    0
}
pub(crate) fn Cmd_HideGameDisplay(
    game: crate::global::Ref<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    if HideGameDisplay() != 0 {
        RunOrScheduleCommand(
            crate::gl!(game.nextCmd) as u16,
            RUN_CMD,
            crate::global::Loan::to(crate::gl!(&game.commandArgs[0])),
        );
    }
    0
}
pub(crate) fn Cmd_SignalReadyToBegin(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            Rfu_SetLinkStandbyCallback();
        }
        1 => {
            if IsLinkTaskFinished() != 0 {
                PlayNewMapMusic(MUS_RG_GAME_CORNER);
                RunOrScheduleCommand(CMD_ASK_PICK_BERRY, SCHEDULE_CMD, crate::global::Link::NULL);
                crate::gl!(game.gameState = STATE_PICK_BERRY);
                crate::gl!(game.cmdState = 0);
            }
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_AskPickBerry(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            ResetGame(game);
            SetPrintMessageArgs(args, MSG_PICK_BERRY, 1, 0, 1);
            crate::gl!(game.nextCmd = CMD_ASK_PICK_BERRY as u8);
            RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
        }
        1 => {
            crate::gl!(game.nextCmd = CMD_PICK_BERRY);
            RunOrScheduleCommand(CMD_HIDE_GAME, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdState = 2);
        }
        _ => {
            crate::gl!(game.cmdState += 1);
        }
    }
    0
}
pub(crate) fn Cmd_GoToBerryPouch(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    crate::gl!(game.cmdCallback = None);
    SetMainCallback2(Some(ChooseBerry));
    0
}
pub(crate) fn Cmd_WaitForOthersToPickBerries(
    game: crate::global::Ref<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut i: u8 = 0;
    match crate::gl!(game.cmdState) {
        0 => {
            SetPrintMessageArgs(args, MSG_WAIT_PICK, 0, 0, 1);
            crate::gl!(game.nextCmd = CMD_WAIT_BERRIES);
            RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
            return 0;
        }
        1 => {
            Rfu_SetLinkStandbyCallback();
        }
        2 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::c::fill(
                crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast::<u8>(),
                0,
                12,
            );
            crate::gl!(
                game.sendCmd[0] = crate::gl!(game.players[crate::gl!(game.localId)].berryId)
            );
            SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast(),
                2,
            );
        }
        3 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.cmdTimer = 0);
        }
        4 => {
            if GetBlockReceivedStatus()
                != sReceivedPlayerBitmasks[crate::gl!(game.playerCount) as i32 - 2]
            {
                return 0;
            }
            i = 0;
            while i < crate::gl!(game.playerCount) {
                crate::gl!(game.players[i].berryId = crate::gl!(gBlockRecvBuffer[i][0]));
                if crate::gl!(game.players[i].berryId) > 176 {
                    crate::gl!(game.players[i].berryId = 0);
                }
                crate::gl!(
                    game.targetAPresses += (*crate::c::view::<CArray<BerryCrushBerryData, 0>, _>(
                        &crate::data::berry::gBerryCrush_BerryData
                    ))[crate::gl!(game.players[i].berryId)]
                    .difficulty as i16
                );
                crate::gl!(
                    game.powder += (*crate::c::view::<CArray<BerryCrushBerryData, 0>, _>(
                        &crate::data::berry::gBerryCrush_BerryData
                    ))[crate::gl!(game.players[i].berryId)]
                    .powder as i32
                );
                i += 1;
            }
            crate::gl!(game.cmdTimer = 0);
            ResetBlockReceivedFlags();
            crate::gl!(
                game.targetDepth =
                    MathUtil_Div32((crate::gl!(game.targetAPresses) as i32) << 8, 8192)
            );
        }
        5 => {
            ClearDialogWindowAndFrame(0, TRUE);
            RunOrScheduleCommand(CMD_DROP_BERRIES, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.gameState = STATE_DROP_BERRIES);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_DropBerriesIntoCrusher(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            CreateBerrySprites(game, crate::gl!(&game.gfx));
            Rfu_SetLinkStandbyCallback();
        }
        1 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.gfx.counter = 0);
            crate::gl!(game.gfx.vibrationIdx = 0);
            crate::gl!(game.gfx.numVibrations = 0);
            crate::gl!(game.gfx.vibrating = FALSE);
        }
        2 => {
            (*crate::gl!(game.gfx.berrySprites[crate::gl!(game.gfx.counter)])).callback =
                Some(SpriteCB_DropBerryIntoCrusher);
            (*crate::gl!(game.gfx.berrySprites[crate::gl!(game.gfx.counter)]))
                .set_affineAnimPaused(FALSE);
            PlaySE(SE_BALL_THROW);
        }
        3 => {
            if (*crate::gl!(game.gfx.berrySprites[crate::gl!(game.gfx.counter)])).callback
                == Some(SpriteCB_DropBerryIntoCrusher as fn(crate::global::Ref<Sprite>))
            {
                return 0;
            }
            crate::gl!(
                game.gfx.berrySprites[crate::gl!(game.gfx.counter)] = crate::global::Link::NULL
            );
            crate::gl!(game.gfx.counter += 1);
            Rfu_SetLinkStandbyCallback();
        }
        4 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            if crate::gl!(game.gfx.counter) < crate::gl!(game.playerCount) {
                crate::gl!(game.cmdState = 2);
                return 0;
            }
            crate::gl!(game.gfx.counter = 0);
        }
        5 => {
            BerryCrushFreeBerrySpriteGfx(game, crate::gl!(&game.gfx));
            Rfu_SetLinkStandbyCallback();
        }
        6 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            PlaySE(SE_FALL);
            RunOrScheduleCommand(CMD_DROP_LID, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.gameState = STATE_DROP_LID);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_DropLid(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    'l1: {
        match crate::gl!(game.cmdState) {
            0 => {
                crate::gl!(game.depth += 4);
                if crate::gl!(game.depth) < 0 {
                    return 0;
                }
                crate::gl!(game.depth = 0);
                crate::gl!(game.gfx.vibrationIdx = 4);
                crate::gl!(game.gfx.counter = 0);
                crate::gl!(
                    game.gfx.numVibrations =
                        sIntroOutroVibrationData[crate::gl!(game.gfx.vibrationIdx)][0] as u8
                );
                PlaySE(SE_M_STRENGTH);
            }
            1 => {
                crate::gl!(
                    game.vibration = sIntroOutroVibrationData[crate::gl!(game.gfx.vibrationIdx)]
                        [crate::gl!(game.gfx.counter)] as i16
                );
                SetGpuReg(
                    REG_OFFSET_BG0VOFS,
                    (crate::gl!(game.vibration) as u16).wrapping_neg(),
                );
                SetGpuReg(
                    REG_OFFSET_BG2VOFS,
                    (crate::gl!(game.vibration) as u16).wrapping_neg(),
                );
                SetGpuReg(
                    REG_OFFSET_BG3VOFS,
                    (crate::gl!(game.vibration) as u16).wrapping_neg(),
                );
                crate::gl!(game.gfx.counter += 1);
                if crate::gl!(game.gfx.counter) < crate::gl!(game.gfx.numVibrations) {
                    return 0;
                }
                if crate::gl!(game.gfx.vibrationIdx) == 0 {
                    break 'l1;
                }
                crate::gl!(game.gfx.vibrationIdx -= 1);
                crate::gl!(
                    game.gfx.numVibrations =
                        sIntroOutroVibrationData[crate::gl!(game.gfx.vibrationIdx)][0] as u8
                );
                crate::gl!(game.gfx.counter = 0);
                return 0;
            }
            2 => {
                crate::gl!(game.vibration = 0);
                SetGpuReg(REG_OFFSET_BG0VOFS, 0);
                SetGpuReg(REG_OFFSET_BG2VOFS, 0);
                SetGpuReg(REG_OFFSET_BG3VOFS, 0);
                Rfu_SetLinkStandbyCallback();
            }
            3 => {
                if IsLinkTaskFinished() == 0 {
                    return 0;
                }
                RunOrScheduleCommand(CMD_COUNTDOWN, SCHEDULE_CMD, crate::global::Link::NULL);
                crate::gl!(game.gameState = STATE_COUNTDOWN);
                crate::gl!(game.cmdState = 0);
                return 0;
            }
            _ => {}
        }
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_Countdown(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    'l1: {
        let sw1: u8 = crate::gl!(game.cmdState);
        let mut fall = false;
        if sw1 == 1 {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            StartMinigameCountdown(TAG_COUNTDOWN, TAG_COUNTDOWN, 120, 80, 0);
            break 'l1;
        }
        if sw1 == 2 {
            fall = true;
            if IsMinigameCountdownRunning() != 0 {
                return 0;
            }
        }
        if fall || sw1 == 0 {
            Rfu_SetLinkStandbyCallback();
            break 'l1;
        }
        if sw1 == 3 {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.gfx.counter = 0);
            crate::gl!(game.gfx.vibrationIdx = 0);
            crate::gl!(game.gfx.numVibrations = 0);
            crate::gl!(game.gfx.vibrating = FALSE);
            crate::gl!(game.cmdTimer = 0);
            if crate::gl!(game.localId) == 0 {
                RunOrScheduleCommand(
                    CMD_PLAY_GAME_LEADER,
                    SCHEDULE_CMD,
                    crate::global::Link::NULL,
                );
            } else {
                RunOrScheduleCommand(
                    CMD_PLAY_GAME_MEMBER,
                    SCHEDULE_CMD,
                    crate::global::Link::NULL,
                );
            }
            crate::gl!(game.gameState = STATE_PLAYING);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
    }
    crate::gl!(game.cmdState += 1);
    0
}
fn HandlePartnerInput(game: &crate::global::Global<BerryCrushGame>) {
    let mut numPlayersPressed: u8 = 0;
    let mut timeDiff: u16 = 0;
    let mut temp: i32 = 0;
    let mut linkState: &crate::global::Global<BerryCrushGame_LinkState> = crate::global::nothing();
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        'l1: {
            linkState = crate::global::Loan::to(crate::gl!(&gRecvCmds[i][0])).seen();
            if crate::gl!(linkState.rfuCmd) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
                break 'l1;
            }
            if crate::gl!(linkState.sendFlag) != SEND_GAME_STATE {
                break 'l1;
            }
            if crate::gl!(linkState.pushedAButton()) != 0 {
                crate::gl!(game.localState.set_playerPressedAFlags(
                    crate::gl!(game.localState.playerPressedAFlags()) | sBitTable[i],
                ));
                crate::gl!(game.players[i].inputState = INPUT_STATE_HIT);
                crate::gl!(game.players[i].numAPresses += 1);
                numPlayersPressed += 1;
                timeDiff = crate::gl!(game.timer) - crate::gl!(game.players[i].inputTime);
                if timeDiff as i32 >= crate::gl!(game.players[i].timeSincePrevInput) as i32 - 1
                    && timeDiff as i32 <= crate::gl!(game.players[i].timeSincePrevInput) as i32 + 1
                {
                    crate::gl!(game.players[i].neatInputStreak += 1);
                    crate::gl!(game.players[i].timeSincePrevInput = timeDiff);
                    if crate::gl!(game.players[i].neatInputStreak)
                        > crate::gl!(game.players[i].maxNeatInputStreak)
                    {
                        crate::gl!(
                            game.players[i].maxNeatInputStreak =
                                crate::gl!(game.players[i].neatInputStreak)
                        );
                    }
                } else {
                    crate::gl!(game.players[i].neatInputStreak = 0);
                    crate::gl!(game.players[i].timeSincePrevInput = timeDiff);
                }
                crate::gl!(game.players[i].inputTime = crate::gl!(game.timer));
                crate::gl!(game.players[i].inputFlags += 1);
                if crate::gl!(game.players[i].inputFlags) > F_INPUT_HIT_B {
                    crate::gl!(game.players[i].inputFlags = 0);
                }
            } else {
                crate::gl!(game.players[i].inputState = INPUT_STATE_NONE);
            }
        }
        i += 1;
    }
    if numPlayersPressed > 1 {
        i = 0;
        while i < crate::gl!(game.playerCount) {
            'l3: {
                if crate::gl!(game.players[i].inputState) == INPUT_STATE_NONE {
                    break 'l3;
                }
                crate::gl!(game.players[i].inputState |= INPUT_STATE_HIT_SYNC);
                crate::gl!(game.players[i].numSyncedAPresses += 1);
            }
            i += 1;
        }
    }
    if numPlayersPressed == 0 {
        return;
    }
    crate::gl!(game.bigSparkleCounter += numPlayersPressed as i16);
    numPlayersPressed += sSyncPressBonus[numPlayersPressed as i32 - 1];
    crate::gl!(game.sparkleCounter += numPlayersPressed as i16);
    crate::gl!(game.totalAPresses += numPlayersPressed as i16);
    if crate::gl!(game.targetAPresses) as i32 - crate::gl!(game.totalAPresses) as i32 > 0 {
        temp = crate::gl!(game.totalAPresses) as i32;
        temp <<= 8;
        temp = MathUtil_Div32(temp, crate::gl!(game.targetDepth));
        temp >>= 8;
        crate::gl!(game.newDepth = temp as u8);
        return;
    }
    crate::gl!(game.newDepth = 32);
    crate::gl!(game.localState.set_endGame(TRUE));
}
fn UpdateLeaderGameState(game: &crate::global::Global<BerryCrushGame>) {
    let mut numPlayersPressed: u8 = 0;
    let mut flags: u16 = 0;
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        if crate::gl!(game.players[i].inputState) != INPUT_STATE_NONE {
            numPlayersPressed += 1;
            flags = crate::gl!(game.players[i].inputFlags) as u16 + F_INPUT_HIT_A;
            if crate::gl!(game.players[i].inputState) as i32 & INPUT_STATE_HIT_SYNC as i32 != 0 {
                flags |= F_INPUT_HIT_SYNC as u16;
            }
            flags = shl_i32(flags as i32, INPUT_FLAGS_PER_PLAYER * i as u32) as u16;
            crate::gl!(game.localState.inputFlags |= flags);
        }
        i += 1;
    }
    let mut temp: u16 = crate::gl!(game.newDepth) as u16;
    crate::gl!(game.localState.depth = temp);
    if numPlayersPressed == 0 {
        if crate::gl!(game.gfx.vibrating) != 0 {
            crate::gl!(game.gfx.counter += 1);
        }
    } else if crate::gl!(game.gfx.vibrating) != 0 {
        if numPlayersPressed != crate::gl!(game.gfx.vibrationIdx) {
            crate::gl!(game.gfx.vibrationIdx = numPlayersPressed - 1);
            crate::gl!(game.gfx.numVibrations = sVibrationData[numPlayersPressed as i32 - 1][0]);
        } else {
            crate::gl!(game.gfx.counter += 1);
        }
    } else {
        crate::gl!(game.gfx.counter = 0);
        crate::gl!(game.gfx.vibrationIdx = numPlayersPressed - 1);
        crate::gl!(game.gfx.numVibrations = sVibrationData[numPlayersPressed as i32 - 1][0]);
        crate::gl!(game.gfx.vibrating = TRUE);
    }
    if crate::gl!(game.gfx.vibrating) != 0 {
        if crate::gl!(game.gfx.counter) >= crate::gl!(game.gfx.numVibrations) {
            crate::gl!(game.gfx.counter = 0);
            crate::gl!(game.gfx.vibrationIdx = 0);
            crate::gl!(game.gfx.numVibrations = 0);
            crate::gl!(game.gfx.vibrating = FALSE);
            temp = 0;
        } else {
            temp = sVibrationData[crate::gl!(game.gfx.vibrationIdx)]
                [crate::gl!(game.gfx.counter) as i32 + 1] as u16;
        }
        crate::gl!(game.localState.vibration = temp as u8 as i8);
    } else {
        crate::gl!(game.localState.vibration = 0);
    }
    crate::gl!(game.localState.timer = crate::gl!(game.leaderTimer));
}
pub(crate) fn HandlePlayerInput(game: &crate::global::Global<BerryCrushGame>) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        crate::gl!(game.localState.set_pushedAButton(TRUE));
    }
    if crate::gl!(gMain.heldKeys) as i32 & A_BUTTON != 0
        && crate::gl!(game.players[crate::gl!(game.localId)].timePressingA) < crate::gl!(game.timer)
    {
        crate::gl!(game.players[crate::gl!(game.localId)].timePressingA += 1);
    }
    if crate::gl!(game.localId) != 0 && crate::gl!(game.localState.pushedAButton()) == 0 {
        return;
    }
    crate::gl!(game.localState.sendFlag = SEND_GAME_STATE);
    if crate::gl!(game.timer) as i32 % 30 == 0 {
        if crate::gl!(game.bigSparkleCounter)
            > sBigSparkleThresholds[crate::gl!(game.playerCount) as i32 - 2] as i16
        {
            crate::gl!(game.numBigSparkles += 1);
            crate::gl!(game.set_bigSparkle(TRUE));
        } else {
            crate::gl!(game.set_bigSparkle(FALSE));
        }
        crate::gl!(game.bigSparkleCounter = 0);
        crate::gl!(game.numBigSparkleChecks += 1);
    }
    if crate::gl!(game.timer) as i32 % 15 == 0 {
        if crate::gl!(game.sparkleCounter)
            < sSparkleThresholds[crate::gl!(game.playerCount) as i32 - 2][0] as i16
        {
            crate::gl!(game.set_sparkleAmount(0));
        } else if crate::gl!(game.sparkleCounter)
            < sSparkleThresholds[crate::gl!(game.playerCount) as i32 - 2][1] as i16
        {
            crate::gl!(game.set_sparkleAmount(1));
        } else if crate::gl!(game.sparkleCounter)
            < sSparkleThresholds[crate::gl!(game.playerCount) as i32 - 2][2] as i16
        {
            crate::gl!(game.sparkleCounter = 2);
        } else if crate::gl!(game.sparkleCounter)
            < sSparkleThresholds[crate::gl!(game.playerCount) as i32 - 2][3] as i16
        {
            crate::gl!(game.sparkleCounter = 3);
        } else {
            crate::gl!(game.set_sparkleAmount(4));
        }
        crate::gl!(game.sparkleCounter = 0);
    } else {
        crate::gl!(game.cmdTimer += 1);
        if crate::gl!(game.cmdTimer) > 60 {
            if crate::gl!(game.cmdTimer) > 70 {
                ClearRecvCommands();
                crate::gl!(game.cmdTimer = 0);
            } else if crate::gl!(game.localState.playerPressedAFlags()) == 0 {
                ClearRecvCommands();
                crate::gl!(game.cmdTimer = 0);
            }
        }
    }
    if crate::gl!(game.timer) >= MAX_TIME {
        crate::gl!(game.localState.set_endGame(TRUE));
    }
    crate::gl!(
        game.localState
            .set_bigSparkle(crate::gl!(game.bigSparkle()))
    );
    crate::gl!(game.localState.sparkleAmount = crate::gl!(game.sparkleAmount()) as u16);
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&game.localState)).cast::<u8>(),
        12,
    );
    Rfu_SendPacket(crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast());
}
fn RecvLinkData(game: &crate::global::Global<BerryCrushGame>) {
    let mut i: u8 = 0;
    while i < crate::gl!(game.playerCount) {
        crate::gl!(game.players[i].inputState = INPUT_STATE_NONE);
        i += 1;
    }
    if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        crate::gl!(game.set_playedSound(FALSE));
        return;
    }
    if crate::gl!(gRecvCmds[0][1]) != 2 {
        crate::gl!(game.set_playedSound(FALSE));
        return;
    }
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&game.recvCmd[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&gRecvCmds[0][0])).cast::<u8>(),
        14,
    );
    let linkState: &crate::global::Global<BerryCrushGame_LinkState> =
        crate::global::Loan::to(crate::gl!(&game.recvCmd)).seen();
    crate::gl!(game.depth = crate::gl!(linkState.depth) as i16);
    crate::gl!(game.vibration = crate::gl!(linkState.vibration) as i16);
    crate::gl!(game.timer = crate::gl!(linkState.timer));
    UpdateInputEffects(game, crate::gl!(&game.gfx));
    if crate::gl!(linkState.endGame()) != 0 {
        crate::gl!(game.set_endGame(TRUE));
    }
}
pub(crate) fn Cmd_PlayGame_Leader(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&game.localState)).cast::<u8>(),
        0,
        12,
    );
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&game.recvCmd)).cast::<u8>(),
        0,
        14,
    );
    RecvLinkData(game);
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        (crate::gl!(game.vibration) as u16).wrapping_neg(),
    );
    SetGpuReg(
        REG_OFFSET_BG2VOFS,
        (crate::gl!(game.vibration) as u16).wrapping_neg(),
    );
    SetGpuReg(
        REG_OFFSET_BG3VOFS,
        (crate::gl!(game.vibration) as u16).wrapping_neg(),
    );
    if crate::gl!(game.endGame()) != 0 {
        if crate::gl!(game.timer) >= MAX_TIME {
            crate::gl!(game.timer = MAX_TIME);
            RunOrScheduleCommand(CMD_TIMES_UP, SCHEDULE_CMD, crate::global::Link::NULL);
        } else {
            RunOrScheduleCommand(CMD_FINISH_GAME, SCHEDULE_CMD, crate::global::Link::NULL);
        }
        crate::gl!(game.cmdTimer = 0);
        crate::gl!(game.cmdState = 0);
        return 0;
    } else {
        crate::gl!(game.leaderTimer += 1);
        HandlePartnerInput(game);
        UpdateLeaderGameState(game);
        HandlePlayerInput(game);
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Cmd_PlayGame_Member(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&game.localState)).cast::<u8>(),
        0,
        12,
    );
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&game.recvCmd)).cast::<u8>(),
        0,
        14,
    );
    RecvLinkData(game);
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        (crate::gl!(game.vibration) as u16).wrapping_neg(),
    );
    SetGpuReg(
        REG_OFFSET_BG2VOFS,
        (crate::gl!(game.vibration) as u16).wrapping_neg(),
    );
    SetGpuReg(
        REG_OFFSET_BG3VOFS,
        (crate::gl!(game.vibration) as u16).wrapping_neg(),
    );
    if crate::gl!(game.endGame()) != 0 {
        if crate::gl!(game.timer) >= MAX_TIME {
            crate::gl!(game.timer = MAX_TIME);
            RunOrScheduleCommand(CMD_TIMES_UP, SCHEDULE_CMD, crate::global::Link::NULL);
        } else {
            RunOrScheduleCommand(CMD_FINISH_GAME, SCHEDULE_CMD, crate::global::Link::NULL);
        }
        crate::gl!(game.cmdTimer = 0);
        crate::gl!(game.cmdState = 0);
        return 0;
    } else {
        HandlePlayerInput(game);
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Cmd_FinishGame(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            crate::gl!(game.gameState = STATE_FINISHED);
            PlaySE(SE_M_STRENGTH);
            BlendPalettes(PALETTES_ALL, 8, 1023);
            crate::gl!(game.gfx.counter = 2);
        }
        1 => {
            if ({
                crate::gl!(game.gfx.counter -= 1);
                crate::gl!(game.gfx.counter)
            }) != 255
            {
                return 0;
            }
            BlendPalettes(PALETTES_ALL, 0, 1023);
            crate::gl!(game.gfx.vibrationIdx = 4);
            crate::gl!(game.gfx.counter = 0);
            crate::gl!(
                game.gfx.numVibrations =
                    sIntroOutroVibrationData[crate::gl!(game.gfx.vibrationIdx)][0] as u8
            );
        }
        2 => {
            crate::gl!(
                game.vibration = sIntroOutroVibrationData[crate::gl!(game.gfx.vibrationIdx)]
                    [crate::gl!(game.gfx.counter)] as i16
            );
            SetGpuReg(
                REG_OFFSET_BG0VOFS,
                (crate::gl!(game.vibration) as u16).wrapping_neg(),
            );
            SetGpuReg(
                REG_OFFSET_BG2VOFS,
                (crate::gl!(game.vibration) as u16).wrapping_neg(),
            );
            SetGpuReg(
                REG_OFFSET_BG3VOFS,
                (crate::gl!(game.vibration) as u16).wrapping_neg(),
            );
            if ({
                crate::gl!(game.gfx.counter += 1);
                crate::gl!(game.gfx.counter)
            }) < crate::gl!(game.gfx.numVibrations)
            {
                return 0;
            }
            if crate::gl!(game.gfx.vibrationIdx) != 0 {
                crate::gl!(game.gfx.vibrationIdx -= 1);
                crate::gl!(
                    game.gfx.numVibrations =
                        sIntroOutroVibrationData[crate::gl!(game.gfx.vibrationIdx)][0] as u8
                );
                crate::gl!(game.gfx.counter = 0);
                return 0;
            }
        }
        3 => {
            crate::gl!(game.vibration = 0);
            SetGpuReg(REG_OFFSET_BG0VOFS, 0);
            SetGpuReg(REG_OFFSET_BG2VOFS, 0);
            SetGpuReg(REG_OFFSET_BG3VOFS, 0);
        }
        4 => {
            if AreEffectsFinished(game, crate::gl!(&game.gfx)) == 0 {
                return 0;
            }
            Rfu_SetLinkStandbyCallback();
            crate::gl!(game.cmdTimer = 0);
        }
        5 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            RunOrScheduleCommand(CMD_CALC_RESULTS, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdTimer = 0);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_HandleTimeUp(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            crate::gl!(game.gameState = STATE_TIMES_UP);
            PlaySE(SE_FAILURE);
            BlendPalettes(PALETTES_ALL, 8, 31);
            crate::gl!(game.gfx.counter = 4);
        }
        1 => {
            if ({
                crate::gl!(game.gfx.counter -= 1);
                crate::gl!(game.gfx.counter)
            }) != 255
            {
                return 0;
            }
            BlendPalettes(PALETTES_ALL, 0, 31);
            crate::gl!(game.gfx.counter = 0);
        }
        2 => {
            if AreEffectsFinished(game, crate::gl!(&game.gfx)) == 0 {
                return 0;
            }
            Rfu_SetLinkStandbyCallback();
            crate::gl!(game.cmdTimer = 0);
            SetGpuReg(REG_OFFSET_BG0VOFS, 0);
            SetGpuReg(REG_OFFSET_BG2VOFS, 0);
            SetGpuReg(REG_OFFSET_BG3VOFS, 0);
        }
        3 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!(game.powder),
                STR_CONV_MODE_LEFT_ALIGN,
                6,
            );
            SetPrintMessageArgs(args, MSG_TIMES_UP, F_MSG_CLEAR, 0, 0);
            crate::gl!(game.nextCmd = CMD_SAVE);
            RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdTimer = 0);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_TabulateResults(
    game: crate::global::Ref<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut i: u8 = 0;
    let mut j: u8 = 0;
    let mut tempPlayerId: u8 = 0;
    let mut temp1: i32 = 0;
    let mut temp2: i32 = 0;
    let mut tempStat: u16 = 0;
    match crate::gl!(game.cmdState) {
        0 => {
            crate::c::fill(
                crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast::<u8>(),
                0,
                4,
            );
            if crate::gl!(game.players[crate::gl!(game.localId)].timePressingA)
                > crate::gl!(game.timer)
            {
                crate::gl!(
                    game.players[crate::gl!(game.localId)].timePressingA = crate::gl!(game.timer)
                );
            }
            crate::gl!(
                game.sendCmd[0] = crate::gl!(game.players[crate::gl!(game.localId)].timePressingA)
            );
            SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast(),
                2,
            );
        }
        1 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.cmdTimer = 0);
        }
        2 => {
            if GetBlockReceivedStatus()
                != sReceivedPlayerBitmasks[crate::gl!(game.playerCount) as i32 - 2]
            {
                return 0;
            }
            i = 0;
            while i < crate::gl!(game.playerCount) {
                crate::gl!(game.players[i].timePressingA = crate::gl!(gBlockRecvBuffer[i][0]));
                i += 1;
            }
            crate::gl!(game.cmdTimer = 0);
            crate::gl!(game.sendCmd[0] = 0);
            ResetBlockReceivedFlags();
            if crate::gl!(game.localId) == 0 {
                crate::gl!(game.cmdState = 3);
            } else {
                crate::gl!(game.cmdState = 6);
            }
            return 0;
        }
        3 => {
            crate::c::fill(
                crate::global::Loan::to(crate::gl!(&game.results)).cast::<u8>(),
                0,
                48,
            );
            crate::gl!(game.results.time = crate::gl!(game.timer));
            crate::gl!(
                game.results.targetPressesPerSec = div_i32(
                    crate::gl!(game.targetAPresses) as i32,
                    crate::gl!(game.timer) as i32 / 60
                ) as u16
            );
            temp1 = MathUtil_Mul32((crate::gl!(game.numBigSparkles) as i32) << 8, 12800);
            temp1 =
                MathUtil_Div32(temp1, (crate::gl!(game.numBigSparkleChecks) as i32) << 8) + 12800;
            temp1 >>= 8;
            crate::gl!(game.results.silkiness = temp1 as u16 & 0x7F);
            temp1 <<= 8;
            temp1 = MathUtil_Div32(temp1, 25600);
            temp2 = (crate::gl!(game.powder) * crate::gl!(game.playerCount) as i32) << 8;
            temp2 = MathUtil_Mul32(temp2, temp1);
            crate::gl!(game.results.powder = (temp2 >> 8) as u32);
            crate::gl!(game.results.playerIdsRanked[0][7] = (Random() as i32 % 3) as u8);
            i = 0;
            while i < crate::gl!(game.playerCount) {
                crate::gl!(game.results.playerIdsRanked[0][i] = i);
                crate::gl!(game.results.playerIdsRanked[1][i] = i);
                crate::gl!(game.results.stats[0][i] = crate::gl!(game.players[i].numAPresses));
                crate::gl!(game.results.totalAPresses += crate::gl!(game.results.stats[0][i]));
                match crate::gl!(game.results.playerIdsRanked[0][7]) {
                    RESULTS_PAGE_NEATNESS => {
                        if crate::gl!(game.players[i].numAPresses) != 0 {
                            temp1 = crate::gl!(game.players[i].maxNeatInputStreak) as i32;
                            temp1 <<= 8;
                            temp1 = MathUtil_Mul32(temp1, 25600);
                            temp2 = crate::gl!(game.players[i].numAPresses) as i32;
                            temp2 <<= 8;
                            temp2 = MathUtil_Div32(temp1, temp2);
                        } else {
                            temp2 = 0;
                        }
                    }
                    RESULTS_PAGE_COOPERATIVE => {
                        if crate::gl!(game.players[i].numAPresses) != 0 {
                            temp1 = crate::gl!(game.players[i].numSyncedAPresses) as i32;
                            temp1 <<= 8;
                            temp1 = MathUtil_Mul32(temp1, 25600);
                            temp2 = crate::gl!(game.players[i].numAPresses) as i32;
                            temp2 <<= 8;
                            temp2 = MathUtil_Div32(temp1, temp2);
                        } else {
                            temp2 = 0;
                        }
                    }
                    RESULTS_PAGE_POWER => {
                        if crate::gl!(game.players[i].numAPresses) == 0 {
                            temp2 = 0;
                        } else if crate::gl!(game.players[i].timePressingA)
                            >= crate::gl!(game.timer)
                        {
                            temp2 = 25600;
                        } else {
                            temp1 = crate::gl!(game.players[i].timePressingA) as i32;
                            temp1 <<= 8;
                            temp1 = MathUtil_Mul32(temp1, 25600);
                            temp2 = crate::gl!(game.timer) as i32;
                            temp2 <<= 8;
                            temp2 = MathUtil_Div32(temp1, temp2);
                        }
                    }
                    _ => {}
                }
                temp2 >>= 4;
                crate::gl!(game.results.stats[1][i] = temp2 as u16);
                i += 1;
            }
        }
        4 => {
            i = 0;
            while (i as i32) < crate::gl!(game.playerCount) as i32 - 1 {
                j = crate::gl!(game.playerCount) - 1;
                while j > i {
                    if crate::gl!(game.results.stats[0][j as i32 - 1])
                        < crate::gl!(game.results.stats[0][j])
                    {
                        tempStat = crate::gl!(game.results.stats[0][j]);
                        crate::gl!(
                            game.results.stats[0][j] =
                                crate::gl!(game.results.stats[0][j as i32 - 1])
                        );
                        crate::gl!(game.results.stats[0][j as i32 - 1] = tempStat);
                        tempPlayerId = crate::gl!(game.results.playerIdsRanked[0][j]);
                        crate::gl!(
                            game.results.playerIdsRanked[0][j] =
                                crate::gl!(game.results.playerIdsRanked[0][j as i32 - 1])
                        );
                        crate::gl!(game.results.playerIdsRanked[0][j as i32 - 1] = tempPlayerId);
                    }
                    if crate::gl!(game.results.stats[1][j as i32 - 1])
                        < crate::gl!(game.results.stats[1][j])
                    {
                        tempStat = crate::gl!(game.results.stats[1][j]);
                        crate::gl!(
                            game.results.stats[1][j] =
                                crate::gl!(game.results.stats[1][j as i32 - 1])
                        );
                        crate::gl!(game.results.stats[1][j as i32 - 1] = tempStat);
                        tempPlayerId = crate::gl!(game.results.playerIdsRanked[1][j]);
                        crate::gl!(
                            game.results.playerIdsRanked[1][j] =
                                crate::gl!(game.results.playerIdsRanked[1][j as i32 - 1])
                        );
                        crate::gl!(game.results.playerIdsRanked[1][j as i32 - 1] = tempPlayerId);
                    }
                    j -= 1;
                }
                i += 1;
            }
            SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&game.results)).cast(),
                48,
            );
        }
        5 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.cmdTimer = 0);
        }
        6 => {
            if GetBlockReceivedStatus() != 1 {
                return 0;
            }
            crate::c::fill(
                crate::global::Loan::to(crate::gl!(&game.results)).cast::<u8>(),
                0,
                48,
            );
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(&game.results)).cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[0])).cast::<u8>(),
                48,
            );
            ResetBlockReceivedFlags();
            crate::gl!(game.cmdTimer = 0);
        }
        7 => {
            SaveResults();
            RunOrScheduleCommand(CMD_SHOW_RESULTS, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.gameState = STATE_RESULTS_PRESSES);
            crate::gl!(game.cmdState = 0);
            crate::gl!(game.newDepth = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_ShowResults(
    game: crate::global::Ref<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            if OpenResultsWindow(game, crate::gl!(&game.gfx)) == 0 {
                return 0;
            }
        }
        1 => {
            CopyBgTilemapBufferToVram(0);
            crate::gl!(game.gfx.counter = 30);
        }
        2 => {
            if crate::gl!(game.gfx.counter) != 0 {
                crate::gl!(game.gfx.counter -= 1);
                return 0;
            }
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON == 0 {
                return 0;
            }
            PlaySE(SE_SELECT);
            CloseResultsWindow(game);
        }
        3 => {
            if crate::gl!(game.gameState) < STATE_RESULTS_CRUSHING {
                crate::gl!(game.gameState += 1);
                crate::gl!(game.cmdState = 0);
                return 0;
            }
        }
        4 => {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!(game.powder),
                STR_CONV_MODE_LEFT_ALIGN,
                6,
            );
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                GetBerryPowder() as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                6,
            );
            SetPrintMessageArgs(args, MSG_POWDER, 3, 0, 0);
            crate::gl!(game.nextCmd = CMD_SAVE);
            RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_SaveGame(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            if crate::gl!(game.timer) >= MAX_TIME {
                HideTimer(crate::gl!(&game.gfx));
            }
            SetPrintMessageArgs(args, MSG_COMM_STANDBY, 0, 0, 1);
            crate::gl!(game.nextCmd = CMD_SAVE);
            RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        1 => {
            Rfu_SetLinkStandbyCallback();
        }
        2 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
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
            CopyWindowToVram(0, COPYWIN_FULL);
            CreateTask(Some(Task_LinkFullSave), 0);
        }
        3 => {
            if FuncIsActiveTask(Some(Task_LinkFullSave)) != 0 {
                return 0;
            }
        }
        4 => {
            RunOrScheduleCommand(CMD_ASK_PLAY_AGAIN, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.gameState = STATE_PLAY_AGAIN);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_AskPlayAgain(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut input: i8 = 0;
    match crate::gl!(game.cmdState) {
        0 => {
            SetPrintMessageArgs(args, MSG_PLAY_AGAIN, 0, 0, 1);
            crate::gl!(game.nextCmd = CMD_ASK_PLAY_AGAIN as u8);
            RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        1 => {
            DisplayYesNoMenuDefaultYes();
        }
        2 => {
            input = Menu_ProcessInputNoWrapClearOnChoose();
            if input != -2 {
                crate::c::fill(
                    crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast::<u8>(),
                    0,
                    12,
                );
                if input == 0 {
                    if HasAtLeastOneBerry() != 0 {
                        crate::gl!(game.playAgainState = PLAY_AGAIN_YES);
                    } else {
                        crate::gl!(game.playAgainState = PLAY_AGAIN_NO_BERRIES);
                    }
                } else {
                    crate::gl!(game.playAgainState = PLAY_AGAIN_NO);
                }
                ClearDialogWindowAndFrame(0, TRUE);
                SetPrintMessageArgs(args, MSG_COMM_STANDBY, 0, 0, 0);
                crate::gl!(game.nextCmd = CMD_COMM_PLAY_AGAIN);
                RunOrScheduleCommand(CMD_PRINT_MSG, SCHEDULE_CMD, crate::global::Link::NULL);
                crate::gl!(game.cmdState = 0);
            }
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_CommunicatePlayAgainResponses(
    game: crate::global::Ref<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut i: u8 = 0;
    match crate::gl!(game.cmdState) {
        0 => {
            Rfu_SetLinkStandbyCallback();
        }
        1 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.sendCmd[0] = crate::gl!(game.playAgainState));
            crate::gl!(game.recvCmd[0] = 0);
            SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&game.sendCmd[0])).cast(),
                2,
            );
        }
        2 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            crate::gl!(game.cmdTimer = 0);
        }
        3 => {
            if GetBlockReceivedStatus()
                != sReceivedPlayerBitmasks[crate::gl!(game.playerCount) as i32 - 2]
            {
                return 0;
            }
            i = 0;
            while i < crate::gl!(game.playerCount) {
                crate::gl!(game.recvCmd[0] += crate::gl!(gBlockRecvBuffer[i][0]));
                i += 1;
            }
            if crate::gl!(game.recvCmd[0]) != 0 {
                RunOrScheduleCommand(CMD_PLAY_AGAIN_NO, SCHEDULE_CMD, crate::global::Link::NULL);
            } else {
                RunOrScheduleCommand(CMD_PLAY_AGAIN_YES, SCHEDULE_CMD, crate::global::Link::NULL);
            }
            ResetBlockReceivedFlags();
            crate::gl!(game.sendCmd[0] = 0);
            crate::gl!(game.recvCmd[0] = 0);
            crate::gl!(game.cmdTimer = 0);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_PlayAgain(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 1, 0, 16, 0);
            UpdatePaletteFade();
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
        }
        2 => {
            ClearDialogWindowAndFrame(0, TRUE);
            ResetCrusherPos(game);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            UpdatePaletteFade();
        }
        3 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            RunOrScheduleCommand(CMD_ASK_PICK_BERRY, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.gameState = STATE_PICK_BERRY);
            crate::gl!(game.cmdState = 0);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_StopGame(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            DrawDialogueFrame(0, 0);
            if crate::gl!(game.playAgainState) == PLAY_AGAIN_NO_BERRIES {
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sMessages[5],
                    crate::gl!(game.textSpeed),
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
            } else {
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sMessages[6],
                    crate::gl!(game.textSpeed),
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
            }
            CopyWindowToVram(0, COPYWIN_FULL);
        }
        1 => {
            if IsTextPrinterActive(0) != 0 {
                return 0;
            }
            crate::gl!(game.gfx.counter = 120);
        }
        2 => {
            if crate::gl!(game.gfx.counter) != 0 {
                crate::gl!(game.gfx.counter -= 1);
            } else {
                RunOrScheduleCommand(CMD_CLOSE_LINK, SCHEDULE_CMD, crate::global::Link::NULL);
                crate::gl!(game.cmdState = 0);
            }
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_CloseLink(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    match crate::gl!(game.cmdState) {
        0 => {
            Rfu_SetLinkStandbyCallback();
        }
        1 => {
            if IsLinkTaskFinished() == 0 {
                return 0;
            }
            SetCloseLinkCallback();
        }
        2 => {
            if gReceivedRemoteLinkPlayers.get() != 0 {
                return 0;
            }
            crate::gl!(game.nextCmd = CMD_QUIT);
            RunOrScheduleCommand(CMD_HIDE_GAME, SCHEDULE_CMD, crate::global::Link::NULL);
            crate::gl!(game.cmdState = 2);
            return 0;
        }
        _ => {}
    }
    crate::gl!(game.cmdState += 1);
    0
}
pub(crate) fn Cmd_Quit(
    game: &crate::global::Global<BerryCrushGame>,
    args: crate::global::Loan<'_, u8>,
) -> u32 {
    QuitBerryCrush(None);
    0
}
pub(crate) fn ResetGame(game: &crate::global::Global<BerryCrushGame>) {
    IncrementGameStat(GAME_STAT_PLAYED_BERRY_CRUSH);
    crate::gl!(game.unused = 0);
    crate::gl!(game.cmdTimer = 0);
    crate::gl!(game.gameState = STATE_RESET);
    crate::gl!(game.playAgainState = 0);
    crate::gl!(game.powder = 0);
    crate::gl!(game.targetAPresses = 0);
    crate::gl!(game.totalAPresses = 0);
    crate::gl!(game.targetDepth = 0);
    crate::gl!(game.newDepth = 0);
    crate::gl!(game.set_noRoomForPowder(FALSE));
    crate::gl!(game.set_newRecord(FALSE));
    crate::gl!(game.set_playedSound(FALSE));
    crate::gl!(game.set_endGame(FALSE));
    crate::gl!(game.set_bigSparkle(FALSE));
    crate::gl!(game.set_sparkleAmount(0));
    crate::gl!(game.leaderTimer = 0);
    crate::gl!(game.timer = 0);
    crate::gl!(game.bigSparkleCounter = 0);
    crate::gl!(game.numBigSparkleChecks = -1);
    crate::gl!(game.numBigSparkles = 0);
    crate::gl!(game.sparkleCounter = 0);
    for i in 0..(MAX_RFU_PLAYERS as u8) {
        crate::gl!(game.players[i].berryId = 65535);
        crate::gl!(game.players[i].inputTime = 0);
        crate::gl!(game.players[i].neatInputStreak = 0);
        crate::gl!(game.players[i].timeSincePrevInput = 1);
        crate::gl!(game.players[i].maxNeatInputStreak = 0);
        crate::gl!(game.players[i].numAPresses = 0);
        crate::gl!(game.players[i].numSyncedAPresses = 0);
        crate::gl!(game.players[i].timePressingA = 0);
        crate::gl!(game.players[i].inputFlags = 0);
        crate::gl!(game.players[i].inputState = INPUT_STATE_NONE);
    }
}
fn SetPaletteFadeArgs(
    mut args: crate::global::Loan<'_, u8>,
    communicateAfter: u8,
    mut selectedPals: u32,
    delay: i8,
    startY: u8,
    targetY: u8,
    mut palette: u16,
) {
    *args = *crate::global::Loan::of(&mut selectedPals).cast::<u8>();
    *args.at(1) = *crate::global::Loan::of(&mut selectedPals)
        .cast::<u8>()
        .at(1);
    *args.at(2) = *crate::global::Loan::of(&mut selectedPals)
        .cast::<u8>()
        .at(2);
    *args.at(3) = *crate::global::Loan::of(&mut selectedPals)
        .cast::<u8>()
        .at(3);
    *args.at(4) = delay as u8;
    *args.at(5) = startY;
    *args.at(6) = targetY;
    *args.at(7) = *crate::global::Loan::of(&mut palette).cast::<u8>();
    *args.at(8) = *crate::global::Loan::of(&mut palette).cast::<u8>().at(1);
    *args.at(9) = communicateAfter;
}
fn SetPrintMessageArgs(
    mut args: crate::global::Loan<'_, u8>,
    msgId: u8,
    flags: u8,
    mut waitKeys: u16,
    followupState: u8,
) {
    *args = msgId;
    *args.at(1) = flags;
    *args.at(2) = *crate::global::Loan::of(&mut waitKeys).cast::<u8>();
    *args.at(3) = *crate::global::Loan::of(&mut waitKeys).cast::<u8>().at(1);
    *args.at(4) = followupState;
}
