//! Translated from `src/roulette.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    CopyBgTilemapBufferToVram, ResetBgsAndClearDma3BusyFlags, SetBgAttribute, ShowBg,
    UnsetBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::coins::{GetCoins, HideCoinsWindow, PrintCoinsString, SetCoins, ShowCoinsWindow};
#[allow(unused_imports)]
use crate::consts::*;
use crate::ffi::gSpecialVar_0x8004;
use crate::field_screen_effect::FieldCB_ContinueScriptHandleMusic;
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::m4a::{
    gMPlayInfo_SE1, gMPlayInfo_SE2, m4aMPlayPanpotControl, m4aSongNumStart,
    m4aSongNumStartOrChange, m4aSongNumStop,
};
use crate::menu::{
    ClearStdWindowAndFrame, DecompressAndCopyTileDataToVram, DisplayYesNoMenuDefaultYes,
    DrawStdWindowFrame, FreeTempTileDataBuffersIfPossible, InitTextBoxGfxAndPrinters,
    ResetTempTileDataBuffers, malloc_and_decompress,
};
use crate::menu_helpers::{
    DoYesNoFuncWithChoice, ResetAllBgsCoordinates, ResetVramOamAndBgCntRegs,
    SetVBlankHBlankCallbacksToNull,
};
use crate::overworld::{CB2_ReturnToField, GetGameStat, SetGameStat, gFieldCallback};
use crate::palette::{
    BeginHardwarePaletteFade, BeginNormalPaletteFade, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::palette_util::{
    FillTilemapRect, RouletteFlash_Add, RouletteFlash_Enable, RouletteFlash_Reset,
    RouletteFlash_Run, RouletteFlash_Stop, SetTilemapRect,
};
use crate::pokemon::{GetMonData2, gPlayerParty};
use crate::random::Random;
use crate::rtc::{RtcCalcLocalTime, gLocalTime};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::{LockPlayerFieldControls, UnlockPlayerFieldControls};
use crate::sound::{IsFanfareTaskInactive, IsSEPlaying, PlayCry_Normal, PlayFanfare, PlaySE};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeOamMatrix, FreeSpriteTilesByTag,
    LoadOam, ProcessSpriteCopyRequests, ResetSpriteData, gSpriteCoordOffsetX, gSpriteCoordOffsetY,
};
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_data_ptr, task_func, task_get, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::trig::{Cos2, Sin2};
use crate::tv::{
    AlertTVThatPlayerPlayedRoulette, IncrementDailyRouletteUses, TryPutFindThatGamerOnAir,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{CopyWindowToVram, FreeAllWindowBuffers};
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
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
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
const sStillStuck: usize = 0;
const sStuckOnWheelLeft: usize = 0;
const sState: usize = 1;
const tPayout: usize = 1;
const sSlotMidpointDist: usize = 2;
const tMultiplier: usize = 2;
const sBallAngle: usize = 3;
const sBallDistToCenter: usize = 4;
const sMonSpriteId: usize = 4;
const tSelectionId: usize = 4;
const sBallShadowSpriteId: usize = 5;
const tWonBet: usize = 5;
const sBallWheelAngle: usize = 6;
const sMonShadowSpriteId: usize = 6;
const tBallNum: usize = 6;
const tTotalBallNum: usize = 8;
const tConsecutiveWins: usize = 11;
const tWinningSquare: usize = 12;
const tCoins: usize = 13;
// Data tables (translate with cdata.py): sWheel_Pal sGrid_Tilemap sWheel_Tilemap sBgTemplates sWindowTemplates sGridSelections sRouletteSlots sTableMinBets sRouletteTables sFlashData_Colors sFlashData_PokeIcons sYesNoTable_AcceptMinBet sYesNoTable_KeepPlaying sFiller sShadow_Pal sBall_Pal sBallCounter_Pal sCursor_Pal sCredit_Pal sShroomish_Pal sTaillow_Pal sGridIcons_Pal sWynaut_Pal sAzurill_Pal sSkitty_Pal sMakuhita_Pal sUnused1_Pal sUnused2_Pal sUnused3_Pal sUnused4_Pal sBall_Gfx sBallCounter_Gfx sShroomishTaillow_Gfx sGridIcons_Gfx sWheelIcons_Gfx sShadow_Gfx sCursor_Gfx sSpritePalettes sOam_GridHeader sOam_GridIcon sOam_WheelIcon sAffineAnim_Unused1 sAffineAnims_Unused1 sAffineAnim_Unused2 sAffineAnims_Unused2 sSpriteSheet_WheelIcons sAnim_WheelIcons sAnim_WheelIcon_OrangeWynaut sAnim_WheelIcon_GreenAzurill sAnim_WheelIcon_PurpleSkitty sAnim_WheelIcon_OrangeMakuhita sAnim_WheelIcon_GreenWynaut sAnim_WheelIcon_PurpleAzurill sAnim_WheelIcon_OrangeSkitty sAnim_WheelIcon_GreenMakuhita sAnim_WheelIcon_PurpleWynaut sAnim_WheelIcon_OrangeAzurill sAnim_WheelIcon_GreenSkitty sAnim_WheelIcon_PurpleMakuhita sSpriteSheet_Headers sSpriteSheet_GridIcons sAnim_Headers sAnim_GridIcons sAnim_WynautHeader sAnim_AzurillHeader sAnim_SkittyHeader sAnim_MakuhitaHeader sAnim_OrangeHeader sAnim_GreenHeader sAnim_PurpleHeader sAnim_GridIcon_Wynaut sAnim_GridIcon_Azurill sAnim_GridIcon_Skitty sAnim_GridIcon_Makuhita sSpriteTemplates_PokeHeaders sSpriteTemplates_ColorHeaders sSpriteTemplates_GridIcons sSpriteTemplates_WheelIcons sOam_Credit sOam_CreditDigit sOam_Multiplier sOam_BallCounter sSpriteSheets_Interface sAnim_CreditDigit sAnims_CreditDigit sAnim_Multiplier sAnims_Multiplier sAnim_BallCounter sAnims_BallCounter sSpriteTemplate_Credit sSpriteTemplate_CreditDigit sSpriteTemplate_Multiplier sSpriteTemplate_BallCounter sSpriteTemplate_Cursor sOam_Ball sSpriteSheet_Ball sAnim_Ball_RollFast sAnim_Ball_RollMedium sAnim_Ball_RollSlow sAnim_Ball_StopOnFrame1 sAnim_Ball_StopOnFrame3 sAnim_Ball_StopOnFrame4 sAnim_Ball_Still sAnim_Ball_StopOnFrame2 sAnims_Ball sSpriteTemplate_Ball sOam_WheelCenter sSpriteSheet_WheelCenter sSpriteTemplate_WheelCenter sOam_Shroomish sOam_Taillow sSpriteSheet_ShroomishTaillow sAnim_Shroomish sAnim_Taillow_WingDown_Left sAnim_Taillow_WingDown_Right sAnim_Taillow_FlapSlow_Left sAnim_Taillow_FlapSlow_Right sAnim_Taillow_FlapFast_Left sAnim_Taillow_FlapFast_Right sAnims_Shroomish sAnims_Taillow sSpriteTemplate_Shroomish sSpriteTemplate_Taillow sOam_ShroomishBallShadow sOam_ShroomishShadow sOam_TaillowShadow sSpriteSheet_Shadow sAffineAnim_Unused3 sAffineAnim_TaillowShadow sAffineAnims_Unused3 sAffineAnims_TaillowShadow sAffineAnim_Unused4 sAffineAnims_Unused4 sAnim_ShroomishBallShadow sAnim_UnstickMonShadow sAnims_ShroomishBallShadow sAnims_UnstickMonShadow sSpriteTemplate_ShroomishShadow sSpriteTemplate_TaillowShadow sShroomishShadowAlphas

/// `struct Roulette`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Roulette {
    pub unk0: u8,
    pub shroomishShadowTimer: u8,
    pub partySpeciesFlags: u8,
    bits_3: u8,
    bits_4: u8,
    pub hitFlags: u32,
    pub hitSquares: CArray<u8, 6>,
    pub pokeHits: CArray<u8, 4>,
    pub colorHits: CArray<u8, 3>,
    pub minBet: u8,
    bits_26: u8,
    pub betSelection: CArray<u8, 6>,
    pub wheelDelayTimer: u8,
    pub wheelSpeed: u8,
    pub wheelDelay: u8,
    pub wheelAngle: i16,
    pub gridX: i16,
    pub selectionRectDrawState: i16,
    pub updateGridHighlight: i16,
    pub wheelRotation: OamMatrix,
    pub shroomishShadowAlpha: u16,
    pub ball: crate::global::Link<Sprite>,
    pub spriteIds: CArray<u8, 64>,
    pub curBallSpriteId: u8,
    pub ballState: u8,
    pub hitSlot: u8,
    pub stuckHitSlot: u8,
    pub ballTravelDist: i16,
    pub ballTravelDistFast: i16,
    pub ballTravelDistMed: u16,
    pub ballTravelDistSlow: u16,
    pub ballAngle: f32,
    pub ballAngleSpeed: f32,
    pub ballAngleAccel: f32,
    pub ballDistToCenter: f32,
    pub ballFallSpeed: f32,
    pub ballFallAccel: f32,
    pub varA0: f32,
    pub playTaskId: u8,
    pub spinTaskId: u8,
    pub filler_1: CArray<u8, 2>,
    pub taskWaitDelay: u16,
    pub taskWaitKey: u16,
    pub nextTask: Option<fn(u8)>,
    pub filler_2: CArray<u8, 4>,
    pub prevTask: Option<fn(u8)>,
    pub flashUtil: RouletteFlashUtil,
    pub tilemapBuffers: CArray<CArray<u16, 1024>, 7>,
    pub gridTilemap: crate::global::Link<u16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Roulette {}

impl Roulette {
    #[inline(always)]
    pub fn useTaillow(&self) -> u8 {
        ((self.bits_3 as u32) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_useTaillow(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !0x1f) | (v & 0x1f);
    }
    #[inline(always)]
    pub fn ballStuck(&self) -> u8 {
        ((self.bits_3 as u32 >> 5) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ballStuck(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !(0x1 << 5)) | ((v & 0x1) << 5);
    }
    #[inline(always)]
    pub fn ballUnstuck(&self) -> u8 {
        ((self.bits_3 as u32 >> 6) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ballUnstuck(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !(0x1 << 6)) | ((v & 0x1) << 6);
    }
    #[inline(always)]
    pub fn ballRolling(&self) -> u8 {
        ((self.bits_3 as u32 >> 7) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_ballRolling(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !(0x1 << 7)) | ((v & 0x1) << 7);
    }
    #[inline(always)]
    pub fn tableId(&self) -> u8 {
        ((self.bits_4 as u32) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_tableId(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !0x3) | (v & 0x3);
    }
    #[inline(always)]
    pub fn unused(&self) -> u8 {
        ((self.bits_4 as u32 >> 2) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_unused(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1f << 2)) | ((v & 0x1f) << 2);
    }
    #[inline(always)]
    pub fn isSpecialRate(&self) -> u8 {
        ((self.bits_4 as u32 >> 7) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_isSpecialRate(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1 << 7)) | ((v & 0x1) << 7);
    }
    #[inline(always)]
    pub fn curBallNum(&self) -> u8 {
        ((self.bits_26 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_curBallNum(&mut self, v: u8) {
        self.bits_26 = (self.bits_26 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn unk1(&self) -> u8 {
        ((self.bits_26 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_unk1(&mut self, v: u8) {
        self.bits_26 = (self.bits_26 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for Roulette {}

unsafe impl Sync for Roulette {}

/// `struct GridSelection`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GridSelection {
    pub spriteIdOffset: u8,
    bits_1: u8,
    pub row: u8,
    pub x: u8,
    pub y: u8,
    pub var05: u8,
    pub tilemapOffset: u8,
    pub flag: u32,
    pub inSelectionFlags: u32,
    pub flashFlags: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for GridSelection {}

impl GridSelection {
    #[inline(always)]
    pub fn baseMultiplier(&self) -> u8 {
        ((self.bits_1 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_baseMultiplier(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn column(&self) -> u8 {
        ((self.bits_1 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_column(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for GridSelection {}

unsafe impl Sync for GridSelection {}

/// `struct RouletteSlot`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RouletteSlot {
    pub id1: u8,
    pub id2: u8,
    pub gridSquare: u8,
    pub flag: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RouletteSlot {}

unsafe impl Sync for RouletteSlot {}

/// `struct RouletteTable`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RouletteTable {
    pub minBet: u8,
    pub randDistanceHigh: u8,
    pub randDistanceLow: u8,
    pub wheelSpeed: u8,
    pub wheelDelay: u8,
    pub shroomish: Shroomish,
    pub taillow: Taillow,
    pub ballSpeed: u16,
    pub baseTravelDist: u16,
    pub var1C: f32,
}

unsafe impl Sync for RouletteTable {}

/// `struct Shroomish`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Shroomish {
    pub startAngle: u16,
    pub dropAngle: u16,
    pub fallSlowdown: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Shroomish {}

unsafe impl Sync for Shroomish {}

/// `struct Taillow`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Taillow {
    pub baseDropDelay: u16,
    pub rightStartAngle: u16,
    pub leftStartAngle: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Taillow {}

unsafe impl Sync for Taillow {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Roulette>() == 14720);
    assert!(offset_of!(Roulette, unk0) == 0);
    assert!(offset_of!(Roulette, shroomishShadowTimer) == 1);
    assert!(offset_of!(Roulette, partySpeciesFlags) == 2);
    assert!(offset_of!(Roulette, bits_3) == 3);
    assert!(offset_of!(Roulette, bits_4) == 4);
    assert!(offset_of!(Roulette, hitFlags) == 8);
    assert!(offset_of!(Roulette, hitSquares) == 12);
    assert!(offset_of!(Roulette, pokeHits) == 18);
    assert!(offset_of!(Roulette, colorHits) == 22);
    assert!(offset_of!(Roulette, minBet) == 25);
    assert!(offset_of!(Roulette, bits_26) == 26);
    assert!(offset_of!(Roulette, betSelection) == 27);
    assert!(offset_of!(Roulette, wheelDelayTimer) == 33);
    assert!(offset_of!(Roulette, wheelSpeed) == 34);
    assert!(offset_of!(Roulette, wheelDelay) == 35);
    assert!(offset_of!(Roulette, wheelAngle) == 36);
    assert!(offset_of!(Roulette, gridX) == 38);
    assert!(offset_of!(Roulette, selectionRectDrawState) == 40);
    assert!(offset_of!(Roulette, updateGridHighlight) == 42);
    assert!(offset_of!(Roulette, wheelRotation) == 44);
    assert!(offset_of!(Roulette, shroomishShadowAlpha) == 52);
    assert!(offset_of!(Roulette, ball) == 56);
    assert!(offset_of!(Roulette, spriteIds) == 60);
    assert!(offset_of!(Roulette, curBallSpriteId) == 124);
    assert!(offset_of!(Roulette, ballState) == 125);
    assert!(offset_of!(Roulette, hitSlot) == 126);
    assert!(offset_of!(Roulette, stuckHitSlot) == 127);
    assert!(offset_of!(Roulette, ballTravelDist) == 128);
    assert!(offset_of!(Roulette, ballTravelDistFast) == 130);
    assert!(offset_of!(Roulette, ballTravelDistMed) == 132);
    assert!(offset_of!(Roulette, ballTravelDistSlow) == 134);
    assert!(offset_of!(Roulette, ballAngle) == 136);
    assert!(offset_of!(Roulette, ballAngleSpeed) == 140);
    assert!(offset_of!(Roulette, ballAngleAccel) == 144);
    assert!(offset_of!(Roulette, ballDistToCenter) == 148);
    assert!(offset_of!(Roulette, ballFallSpeed) == 152);
    assert!(offset_of!(Roulette, ballFallAccel) == 156);
    assert!(offset_of!(Roulette, varA0) == 160);
    assert!(offset_of!(Roulette, playTaskId) == 164);
    assert!(offset_of!(Roulette, spinTaskId) == 165);
    assert!(offset_of!(Roulette, filler_1) == 166);
    assert!(offset_of!(Roulette, taskWaitDelay) == 168);
    assert!(offset_of!(Roulette, taskWaitKey) == 170);
    assert!(offset_of!(Roulette, nextTask) == 172);
    assert!(offset_of!(Roulette, filler_2) == 176);
    assert!(offset_of!(Roulette, prevTask) == 180);
    assert!(offset_of!(Roulette, flashUtil) == 184);
    assert!(offset_of!(Roulette, tilemapBuffers) == 380);
    assert!(offset_of!(Roulette, gridTilemap) == 14716);
    assert!(size_of::<GridSelection>() == 20);
    assert!(offset_of!(GridSelection, spriteIdOffset) == 0);
    assert!(offset_of!(GridSelection, bits_1) == 1);
    assert!(offset_of!(GridSelection, row) == 2);
    assert!(offset_of!(GridSelection, x) == 3);
    assert!(offset_of!(GridSelection, y) == 4);
    assert!(offset_of!(GridSelection, var05) == 5);
    assert!(offset_of!(GridSelection, tilemapOffset) == 6);
    assert!(offset_of!(GridSelection, flag) == 8);
    assert!(offset_of!(GridSelection, inSelectionFlags) == 12);
    assert!(offset_of!(GridSelection, flashFlags) == 16);
    assert!(size_of::<RouletteSlot>() == 8);
    assert!(offset_of!(RouletteSlot, id1) == 0);
    assert!(offset_of!(RouletteSlot, id2) == 1);
    assert!(offset_of!(RouletteSlot, gridSquare) == 2);
    assert!(offset_of!(RouletteSlot, flag) == 4);
    assert!(size_of::<RouletteTable>() == 32);
    assert!(offset_of!(RouletteTable, minBet) == 0);
    assert!(offset_of!(RouletteTable, randDistanceHigh) == 1);
    assert!(offset_of!(RouletteTable, randDistanceLow) == 2);
    assert!(offset_of!(RouletteTable, wheelSpeed) == 3);
    assert!(offset_of!(RouletteTable, wheelDelay) == 4);
    assert!(offset_of!(RouletteTable, shroomish) == 8);
    assert!(offset_of!(RouletteTable, taillow) == 16);
    assert!(offset_of!(RouletteTable, ballSpeed) == 24);
    assert!(offset_of!(RouletteTable, baseTravelDist) == 26);
    assert!(offset_of!(RouletteTable, var1C) == 28);
    assert!(size_of::<Shroomish>() == 8);
    assert!(offset_of!(Shroomish, startAngle) == 0);
    assert!(offset_of!(Shroomish, dropAngle) == 2);
    assert!(offset_of!(Shroomish, fallSlowdown) == 4);
    assert!(size_of::<Taillow>() == 8);
    assert!(offset_of!(Taillow, baseDropDelay) == 0);
    assert!(offset_of!(Taillow, rightStartAngle) == 2);
    assert!(offset_of!(Taillow, leftStartAngle) == 4);
};

const BALLS_PER_ROUND: u8 = 6;
const BALL_STATE_LANDED: u8 = 255;
const BALL_STATE_ROLLING: u8 = 0;
const BALL_STATE_STUCK: u8 = 1;
const COL_AZURILL: u8 = 2;
const COL_MAKUHITA: u8 = 4;
const COL_SKITTY: u8 = 3;
const COL_WYNAUT: u8 = 1;
const DEGREES_PER_SLOT: u16 = 30;
const FLASH_ICON: i32 = 13;
const FLASH_ICON_2: i32 = 14;
const FLASH_ICON_3: i32 = 15;
const F_FLASH_ICON: i32 = 8192;
const F_FLASH_OUTER_EDGES: u16 = 4096;
const F_ORANGE_ROW: u32 = 32;
const GFXTAG_BALL: u16 = 12;
const GFXTAG_SHADOW: u16 = 14;
const GFXTAG_SHROOMISH_TAILLOW: u16 = 13;
const HAS_SHROOMISH: u8 = 1;
const HAS_TAILLOW: u8 = 2;
const MAX_MULTIPLIER: i16 = 12;
const NO_DELAY: u16 = 65535;
const NUM_BOARD_COLORS: u8 = 3;
const NUM_BOARD_POKES: u8 = 4;
const NUM_GRID_SELECTIONS: u8 = 19;
const NUM_ROULETTE_SLOTS: u8 = 12;
const ROW_GREEN: u8 = 10;
const ROW_ORANGE: u8 = 5;
const ROW_PURPLE: u8 = 15;
const SELECTION_NONE: u8 = 0;
const SELECT_STATE_DRAW: i16 = 1;
const SELECT_STATE_ERASE: i16 = 255;
const SELECT_STATE_UPDATE: i16 = 2;
const SELECT_STATE_WAIT: i16 = 0;
const SLOT_MIDPOINT: i16 = 14;
const SPR_BALL_COUNTER_1: i32 = 26;
const SPR_BALL_COUNTER_2: i32 = 27;
const SPR_BALL_COUNTER_3: i32 = 28;
const SPR_CLEAR_MON: i32 = 55;
const SPR_CLEAR_MON_SHADOW_1: i32 = 56;
const SPR_CLEAR_MON_SHADOW_2: i32 = 57;
const SPR_COLOR_HEADER_1: i32 = 45;
const SPR_CREDIT: i32 = 20;
const SPR_CREDIT_DIG_1: i32 = 21;
const SPR_GRID_BALL_1: i32 = 49;
const SPR_GRID_ICON_ORANGE_WYNAUT: i32 = 29;
const SPR_MULTIPLIER: i32 = 25;
const SPR_POKE_HEADER_1: i32 = 41;
const SPR_WHEEL_BALL_1: i32 = 0;
const SPR_WHEEL_ICON_GREEN_AZURILL: i32 = 8;
const SPR_WHEEL_ICON_ORANGE_MAKUHITA: i32 = 10;
const SPR_WHEEL_ICON_ORANGE_WYNAUT: i32 = 7;
const SPR_WHEEL_ICON_PURPLE_SKITTY: i32 = 9;
const SPR_WIN_SLOT_CURSOR: i32 = 48;
const SQU_GREEN_MAKUHITA: i16 = 14;
const SQU_GREEN_WYNAUT: i16 = 11;
const SQU_ORANGE_MAKUHITA: i16 = 9;
const SQU_ORANGE_WYNAUT: i16 = 6;

static sBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::roulette::sBgTemplates).cast());
static sFlashData_Colors: Table<CArray<RouletteFlashSettings, 13>> =
    Table((&raw const crate::data::roulette::sFlashData_Colors).cast());
static sFlashData_PokeIcons: Table<CArray<RouletteFlashSettings, 3>> =
    Table((&raw const crate::data::roulette::sFlashData_PokeIcons).cast());
static sGridSelections: Table<CArray<GridSelection, 20>> =
    Table((&raw const crate::data::roulette::sGridSelections).cast());
static sGrid_Tilemap: Table<CArray<u32, 105>> =
    Table((&raw const crate::data::roulette::sGrid_Tilemap).cast());
static sRouletteSlots: Table<CArray<RouletteSlot, 12>> =
    Table((&raw const crate::data::roulette::sRouletteSlots).cast());
static sRouletteTables: Table<CArray<RouletteTable, 2>> =
    Table((&raw const crate::data::roulette::sRouletteTables).cast());
static sShroomishShadowAlphas: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::roulette::sShroomishShadowAlphas).cast());
static sSpritePalettes: Table<CArray<SpritePalette, 13>> =
    Table((&raw const crate::data::roulette::sSpritePalettes).cast());
static sSpriteSheet_Ball: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_Ball).cast());
static sSpriteSheet_GridIcons: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_GridIcons).cast());
static sSpriteSheet_Headers: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_Headers).cast());
static sSpriteSheet_Shadow: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_Shadow).cast());
static sSpriteSheet_ShroomishTaillow: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_ShroomishTaillow).cast());
static sSpriteSheet_WheelCenter: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_WheelCenter).cast());
static sSpriteSheet_WheelIcons: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::roulette::sSpriteSheet_WheelIcons).cast());
static sSpriteSheets_Interface: Table<CArray<CompressedSpriteSheet, 6>> =
    Table((&raw const crate::data::roulette::sSpriteSheets_Interface).cast());
static sSpriteTemplate_Ball: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_Ball).cast());
static sSpriteTemplate_BallCounter: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_BallCounter).cast());
static sSpriteTemplate_Credit: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_Credit).cast());
static sSpriteTemplate_CreditDigit: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_CreditDigit).cast());
static sSpriteTemplate_Cursor: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_Cursor).cast());
static sSpriteTemplate_Multiplier: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_Multiplier).cast());
static sSpriteTemplate_Shroomish: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_Shroomish).cast());
static sSpriteTemplate_ShroomishShadow: Table<CArray<SpriteTemplate, 2>> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_ShroomishShadow).cast());
static sSpriteTemplate_Taillow: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_Taillow).cast());
static sSpriteTemplate_TaillowShadow: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_TaillowShadow).cast());
static sSpriteTemplate_WheelCenter: Table<SpriteTemplate> =
    Table((&raw const crate::data::roulette::sSpriteTemplate_WheelCenter).cast());
static sSpriteTemplates_ColorHeaders: Table<CArray<SpriteTemplate, 3>> =
    Table((&raw const crate::data::roulette::sSpriteTemplates_ColorHeaders).cast());
static sSpriteTemplates_GridIcons: Table<CArray<SpriteTemplate, 4>> =
    Table((&raw const crate::data::roulette::sSpriteTemplates_GridIcons).cast());
static sSpriteTemplates_PokeHeaders: Table<CArray<SpriteTemplate, 4>> =
    Table((&raw const crate::data::roulette::sSpriteTemplates_PokeHeaders).cast());
static sSpriteTemplates_WheelIcons: Table<CArray<SpriteTemplate, 12>> =
    Table((&raw const crate::data::roulette::sSpriteTemplates_WheelIcons).cast());
static sTableMinBets: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::roulette::sTableMinBets).cast());
static sWheel_Pal: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::roulette::sWheel_Pal).cast());
static sWheel_Tilemap: Table<CArray<u32, 104>> =
    Table((&raw const crate::data::roulette::sWheel_Tilemap).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::roulette::sWindowTemplates).cast());
static sYesNoTable_AcceptMinBet: Table<YesNoFuncTable> =
    Table((&raw const crate::data::roulette::sYesNoTable_AcceptMinBet).cast());
static sYesNoTable_KeepPlaying: Table<YesNoFuncTable> =
    Table((&raw const crate::data::roulette::sYesNoTable_KeepPlaying).cast());

pub(crate) static sRoulette: crate::global::Slot<Roulette> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTextWindowId: crate::global::Global<u8> = crate::global::Global::new(0);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Loan<'_, u8>,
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
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub(crate) fn CB2_Roulette() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    if crate::gl!((sRoulette.r()).flashUtil.enabled) != 0 {
        RouletteFlash_Run(crate::gl!(&(sRoulette.r()).flashUtil));
    }
}
pub(crate) fn VBlankCB_Roulette() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    UpdateWheelPosition();
    SetGpuReg(
        REG_OFFSET_BG1HOFS,
        0x200 - crate::gl!((sRoulette.r()).gridX) as u16,
    );
    if crate::gl!((sRoulette.r()).shroomishShadowTimer) != 0 {
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            crate::gl!((sRoulette.r()).shroomishShadowAlpha),
        );
    }
    if crate::gl!((sRoulette.r()).updateGridHighlight) != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(
                        crate::gl!(&raw(sRoulette.r()).tilemapBuffers[2][224]) as usize as u32
                    );
                    (dmaRegs.at(1))
                        .write_volatile((0x6002000_usize as *mut c_void as *mut u8).at(448)
                            as *mut c_void as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800001a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
        crate::gl!((sRoulette.r()).updateGridHighlight = FALSE as i16);
    }
    'l5: {
        let sw1: i16 = crate::gl!((sRoulette.r()).selectionRectDrawState);
        let mut fall = false;
        if sw1 == SELECT_STATE_DRAW {
            SetBgAttribute(0, BG_ATTR_CHARBASEINDEX, 0);
            ShowBg(0);
            {
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs
                            .write_volatile(crate::gl!(&raw(sRoulette.r()).tilemapBuffers[0][224])
                                as usize as u32);
                        (dmaRegs.at(1))
                            .write_volatile((0x600f800_usize as *mut c_void as *mut u8).at(448)
                                as *mut c_void as usize
                                as u32);
                        dmaRegs.at(2).write_volatile(0x800001a0);
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
            crate::gl!((sRoulette.r()).selectionRectDrawState = SELECT_STATE_UPDATE);
            break 'l5;
        }
        if sw1 == SELECT_STATE_UPDATE {
            {
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs
                            .write_volatile(crate::gl!(&raw(sRoulette.r()).tilemapBuffers[0][224])
                                as usize as u32);
                        (dmaRegs.at(1))
                            .write_volatile((0x600f800_usize as *mut c_void as *mut u8).at(448)
                                as *mut c_void as usize
                                as u32);
                        dmaRegs.at(2).write_volatile(0x800001a0);
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
            break 'l5;
        }
        if sw1 == SELECT_STATE_ERASE {
            fall = true;
            SetBgAttribute(0, BG_ATTR_CHARBASEINDEX, 2);
            ShowBg(0);
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(
                                (0x600f800_usize as *mut c_void as *mut u8).at(448) as *mut c_void
                                    as usize as u32,
                            );
                            dmaRegs.at(2).write_volatile(0x810001a0);
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
            crate::gl!((sRoulette.r()).selectionRectDrawState = SELECT_STATE_WAIT);
        }
        if fall || sw1 == SELECT_STATE_WAIT {
            break 'l5;
        }
    }
}
fn InitRouletteBgAndWindows() {
    let mut size: u32 = 0;
    sRoulette.alloc_zeroed(14720);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(1, crate::global::Link::first(&sBgTemplates), 3);
    SetBgTilemapBuffer(
        0,
        crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])).cast(),
    );
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[2][0])).cast(),
    );
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[6][0])).cast(),
    );
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    InitTextBoxGfxAndPrinters();
    sTextWindowId.set(0);
    crate::gl!(
        (sRoulette.r()).gridTilemap = malloc_and_decompress(
            crate::global::Rom::of(&*sGrid_Tilemap).link().cast(),
            crate::global::Loan::of(&mut size),
        )
        .cast()
    );
}
fn FreeRoulette() {
    Free(crate::gl!((sRoulette.r()).gridTilemap).cast());
    crate::gl!((sRoulette.r()).gridTilemap = crate::global::Link::NULL);
    FreeAllWindowBuffers();
    UnsetBgTilemapBuffer(0);
    UnsetBgTilemapBuffer(1);
    UnsetBgTilemapBuffer(2);
    ResetBgsAndClearDma3BusyFlags(0);
    crate::c::fill(sRoulette.link().cast::<u8>(), 0, 14720);
    Free(sRoulette.link().cast());
    sRoulette.clear();
}
fn InitRouletteTableData() {
    let bgColors: CArray<u16, 3> = CArray([10392, 6762, 10392]);
    crate::gl!((sRoulette.r()).set_tableId(gSpecialVar_0x8004.get() as u8 & 1));
    if gSpecialVar_0x8004.get() as i32 & ROULETTE_SPECIAL_RATE != 0 {
        crate::gl!((sRoulette.r()).set_isSpecialRate(TRUE));
    }
    crate::gl!(
        (sRoulette.r()).wheelSpeed =
            sRouletteTables[crate::gl!((sRoulette.r()).tableId())].wheelSpeed
    );
    crate::gl!(
        (sRoulette.r()).wheelDelay =
            sRouletteTables[crate::gl!((sRoulette.r()).tableId())].wheelDelay
    );
    crate::gl!(
        (sRoulette.r()).minBet = sTableMinBets[crate::gl!((sRoulette.r()).tableId()) as i32
            + crate::gl!((sRoulette.r()).isSpecialRate()) as i32 * 2]
    );
    crate::gl!((sRoulette.r()).set_unk1(1));
    if crate::gl!((sRoulette.r()).minBet) == 1 {
        crate::gl!(
            gPlttBufferUnfaded[0] = {
                crate::gl!(
                    gPlttBufferUnfaded[81] = {
                        crate::gl!(
                            gPlttBufferFaded[0] = {
                                crate::gl!(gPlttBufferFaded[81] = bgColors[0]);
                                crate::gl!(gPlttBufferFaded[81])
                            }
                        );
                        crate::gl!(gPlttBufferFaded[0])
                    }
                );
                crate::gl!(gPlttBufferUnfaded[81])
            }
        );
    } else {
        crate::gl!(
            gPlttBufferUnfaded[0] = {
                crate::gl!(
                    gPlttBufferUnfaded[81] = {
                        crate::gl!(
                            gPlttBufferFaded[0] = {
                                crate::gl!(gPlttBufferFaded[81] = bgColors[1]);
                                crate::gl!(gPlttBufferFaded[81])
                            }
                        );
                        crate::gl!(gPlttBufferFaded[0])
                    }
                );
                crate::gl!(gPlttBufferUnfaded[81])
            }
        );
    }
    RouletteFlash_Reset(crate::gl!(&(sRoulette.r()).flashUtil));
    let mut i: u8 = 0;
    while i < 13 {
        RouletteFlash_Add(
            crate::gl!(&(sRoulette.r()).flashUtil),
            i,
            crate::global::Rom::of(&sFlashData_Colors[i]).link().r(),
        );
        i += 1;
    }
    for i in 0..(PARTY_SIZE as u8) {
        match GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG) {
            SPECIES_SHROOMISH => {
                crate::gl!((sRoulette.r()).partySpeciesFlags |= HAS_SHROOMISH);
            }
            304 => {
                crate::gl!((sRoulette.r()).partySpeciesFlags |= HAS_TAILLOW);
            }
            _ => {}
        }
    }
    RtcCalcLocalTime();
}
pub(crate) fn CB2_LoadRoulette() {
    let mut taskId: u8 = 0;
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            SetVBlankHBlankCallbacksToNull();
            ResetVramOamAndBgCntRegs();
            ResetAllBgsCoordinates();
        }
        1 => {
            InitRouletteBgAndWindows();
            DeactivateAllTextPrinters();
            SetGpuReg(REG_OFFSET_BLDCNT, 9216);
            SetGpuReg(REG_OFFSET_BLDALPHA, 1546);
        }
        2 => {
            ResetPaletteFade();
            ResetSpriteData();
            ResetTasks();
            ResetTempTileDataBuffers();
        }
        3 => {
            LoadPalette(crate::global::Rom::of(&*sWheel_Pal).link().cast(), 0, 448);
            DecompressAndCopyTileDataToVram(
                1,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gRouletteMenu_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                2,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gRouletteWheel_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
        }
        4 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return;
            }
            InitRouletteTableData();
            CopyToBgTilemapBuffer(
                2,
                crate::global::Rom::of(&*sWheel_Tilemap).link().cast(),
                0,
                0,
            );
        }
        5 => {
            LoadOrFreeMiscSpritePalettesAndSheets(FALSE);
            CreateWheelBallSprites();
            CreateWheelCenterSprite();
            CreateInterfaceSprites();
            CreateGridSprites();
            CreateGridBallSprites();
            CreateWheelIconSprites();
        }
        6 => {
            AnimateSprites();
            BuildOamBuffer();
            SetCreditDigits(GetCoins());
            SetBallCounterNumLeft(BALLS_PER_ROUND);
            SetMultiplierSprite(SELECTION_NONE);
            DrawGridBackground(SELECTION_NONE);
            DrawStdWindowFrame(sTextWindowId.get(), FALSE);
            AddTextPrinterParameterized(
                sTextWindowId.get(),
                FONT_NORMAL,
                crate::label!(Roulette_Text_ControlsInstruction).link(),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
            gSpriteCoordOffsetX.set(-60);
            gSpriteCoordOffsetY.set(0);
        }
        7 => {
            SetGpuReg(0x0, 4160);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
        }
        8 => {
            EnableInterrupts(INTR_FLAG_VBLANK);
            SetVBlankCallback(Some(VBlankCB_Roulette));
            BeginHardwarePaletteFade(0xFF, 0, 16, 0, 1);
            taskId = {
                crate::gl!((sRoulette.r()).playTaskId = CreateTask(Some(Task_StartPlaying), 0));
                crate::gl!((sRoulette.r()).playTaskId)
            };
            task_set(taskId, tBallNum, BALLS_PER_ROUND as i16);
            task_set(taskId, tCoins, GetCoins() as i16);
            AlertTVThatPlayerPlayedRoulette(GetCoins());
            crate::gl!((sRoulette.r()).spinTaskId = CreateTask(Some(Task_SpinWheel), 1));
            SetMainCallback2(Some(CB2_Roulette));
            return;
        }
        _ => {}
    }
    crate::gl!(gMain.state += 1);
}
pub(crate) fn Task_SpinWheel(taskId: u8) {
    if ({
        let t1 = crate::gl!((sRoulette.r()).wheelDelayTimer);
        crate::gl!((sRoulette.r()).wheelDelayTimer += 1);
        t1
    }) == crate::gl!((sRoulette.r()).wheelDelay)
    {
        crate::gl!((sRoulette.r()).wheelDelayTimer = 0);
        if ({
            crate::gl!((sRoulette.r()).wheelAngle -= crate::gl!((sRoulette.r()).wheelSpeed) as i16);
            crate::gl!((sRoulette.r()).wheelAngle)
        }) < 0
        {
            crate::gl!(
                (sRoulette.r()).wheelAngle = 360 - crate::gl!((sRoulette.r()).wheelSpeed) as i16
            );
        }
    }
    let mut sin: i16 = Sin2(crate::gl!((sRoulette.r()).wheelAngle) as u16);
    let cos: i16 = Cos2(crate::gl!((sRoulette.r()).wheelAngle) as u16);
    sin /= 16;
    crate::gl!(
        (sRoulette.r()).wheelRotation.a = {
            crate::gl!((sRoulette.r()).wheelRotation.d = cos / 16);
            crate::gl!((sRoulette.r()).wheelRotation.d)
        }
    );
    crate::gl!((sRoulette.r()).wheelRotation.b = sin);
    crate::gl!((sRoulette.r()).wheelRotation.c = -sin);
}
pub(crate) fn Task_StartPlaying(taskId: u8) {
    if UpdatePaletteFade() == 0 {
        SetGpuReg(REG_OFFSET_BLDCNT, 9216);
        SetGpuReg(REG_OFFSET_BLDALPHA, 2056);
        task_set(taskId, tBallNum, 0);
        ResetBallDataForNewSpin(taskId);
        ResetHits();
        HideWheelBalls();
        DrawGridBackground(SELECTION_NONE);
        SetBallCounterNumLeft(BALLS_PER_ROUND);
        StartTaskAfterDelayOrInput(taskId, Some(Task_ContinuePlaying), NO_DELAY, 3);
    }
}
pub(crate) fn Task_AskKeepPlaying(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DrawStdWindowFrame(sTextWindowId.get(), FALSE);
    AddTextPrinterParameterized(
        sTextWindowId.get(),
        FONT_NORMAL,
        crate::label!(Roulette_Text_KeepPlaying).link(),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sYesNoTable_KeepPlaying).link().r(),
    );
}
pub(crate) fn Task_ContinuePlaying(taskId: u8) {
    ClearStdWindowAndFrame(0, TRUE);
    task_set_func(taskId, Some(Task_SelectFirstEmptySquare));
}
pub(crate) fn Task_StopPlaying(taskId: u8) {
    DestroyTask(crate::gl!((sRoulette.r()).spinTaskId));
    ExitRoulette(taskId);
}
fn UpdateGridSelectionRect(selectionId: u8) {
    let mut temp0: u8 = 0;
    let mut temp1: u8 = 0;
    match selectionId {
        SELECTION_NONE => {
            FillTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                0,
                14,
                7,
                16,
                13,
            );
        }
        COL_WYNAUT | COL_AZURILL | COL_SKITTY | COL_MAKUHITA => {
            temp0 = selectionId * 3 + 14;
            FillTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                0,
                14,
                7,
                16,
                13,
            );
            SetTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                crate::gl!((sRoulette.r()).gridTilemap).at(281),
                temp0,
                7,
                3,
                13,
            );
        }
        ROW_ORANGE | ROW_GREEN | ROW_PURPLE => {
            temp1 = ((selectionId as i32 - 1) / 5) as u8 * 3 + 10;
            FillTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                0,
                14,
                7,
                16,
                13,
            );
            SetTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                crate::gl!((sRoulette.r()).gridTilemap).at(320),
                14,
                temp1,
                16,
                3,
            );
        }
        _ => {
            temp0 = (selectionId as i32 % 5) as u8 * 3 + 14;
            temp1 = ((selectionId as i32 - 1) / 5) as u8 * 3 + 7;
            FillTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                0,
                14,
                7,
                16,
                13,
            );
            SetTilemapRect(
                crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[0][0])),
                crate::gl!((sRoulette.r()).gridTilemap).at(272),
                temp0,
                temp1,
                3,
                3,
            );
        }
    }
}
fn UpdateGridSelection(taskId: u8) {
    SetMultiplierSprite(task_get(taskId, tSelectionId) as u8);
    UpdateGridSelectionRect(task_get(taskId, tSelectionId) as u8);
}
pub(crate) fn Task_StartHandleBetGridInput(taskId: u8) {
    crate::gl!((sRoulette.r()).selectionRectDrawState = SELECT_STATE_DRAW);
    UpdateGridSelectionRect(task_get(taskId, tSelectionId) as u8);
    crate::gl!((sRoulette.r()).wheelDelay = 2);
    crate::gl!((sRoulette.r()).wheelDelayTimer = 0);
    task_set_func(taskId, Some(Task_HandleBetGridInput));
}
pub(crate) fn Task_SelectFirstEmptySquare(taskId: u8) {
    let mut i: i16 = 0;
    if crate::gl!((sRoulette.r()).hitFlags) & F_ORANGE_ROW != 0 {
        i = SQU_GREEN_WYNAUT;
        while i < SQU_GREEN_MAKUHITA {
            if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[i].flag == 0 {
                break;
            }
            i += 1;
        }
    } else {
        i = SQU_ORANGE_WYNAUT;
        while i <= SQU_ORANGE_MAKUHITA {
            if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[i].flag == 0 {
                break;
            }
            i += 1;
        }
    }
    task_set(taskId, tSelectionId, i);
    ResetBallDataForNewSpin(taskId);
    DrawGridBackground(task_get(taskId, tSelectionId) as u8);
    SetMultiplierSprite(task_get(taskId, tSelectionId) as u8);
    FlashSelectionOnWheel(task_get(taskId, tSelectionId) as u8);
    task_set(taskId, 1, 0);
    task_set_func(taskId, Some(Task_StartHandleBetGridInput));
}
fn CanMoveSelectionInDir(mut selectionId: crate::global::Loan<'_, i16>, dir: u8) -> u8 {
    let mut temp1: i8 = 0;
    let mut temp: i8 = 0;
    let moveOffsets: CArray<i8, 4> = CArray([-5, 5, -1, 1]);
    let originalSelection: i8 = *selectionId as i8;
    match dir {
        0 | 1 => {
            temp1 = (*selectionId % 5) as i8;
            temp = temp1 + ROW_PURPLE as i8;
            if temp1 == SELECTION_NONE as i8 {
                temp1 = 5;
            }
        }
        2 | 3 => {
            temp1 = (*selectionId / 5) as i8 * 5;
            temp = temp1 + COL_MAKUHITA as i8;
            if temp1 == SELECTION_NONE as i8 {
                temp1 = 1;
            }
        }
        _ => {}
    }
    *selectionId += moveOffsets[dir] as i16;
    if *selectionId < temp1 as i16 {
        *selectionId = temp as i16;
    }
    if *selectionId > temp as i16 {
        *selectionId = temp1 as i16;
    }
    if *selectionId != originalSelection as i16 {
        return TRUE;
    }
    FALSE
}
fn ProcessBetGridInput(taskId: u8) {
    let mut headerOffset: u8 = 0;
    let mut dirPressed: u8 = FALSE;
    if (crate::gl!(gMain.newKeys) as i32 & DPAD_UP == 0
        || ({
            dirPressed = TRUE;
            dirPressed
        }) != 0
            && CanMoveSelectionInDir(task_data_ptr(taskId, tSelectionId), 0) != 0)
        && (crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN == 0
            || ({
                dirPressed = 1;
                dirPressed
            }) != 0
                && CanMoveSelectionInDir(task_data_ptr(taskId, tSelectionId), 1) != 0)
        && (crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT == 0
            || ({
                dirPressed = TRUE;
                dirPressed
            }) != 0
                && CanMoveSelectionInDir(task_data_ptr(taskId, tSelectionId), 2) != 0)
        && (crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT == 0
            || ({
                dirPressed = TRUE;
                dirPressed
            }) != 0
                && CanMoveSelectionInDir(task_data_ptr(taskId, tSelectionId), 3) != 0)
        && dirPressed != 0
    {
        DrawGridBackground(task_get(taskId, tSelectionId) as u8);
        UpdateGridSelection(taskId);
        task_set(taskId, 1, 0);
        PlaySE(SE_SELECT);
        RouletteFlash_Stop(crate::gl!(&(sRoulette.r()).flashUtil), 0xFFFF);
        crate::gl!((sRoulette.r()).flashUtil.palettes[13].set_available({
            crate::gl!((sRoulette.r()).flashUtil.palettes[14].set_available({
                crate::gl!((sRoulette.r()).flashUtil.palettes[15].set_available(FALSE));
                crate::gl!((sRoulette.r()).flashUtil.palettes[15].available())
            }));
            crate::gl!((sRoulette.r()).flashUtil.palettes[14].available())
        }));
        FlashSelectionOnWheel(task_get(taskId, tSelectionId) as u8);
        for i in 0..NUM_BOARD_POKES {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i0 =
                                crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1]);
                            crate::gl!(gSprites[gl_i0].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i1 = crate::gl!(
                                    (sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1]
                                );
                                crate::gl!(gSprites[gl_i1].anims)
                            })
                            .get()
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
        }
        if task_get(taskId, tSelectionId) as u16 as i32 - 1 < COL_MAKUHITA as i32
            && crate::gl!((sRoulette.r()).hitFlags)
                & sGridSelections[task_get(taskId, tSelectionId)].flag
                == 0
        {
            headerOffset = task_get(taskId, tSelectionId) as u8 - 1;
            crate::gl!(
                gSprites[crate::gl!(
                    (sRoulette.r()).spriteIds[headerOffset as i32 + SPR_POKE_HEADER_1]
                )]
                .oam
                .set_tileNum(
                    ({
                        let gl_i2 = crate::gl!(
                            (sRoulette.r()).spriteIds[headerOffset as i32 + SPR_POKE_HEADER_1]
                        );
                        crate::gl!(gSprites[gl_i2].sheetTileStart)
                    }) + {
                        /* SAFETY: the game is the only user, as in C. */
                        ({
                            let gl_i3 = crate::gl!(
                                (sRoulette.r()).spriteIds[headerOffset as i32 + SPR_POKE_HEADER_1]
                            );
                            crate::gl!(gSprites[gl_i3].anims)
                        })
                        .get()
                        .at(1)
                        .get()
                        .r#type()
                    } as u16,
                )
            );
        }
    }
}
pub(crate) fn Task_StartSpin(taskId: u8) {
    IncrementDailyRouletteUses();
    crate::gl!((sRoulette.r()).selectionRectDrawState = SELECT_STATE_ERASE);
    if crate::gl!((sRoulette.r()).minBet) == 1 {
        crate::gl!((sRoulette.r()).wheelDelay = 1);
    } else {
        crate::gl!((sRoulette.r()).wheelDelay = 0);
    }
    crate::gl!((sRoulette.r()).wheelDelayTimer = 0);
    task_set(taskId, 1, 32);
    task_set_func(taskId, Some(Task_SlideGridOffscreen));
}
pub(crate) fn Task_PlaceBet(taskId: u8) {
    crate::gl!(
        (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())] =
            task_get(taskId, tSelectionId) as u8
    );
    task_set(
        taskId,
        tMultiplier,
        GetMultiplier(crate::gl!(
            (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())]
        )) as i16,
    );
    SetMultiplierSprite(crate::gl!(
        (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())]
    ));
    if ({
        task_set(
            taskId,
            tCoins,
            task_get(taskId, tCoins) - (crate::gl!((sRoulette.r()).minBet) as i16),
        );
        task_get(taskId, tCoins)
    }) < 0
    {
        task_set(taskId, tCoins, 0);
    }
    SetCreditDigits(task_get(taskId, tCoins) as u16);
    task_set_func(taskId, Some(Task_StartSpin));
}
pub(crate) fn Task_HandleBetGridInput(taskId: u8) {
    ProcessBetGridInput(taskId);
    match task_get(taskId, 1) {
        0 => {
            UpdateGridSelectionRect(task_get(taskId, tSelectionId) as u8);
            task_set(taskId, 1, task_get(taskId, 1) + 1);
        }
        30 => {
            UpdateGridSelectionRect(SELECTION_NONE);
            task_set(taskId, 1, task_get(taskId, 1) + 1);
        }
        59 => {
            task_set(taskId, 1, 0);
        }
        _ => {
            task_set(taskId, 1, task_get(taskId, 1) + 1);
        }
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        if crate::gl!((sRoulette.r()).hitFlags)
            & sGridSelections[task_get(taskId, tSelectionId)].flag
            != 0
        {
            PlaySE(SE_BOO);
        } else {
            m4aSongNumStart(SE_SHOP);
            task_set_func(taskId, Some(Task_PlaceBet));
        }
    }
}
pub(crate) fn Task_SlideGridOffscreen(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 1);
        task_set(taskId, 1, task_get(taskId, 1) - 1);
        t1
    }) > 0
    {
        if task_get(taskId, 1) > 2 {
            gSpriteCoordOffsetX.set(gSpriteCoordOffsetX.get() + (2));
        }
        if ({
            crate::gl!((sRoulette.r()).gridX += 4);
            crate::gl!((sRoulette.r()).gridX)
        }) == 104
        {
            {
                let gl_i4 = crate::gl!((sRoulette.r()).spriteIds[25]);
                crate::gl!(
                    gSprites[gl_i4].callback =
                        Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
                )
            };
        }
    } else {
        ShowHideGridIcons(1, 255);
        ShowHideGridBalls(1, 255);
        task_set_func(taskId, Some(Task_InitBallRoll));
        task_set(taskId, 1, 0);
    }
}
fn GetRandomForBallTravelDistance(ballNum: u16, rand: u16) -> u8 {
    match crate::gl!((sRoulette.r()).partySpeciesFlags) {
        HAS_SHROOMISH | HAS_TAILLOW => {
            if crate::gl!(gLocalTime.hours) > 3 && crate::gl!(gLocalTime.hours) < 10 {
                if ballNum < 12 || rand as i32 & 1 != 0 {
                    return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                        as i32
                        / 2) as u8;
                } else {
                    return 1;
                }
            } else if rand as i32 & 3 == 0 {
                return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                    as i32
                    / 2) as u8;
            } else {
                return sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow;
            }
        }
        3 => {
            if crate::gl!(gLocalTime.hours) > 3 && crate::gl!(gLocalTime.hours) < 11 {
                if ballNum < BALLS_PER_ROUND as u16 || rand as i32 & 1 != 0 {
                    return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                        as i32
                        / 2) as u8;
                } else {
                    return 1;
                }
            } else if rand as i32 & 1 != 0 && ballNum > BALLS_PER_ROUND as u16 {
                return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                    as i32
                    / 4) as u8;
            } else {
                return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                    as i32
                    / 2) as u8;
            }
        }
        _ => {
            if crate::gl!(gLocalTime.hours) > 3 && crate::gl!(gLocalTime.hours) < 10 {
                if rand as i32 & 3 == 0 {
                    return 1;
                } else {
                    return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                        as i32
                        / 2) as u8;
                }
            } else if rand as i32 & 3 == 0 {
                if ballNum > 12 {
                    return (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                        as i32
                        / 2) as u8;
                } else {
                    return sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow;
                }
            } else if rand as i32 & 32768 != 0 {
                if ballNum > 12 {
                    return sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow;
                } else {
                    return sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceHigh;
                }
            } else {
                return sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceHigh * 2;
            }
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_InitBallRoll(taskId: u8) {
    let mut startAngleId: i8 = 0;
    let mut travelDist: u16 = 0;
    let startAngles: CArray<u16, 4> = CArray([0, 180, 90, 270]);
    let rand: u16 = Random();
    let randmod: u16 = (rand as i32 % 100) as u16;
    crate::gl!((sRoulette.r()).curBallSpriteId = task_get(taskId, tBallNum) as u8);
    crate::gl!(
        (sRoulette.r()).ballState = {
            crate::gl!(
                (sRoulette.r()).hitSlot = {
                    crate::gl!((sRoulette.r()).stuckHitSlot = 0);
                    crate::gl!((sRoulette.r()).stuckHitSlot)
                }
            );
            crate::gl!((sRoulette.r()).hitSlot)
        }
    );
    let randTravelMod: u8 =
        GetRandomForBallTravelDistance(task_get(taskId, tTotalBallNum) as u16, rand);
    let randTravelDist: i8 =
        rem_i32(rand as i32, randTravelMod as i32) as i8 - (randTravelMod as i32 / 2) as i8;
    if crate::gl!(gLocalTime.hours) < 13 {
        startAngleId = 0;
    } else {
        startAngleId = 1;
    }
    if randmod < 80 {
        startAngleId *= 2;
    } else {
        startAngleId = (1 - startAngleId) * 2;
    }
    crate::gl!(
        (sRoulette.r()).ballTravelDist = ({
            travelDist = sRouletteTables[crate::gl!((sRoulette.r()).tableId())].baseTravelDist
                + randTravelDist as u16;
            travelDist
        }) as i16
    );
    travelDist = (({
        let v1: i16 = travelDist as i16;
        let mut f = v1 as f32;
        if v1 < 0 {
            f += 65536.0;
        }
        f
    }) / 5_f32) as u16;
    crate::gl!((sRoulette.r()).ballTravelDistFast = travelDist as i16 * 3);
    crate::gl!(
        (sRoulette.r()).ballTravelDistSlow = {
            crate::gl!((sRoulette.r()).ballTravelDistMed = travelDist);
            crate::gl!((sRoulette.r()).ballTravelDistMed)
        }
    );
    crate::gl!(
        (sRoulette.r()).ballAngle = {
            let v2: i16 = startAngles[(rand as i32 & 1) + startAngleId as i32] as i16;
            let mut f = v2 as f32;
            if v2 < 0 {
                f += 65536.0;
            }
            f
        }
    );
    crate::gl!(
        (sRoulette.r()).ballAngleSpeed = {
            let v3: i16 = sRouletteTables[crate::gl!((sRoulette.r()).tableId())].ballSpeed as i16;
            let mut f = v3 as f32;
            if v3 < 0 {
                f += 65536.0;
            }
            f
        }
    );
    crate::gl!(
        (sRoulette.r()).ballAngleAccel = ((crate::gl!((sRoulette.r()).ballAngleSpeed) * 0_f32)
            - crate::gl!((sRoulette.r()).ballAngleSpeed))
            / ({
                let v4: i16 = crate::gl!((sRoulette.r()).ballTravelDistFast);
                let mut f = v4 as f32;
                if v4 < 0 {
                    f += 65536.0;
                }
                f
            })
    );
    crate::gl!((sRoulette.r()).ballDistToCenter = 68_f32);
    crate::gl!((sRoulette.r()).ballFallAccel = 0_f32);
    crate::gl!(
        (sRoulette.r()).ballFallSpeed = -(8_f32
            / ({
                let v5: i16 = crate::gl!((sRoulette.r()).ballTravelDistFast);
                let mut f = v5 as f32;
                if v5 < 0 {
                    f += 65536.0;
                }
                f
            }))
    );
    crate::gl!((sRoulette.r()).varA0 = 36_f32);
    task_set_func(taskId, Some(Task_RollBall));
}
pub(crate) fn Task_RollBall(taskId: u8) {
    crate::gl!((sRoulette.r()).set_ballRolling(TRUE));
    crate::gl!(
        (sRoulette.r()).ball = {
            let gl_i5 =
                crate::gl!((sRoulette.r()).spriteIds[crate::gl!((sRoulette.r()).curBallSpriteId)]);
            crate::global::Loan::to(crate::gl!(&gSprites[gl_i5]))
        }
    );
    (*crate::gl!((sRoulette.r()).ball)).callback = Some(SpriteCB_RollBall_Start);
    task_set(taskId, tBallNum, task_get(taskId, tBallNum) + 1);
    task_set(taskId, tTotalBallNum, task_get(taskId, tTotalBallNum) + 1);
    SetBallCounterNumLeft(BALLS_PER_ROUND - task_get(taskId, tBallNum) as u8);
    m4aSongNumStart(SE_ROULETTE_BALL);
    task_set_func(taskId, Some(Task_RecordBallHit));
}
pub(crate) fn Task_RecordBallHit(taskId: u8) {
    if crate::gl!((sRoulette.r()).ballState) != BALL_STATE_ROLLING {
        if crate::gl!((sRoulette.r()).ballStuck()) != 0 {
            if crate::gl!((sRoulette.r()).ballUnstuck()) != 0 {
                crate::gl!((sRoulette.r()).set_ballUnstuck(FALSE));
                crate::gl!((sRoulette.r()).set_ballStuck(FALSE));
            }
        } else {
            if task_get(taskId, 1) == 0 {
                let won: u8 = IsHitInBetSelection(
                    RecordHit(taskId, crate::gl!((sRoulette.r()).hitSlot)),
                    crate::gl!(
                        (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())]
                    ),
                );
                task_set(taskId, tWonBet, won as i16);
                if won == TRUE {
                    RouletteFlash_Enable(
                        crate::gl!(&(sRoulette.r()).flashUtil),
                        F_FLASH_OUTER_EDGES,
                    );
                }
            }
            if task_get(taskId, 1) <= 60 {
                if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                    task_set(taskId, 1, 60);
                }
                task_set(taskId, 1, task_get(taskId, 1) + 1);
            } else {
                DrawGridBackground(crate::gl!(
                    (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())]
                ));
                ShowHideGridIcons(FALSE, task_get(taskId, tWinningSquare) as u8);
                ShowHideGridBalls(FALSE, task_get(taskId, tBallNum) as u8 - 1);
                task_set(taskId, 1, 32);
                task_set_func(taskId, Some(Task_SlideGridOnscreen));
            }
        }
    }
}
pub(crate) fn Task_SlideGridOnscreen(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 1);
        task_set(taskId, 1, task_get(taskId, 1) - 1);
        t1
    }) > 0
    {
        if task_get(taskId, 1) > 2 {
            gSpriteCoordOffsetX.set(gSpriteCoordOffsetX.get() - (2));
        }
        if ({
            crate::gl!((sRoulette.r()).gridX -= 4);
            crate::gl!((sRoulette.r()).gridX)
        }) == 104
        {
            {
                let gl_i6 = crate::gl!((sRoulette.r()).spriteIds[25]);
                crate::gl!(gSprites[gl_i6].callback = Some(SpriteCB_GridSquare))
            };
        }
    } else {
        ShowHideWinSlotCursor(task_get(taskId, tWinningSquare) as u8);
        if task_get(taskId, tWonBet) == TRUE as i16 {
            task_set(taskId, 1, 121);
        } else {
            task_set(taskId, 1, 61);
        }
        task_set_func(taskId, Some(Task_FlashBallOnWinningSquare));
    }
}
pub(crate) fn Task_FlashBallOnWinningSquare(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 1);
        task_set(taskId, 1, task_get(taskId, 1) - 1);
        t1
    }) > 1
    {
        match task_get(taskId, 1) % 16 {
            8 => {
                ShowHideGridIcons(FALSE, 255);
                ShowHideGridBalls(FALSE, 255);
            }
            0 => {
                ShowHideGridIcons(FALSE, task_get(taskId, tWinningSquare) as u8);
                ShowHideGridBalls(FALSE, task_get(taskId, tBallNum) as u8 - 1);
            }
            _ => {}
        }
    } else {
        StartTaskAfterDelayOrInput(taskId, Some(Task_PrintSpinResult), 30, 0);
    }
}
pub(crate) fn Task_TryIncrementWins(taskId: u8) {
    match task_get(taskId, tWonBet) {
        1 | 2 => {
            if IsFanfareTaskInactive() != 0 {
                let wins: u32 = GetGameStat(GAME_STAT_CONSECUTIVE_ROULETTE_WINS);
                if wins
                    < ({
                        task_set(
                            taskId,
                            tConsecutiveWins,
                            task_get(taskId, tConsecutiveWins) + 1,
                        );
                        task_get(taskId, tConsecutiveWins)
                    }) as u32
                {
                    SetGameStat(
                        GAME_STAT_CONSECUTIVE_ROULETTE_WINS,
                        task_get(taskId, tConsecutiveWins) as u32,
                    );
                }
                StartTaskAfterDelayOrInput(taskId, Some(Task_PrintPayout), NO_DELAY, 3);
            }
        }
        _ => {
            if IsSEPlaying() == 0 {
                task_set(taskId, tConsecutiveWins, 0);
                StartTaskAfterDelayOrInput(taskId, Some(Task_EndTurn), NO_DELAY, 3);
            }
        }
    }
}
pub(crate) fn Task_PrintSpinResult(taskId: u8) {
    match task_get(taskId, tWonBet) {
        1 | 2 => {
            if task_get(taskId, tMultiplier) == MAX_MULTIPLIER {
                PlayFanfare(MUS_SLOTS_JACKPOT);
                DrawStdWindowFrame(sTextWindowId.get(), FALSE);
                AddTextPrinterParameterized(
                    sTextWindowId.get(),
                    FONT_NORMAL,
                    crate::label!(Roulette_Text_Jackpot).link(),
                    0,
                    1,
                    TEXT_SKIP_DRAW,
                    None,
                );
                CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
            } else {
                PlayFanfare(MUS_SLOTS_WIN);
                DrawStdWindowFrame(sTextWindowId.get(), FALSE);
                AddTextPrinterParameterized(
                    sTextWindowId.get(),
                    FONT_NORMAL,
                    crate::label!(Roulette_Text_ItsAHit).link(),
                    0,
                    1,
                    TEXT_SKIP_DRAW,
                    None,
                );
                CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
            }
        }
        _ => {
            m4aSongNumStart(SE_FAILURE);
            DrawStdWindowFrame(sTextWindowId.get(), FALSE);
            AddTextPrinterParameterized(
                sTextWindowId.get(),
                FONT_NORMAL,
                crate::label!(Roulette_Text_NothingDoing).link(),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
        }
    }
    task_set(taskId, 1, 0);
    task_set_func(taskId, Some(Task_TryIncrementWins));
}
pub(crate) fn Task_GivePayout(taskId: u8) {
    match task_get(taskId, 7) {
        0 => {
            task_set(taskId, tCoins, task_get(taskId, tCoins) + 1);
            m4aSongNumStart(SE_PIN);
            SetCreditDigits(task_get(taskId, tCoins) as u16);
            if task_get(taskId, tCoins) >= MAX_COINS {
                task_set(taskId, tPayout, 0);
            } else {
                task_set(taskId, tPayout, task_get(taskId, tPayout) - 1);
                task_set(taskId, 7, task_get(taskId, 7) + 1);
            }
        }
        3 => {
            m4aSongNumStop(SE_PIN);
            task_set(taskId, 7, 0);
        }
        _ => {
            task_set(taskId, 7, task_get(taskId, 7) + 1);
        }
    }
    if task_get(taskId, tPayout) == 0 {
        StartTaskAfterDelayOrInput(taskId, Some(Task_EndTurn), NO_DELAY, 3);
    }
}
pub(crate) fn Task_PrintPayout(taskId: u8) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((sRoulette.r()).minBet) as i32 * task_get(taskId, tMultiplier) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::label!(Roulette_Text_YouveWonXCoins).link(),
    );
    DrawStdWindowFrame(sTextWindowId.get(), FALSE);
    AddTextPrinterParameterized(
        sTextWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
    task_set(
        taskId,
        tPayout,
        crate::gl!((sRoulette.r()).minBet) as i16 * task_get(taskId, tMultiplier),
    );
    task_set(taskId, 7, 0);
    task_set_func(taskId, Some(Task_GivePayout));
}
pub(crate) fn Task_EndTurn(taskId: u8) {
    RouletteFlash_Stop(crate::gl!(&(sRoulette.r()).flashUtil), 0xFFFF);
    crate::gl!((sRoulette.r()).flashUtil.palettes[13].set_available({
        crate::gl!((sRoulette.r()).flashUtil.palettes[14].set_available({
            crate::gl!((sRoulette.r()).flashUtil.palettes[15].set_available(FALSE));
            crate::gl!((sRoulette.r()).flashUtil.palettes[15].available())
        }));
        crate::gl!((sRoulette.r()).flashUtil.palettes[14].available())
    }));
    crate::gl!(
        gSprites[crate::gl!(
            (sRoulette.r()).spriteIds[SPR_WHEEL_ICON_ORANGE_WYNAUT
                + sGridSelections[task_get(taskId, tWinningSquare)].spriteIdOffset as i32]
        )]
        .set_invisible(TRUE as u16)
    );
    task_set_func(taskId, Some(Task_TryPrintEndTurnMsg));
}
pub(crate) fn Task_TryPrintEndTurnMsg(taskId: u8) {
    let i: u8 = 0;
    task_set(taskId, tSelectionId, i as i16);
    crate::gl!(
        (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())] = SELECTION_NONE
    );
    DrawGridBackground(SELECTION_NONE);
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[48])].set_invisible(TRUE as u16));
    for i in 0..NUM_BOARD_POKES {
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1])]
                .oam
                .set_tileNum(
                    ({
                        let gl_i7 =
                            crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1]);
                        crate::gl!(gSprites[gl_i7].sheetTileStart)
                    }) + {
                        /* SAFETY: the game is the only user, as in C. */
                        ({
                            let gl_i8 =
                                crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1]);
                            crate::gl!(gSprites[gl_i8].anims)
                        })
                        .get()
                        .get()
                        .r#type()
                    } as u16,
                )
        );
    }
    if task_get(taskId, tCoins) >= crate::gl!((sRoulette.r()).minBet) as i16 {
        if task_get(taskId, tBallNum) == BALLS_PER_ROUND as i16 {
            DrawStdWindowFrame(sTextWindowId.get(), FALSE);
            AddTextPrinterParameterized(
                sTextWindowId.get(),
                FONT_NORMAL,
                crate::label!(Roulette_Text_BoardWillBeCleared).link(),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
            StartTaskAfterDelayOrInput(taskId, Some(Task_ClearBoard), NO_DELAY, 3);
        } else if task_get(taskId, tCoins) == MAX_COINS {
            DrawStdWindowFrame(sTextWindowId.get(), FALSE);
            AddTextPrinterParameterized(
                sTextWindowId.get(),
                FONT_NORMAL,
                crate::label!(Roulette_Text_CoinCaseIsFull).link(),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
            StartTaskAfterDelayOrInput(taskId, Some(Task_AskKeepPlaying), NO_DELAY, 3);
        } else {
            task_set_func(taskId, Some(Task_AskKeepPlaying));
        }
    } else {
        DrawStdWindowFrame(sTextWindowId.get(), FALSE);
        AddTextPrinterParameterized(
            sTextWindowId.get(),
            FONT_NORMAL,
            crate::label!(Roulette_Text_NoCoinsLeft).link(),
            0,
            1,
            TEXT_SKIP_DRAW,
            None,
        );
        CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
        StartTaskAfterDelayOrInput(taskId, Some(Task_StopPlaying), 60, 3);
    }
}
pub(crate) fn Task_ClearBoard(taskId: u8) {
    task_set(taskId, tBallNum, 0);
    ResetBallDataForNewSpin(taskId);
    ResetHits();
    HideWheelBalls();
    DrawGridBackground(SELECTION_NONE);
    SetBallCounterNumLeft(BALLS_PER_ROUND);
    for i in 0..NUM_ROULETTE_SLOTS {
        crate::gl!(
            gSprites
                [crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_WHEEL_ICON_ORANGE_WYNAUT])]
            .set_invisible(FALSE as u16)
        );
    }
    if task_get(taskId, tCoins) == MAX_COINS {
        DrawStdWindowFrame(sTextWindowId.get(), FALSE);
        AddTextPrinterParameterized(
            sTextWindowId.get(),
            FONT_NORMAL,
            crate::label!(Roulette_Text_CoinCaseIsFull).link(),
            0,
            1,
            TEXT_SKIP_DRAW,
            None,
        );
        CopyWindowToVram(sTextWindowId.get(), COPYWIN_FULL);
        StartTaskAfterDelayOrInput(taskId, Some(Task_AskKeepPlaying), NO_DELAY, 3);
    } else {
        task_set_func(taskId, Some(Task_AskKeepPlaying));
    }
}
fn ExitRoulette(taskId: u8) {
    RouletteFlash_Stop(crate::gl!(&(sRoulette.r()).flashUtil), 0xFFFF);
    RouletteFlash_Reset(crate::gl!(&(sRoulette.r()).flashUtil));
    SetCoins(task_get(taskId, tCoins) as u16);
    if GetCoins() < crate::gl!((sRoulette.r()).minBet) as u16 {
        gSpecialVar_0x8004.set(TRUE as u16);
    } else {
        gSpecialVar_0x8004.set(FALSE as u16);
    }
    TryPutFindThatGamerOnAir(GetCoins());
    BeginHardwarePaletteFade(0xFF, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ExitRoulette));
}
pub(crate) fn Task_ExitRoulette(taskId: u8) {
    if UpdatePaletteFade() == 0 {
        SetVBlankCallback(None);
        gSpriteCoordOffsetX.set({
            gSpriteCoordOffsetY.set(0);
            gSpriteCoordOffsetY.get()
        });
        ResetVramOamAndBgCntRegs();
        ResetAllBgsCoordinates();
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        SetGpuReg(REG_OFFSET_BLDY, 0);
        FreeAllSpritePalettes();
        ResetPaletteFade();
        ResetSpriteData();
        FreeRoulette();
        crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
        SetMainCallback2(Some(CB2_ReturnToField));
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_WaitForNextTask(taskId: u8) {
    if crate::gl!((sRoulette.r()).taskWaitDelay) == 0
        || crate::gl!(gMain.newKeys) as i32 & crate::gl!((sRoulette.r()).taskWaitKey) as i32 != 0
    {
        task_set_func(taskId, crate::gl!((sRoulette.r()).nextTask));
        if crate::gl!((sRoulette.r()).taskWaitKey) > 0 {
            PlaySE(SE_SELECT);
        }
        crate::gl!((sRoulette.r()).nextTask = None);
        crate::gl!((sRoulette.r()).taskWaitKey = 0);
        crate::gl!((sRoulette.r()).taskWaitDelay = 0);
    }
    if crate::gl!((sRoulette.r()).taskWaitDelay) != NO_DELAY {
        crate::gl!((sRoulette.r()).taskWaitDelay -= 1);
    }
}
fn StartTaskAfterDelayOrInput(taskId: u8, mut task: Option<fn(u8)>, delay: u16, key: u16) {
    crate::gl!((sRoulette.r()).prevTask = task_func(taskId));
    if task.is_none() {
        task = crate::gl!((sRoulette.r()).prevTask);
    }
    crate::gl!((sRoulette.r()).nextTask = task);
    crate::gl!((sRoulette.r()).taskWaitDelay = delay);
    if delay == NO_DELAY && key == 0 {
        crate::gl!((sRoulette.r()).taskWaitKey = 0xFFFF);
    } else {
        crate::gl!((sRoulette.r()).taskWaitKey = key);
    }
    task_set_func(taskId, Some(Task_WaitForNextTask));
}
fn ResetBallDataForNewSpin(taskId: u8) {
    crate::gl!((sRoulette.r()).unk0 = FALSE);
    crate::gl!((sRoulette.r()).set_ballRolling(FALSE));
    crate::gl!((sRoulette.r()).set_ballStuck(FALSE));
    crate::gl!((sRoulette.r()).set_ballUnstuck(FALSE));
    crate::gl!((sRoulette.r()).set_useTaillow(FALSE));
    for i in 0..BALLS_PER_ROUND {
        crate::gl!((sRoulette.r()).betSelection[i] = SELECTION_NONE);
    }
    crate::gl!((sRoulette.r()).set_curBallNum(0));
    task_set(taskId, 1, 0);
}
fn ResetHits() {
    crate::gl!((sRoulette.r()).hitFlags = 0);
    for i in 0..BALLS_PER_ROUND {
        crate::gl!((sRoulette.r()).hitSquares[i] = 0);
    }
    let mut i: u8 = 0;
    while i < NUM_BOARD_POKES {
        crate::gl!((sRoulette.r()).pokeHits[i] = 0);
        i += 1;
    }
    for i in 0..NUM_BOARD_COLORS {
        crate::gl!((sRoulette.r()).colorHits[i] = 0);
    }
    ShowHideGridBalls(1, 255);
}
fn RecordHit(taskId: u8, slotId: u8) -> u8 {
    let columnFlags: CArray<u32, 4> = CArray([0x10842, 0x21084, 0x42108, 0x84210]);
    let rowFlags: CArray<u32, 3> = CArray([992, 31744, 0xf8000]);
    if slotId >= NUM_ROULETTE_SLOTS {
        return 0;
    }
    crate::gl!(
        (sRoulette.r()).hitSquares[task_get(taskId, tBallNum) as i32 - 1] =
            sRouletteSlots[slotId].gridSquare
    );
    task_set(
        taskId,
        tWinningSquare,
        sRouletteSlots[slotId].gridSquare as i16,
    );
    crate::gl!((sRoulette.r()).hitFlags |= sRouletteSlots[slotId].flag);
    for i in 0..NUM_BOARD_POKES {
        if sRouletteSlots[slotId].flag & columnFlags[i] != 0 {
            crate::gl!((sRoulette.r()).pokeHits[i] += 1);
        }
        if crate::gl!((sRoulette.r()).pokeHits[i]) >= NUM_BOARD_COLORS {
            crate::gl!((sRoulette.r()).hitFlags |= columnFlags[i]);
        }
    }
    for j in 0..NUM_BOARD_COLORS {
        if sRouletteSlots[slotId].flag & rowFlags[j] != 0 {
            crate::gl!((sRoulette.r()).colorHits[j] += 1);
        }
        if crate::gl!((sRoulette.r()).colorHits[j]) >= NUM_BOARD_POKES {
            crate::gl!((sRoulette.r()).hitFlags |= rowFlags[j]);
        }
    }
    sRouletteSlots[slotId].gridSquare
}
fn IsHitInBetSelection(mut gridSquare: u8, betSelection: u8) -> u8 {
    let hit: u8 = gridSquare;
    if ({
        gridSquare -= 1;
        gridSquare
    }) < NUM_GRID_SELECTIONS
    {
        match betSelection {
            SELECTION_NONE => {
                return 3;
            }
            COL_WYNAUT | COL_AZURILL | COL_SKITTY | COL_MAKUHITA => {
                if hit as i32 == betSelection as i32 + ROW_ORANGE as i32
                    || hit as i32 == betSelection as i32 + ROW_GREEN as i32
                    || hit as i32 == betSelection as i32 + ROW_PURPLE as i32
                {
                    return TRUE;
                }
            }
            ROW_ORANGE | ROW_GREEN | ROW_PURPLE => {
                if hit as i32 >= betSelection as i32 + COL_WYNAUT as i32
                    && hit as i32 <= betSelection as i32 + COL_MAKUHITA as i32
                {
                    return TRUE;
                }
            }
            _ => {
                if hit == betSelection {
                    return TRUE;
                }
            }
        }
    }
    FALSE
}
fn FlashSelectionOnWheel(selectionId: u8) {
    let mut flashFlags: u16 = 0;
    let mut numSelected: u8 = 0;
    let mut palOffset: u16 = 0;
    let mut i: u8 = 0;
    'l1: {
        match selectionId {
            ROW_ORANGE | ROW_GREEN | ROW_PURPLE => {
                i = selectionId + 1;
                while (i as i32) < selectionId as i32 + 5 {
                    if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[i].flag == 0 {
                        flashFlags |= sGridSelections[i].flashFlags;
                    }
                    i += 1;
                }
                RouletteFlash_Enable(crate::gl!(&(sRoulette.r()).flashUtil), {
                    flashFlags &= 57343;
                    flashFlags
                });
            }
            _ => {
                let mut iconFlash: CArray<RouletteFlashSettings, 3> = zeroed();
                memcpy(
                    crate::global::Loan::items(&mut iconFlash).cast(),
                    crate::global::Rom::of(&*sFlashData_PokeIcons).link().cast(),
                    24,
                );
                if (COL_WYNAUT..=COL_MAKUHITA).contains(&selectionId) {
                    numSelected = NUM_BOARD_COLORS;
                } else {
                    numSelected = 1;
                }
                palOffset = (selectionId as i32 / 5) as u16 - 1;
                match selectionId as i32 % 5 {
                    1 => {
                        palOffset = crate::gl!(
                            gSprites[crate::gl!((sRoulette.r()).spriteIds[7])]
                                .oam
                                .paletteNum()
                        ) * 16;
                    }
                    2 => {
                        palOffset = crate::gl!(
                            gSprites[crate::gl!((sRoulette.r()).spriteIds[8])]
                                .oam
                                .paletteNum()
                        ) * 16;
                    }
                    3 => {
                        palOffset = crate::gl!(
                            gSprites[crate::gl!((sRoulette.r()).spriteIds[9])]
                                .oam
                                .paletteNum()
                        ) * 16;
                    }
                    4 => {
                        palOffset = crate::gl!(
                            gSprites[crate::gl!((sRoulette.r()).spriteIds[10])]
                                .oam
                                .paletteNum()
                        ) * 16;
                    }
                    _ => {}
                }
                if numSelected == 1 {
                    if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[selectionId].flag == 0
                    {
                        iconFlash[selectionId as i32 / 5 - 1].paletteOffset += palOffset;
                        RouletteFlash_Add(crate::gl!(&(sRoulette.r()).flashUtil), 13, {
                            /* SAFETY: a local, which `RouletteFlash_Add` doesn't keep. */
                            crate::global::cell(&raw mut iconFlash[selectionId as i32 / 5 - 1])
                        });
                    } else {
                        break 'l1;
                    }
                } else {
                    for i in 0..NUM_BOARD_COLORS {
                        let columnSlotId: u8 = i * 5 + selectionId + 5;
                        if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[columnSlotId].flag
                            == 0
                        {
                            iconFlash[columnSlotId as i32 / 5 - 1].paletteOffset += palOffset;
                            RouletteFlash_Add(
                                crate::gl!(&(sRoulette.r()).flashUtil),
                                i + NUM_ROULETTE_SLOTS + 1,
                                {
                                    /* SAFETY: a local, which `RouletteFlash_Add` doesn't keep. */
                                    crate::global::cell(
                                        &raw mut iconFlash[columnSlotId as i32 / 5 - 1],
                                    )
                                },
                            );
                            if numSelected == 3 {
                                flashFlags = sGridSelections[columnSlotId].flashFlags;
                            }
                            numSelected -= 1;
                        }
                    }
                    if numSelected != 2 {
                        flashFlags = 0;
                    }
                }
                RouletteFlash_Enable(crate::gl!(&(sRoulette.r()).flashUtil), {
                    flashFlags |= sGridSelections[selectionId].flashFlags;
                    flashFlags
                });
                break 'l1;
            }
        }
    }
}
fn DrawGridBackground(selectionId: u8) {
    let mut i: u8 = 0;
    crate::store!(i, 0);
    let mut j: u8 = 0;
    crate::store!(j, 0);
    let mut x: u16 = 0;
    crate::store!(x, 0);
    let mut y: u16 = 0;
    crate::store!(y, 0);
    let mut tilemapOffset: u8 = 0;
    crate::store!(tilemapOffset, 0);
    let mut selectionIds: CArray<u8, 5> = zeroed();
    let mut numSquares: u8 = 0;
    crate::gl!((sRoulette.r()).updateGridHighlight = TRUE as i16);
    ShowHideGridIcons(0, 0);
    SetTilemapRect(
        crate::global::Loan::to(crate::gl!(&(sRoulette.r()).tilemapBuffers[2][0])),
        crate::gl!((sRoulette.r()).gridTilemap),
        14,
        7,
        16,
        13,
    );
    match selectionId {
        SELECTION_NONE => {
            return;
        }
        COL_WYNAUT | COL_AZURILL | COL_SKITTY | COL_MAKUHITA => {
            numSquares = 4;
            crate::store!(i, 0);
            while crate::c::load(&i) < numSquares {
                selectionIds[crate::c::load(&i)] = crate::c::load(&i) * ROW_ORANGE + selectionId;
                crate::store!(i, crate::c::load(&i) + 1);
            }
        }
        ROW_ORANGE | ROW_GREEN | ROW_PURPLE => {
            numSquares = 5;
            crate::store!(i, 0);
            while crate::c::load(&i) < numSquares {
                selectionIds[crate::c::load(&i)] = crate::c::load(&i) + selectionId;
                crate::store!(i, crate::c::load(&i) + 1);
            }
        }
        _ => {
            numSquares = 1;
            selectionIds[0] = selectionId;
        }
    }
    crate::store!(i, 0);
    while crate::c::load(&i) < numSquares {
        crate::store!(
            tilemapOffset,
            sGridSelections[selectionIds[crate::c::load(&i)]].tilemapOffset
        );
        crate::store!(
            x,
            sGridSelections[selectionIds[crate::c::load(&i)]].x as u16
        );
        crate::store!(j, 0);
        while crate::c::load(&j) < 3 {
            crate::store!(
                y,
                (sGridSelections[selectionIds[crate::c::load(&i)]].y as u16
                    + crate::c::load(&j) as u16)
                    * 32
            );
            crate::gl!(
                (sRoulette.r()).tilemapBuffers[2]
                    [crate::c::load(&x) as i32 + crate::c::load(&y) as i32] =
                    *crate::gl!((sRoulette.r()).gridTilemap).at((crate::c::load(&tilemapOffset)
                        as i32
                        + crate::c::load(&j) as i32)
                        * 3
                        + 208)
            );
            crate::gl!(
                (sRoulette.r()).tilemapBuffers[2]
                    [crate::c::load(&x) as i32 + crate::c::load(&y) as i32 + 1] =
                    *crate::gl!((sRoulette.r()).gridTilemap).at((crate::c::load(&tilemapOffset)
                        as i32
                        + crate::c::load(&j) as i32)
                        * 3
                        + 208
                        + 1)
            );
            crate::gl!(
                (sRoulette.r()).tilemapBuffers[2]
                    [crate::c::load(&x) as i32 + crate::c::load(&y) as i32 + 2] =
                    *crate::gl!((sRoulette.r()).gridTilemap).at((crate::c::load(&tilemapOffset)
                        as i32
                        + crate::c::load(&j) as i32)
                        * 3
                        + 208
                        + 2)
            );
            crate::store!(j, crate::c::load(&j) + 1);
        }
        crate::store!(i, crate::c::load(&i) + 1);
    }
}
fn GetMultiplier(mut selectionId: u8) -> u8 {
    let multipliers: CArray<u8, 5> = CArray([0, 3, 4, 6, 12]);
    if selectionId > NUM_GRID_SELECTIONS {
        selectionId = 0;
    }
    match sGridSelections[selectionId].baseMultiplier() {
        NUM_BOARD_COLORS => {
            selectionId = (selectionId as i32 / 5) as u8 - 1;
            if crate::gl!((sRoulette.r()).colorHits[selectionId]) >= NUM_BOARD_POKES {
                return 0;
            }
            return multipliers[crate::gl!((sRoulette.r()).colorHits[selectionId]) as i32 + 1];
        }
        NUM_BOARD_POKES => {
            selectionId -= 1;
            if crate::gl!((sRoulette.r()).pokeHits[selectionId]) >= NUM_BOARD_COLORS {
                return 0;
            }
            return multipliers[crate::gl!((sRoulette.r()).pokeHits[selectionId]) as i32 + 2];
        }
        NUM_ROULETTE_SLOTS => {
            if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[selectionId].flag != 0 {
                return 0;
            }
            return multipliers[4];
        }
        _ => {}
    }
    0
}
fn UpdateWheelPosition() {
    SetGpuReg(
        REG_OFFSET_BG2PA,
        crate::gl!((sRoulette.r()).wheelRotation.a) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG2PB,
        crate::gl!((sRoulette.r()).wheelRotation.b) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG2PC,
        crate::gl!((sRoulette.r()).wheelRotation.c) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG2PD,
        crate::gl!((sRoulette.r()).wheelRotation.d) as u16,
    );
    let bg2x: i32 = 0x7400
        - crate::gl!((sRoulette.r()).wheelRotation.a) as i32
            * (gSpriteCoordOffsetX.get() as i32 + 116)
        - crate::gl!((sRoulette.r()).wheelRotation.b) as i32
            * (gSpriteCoordOffsetY.get() as i32 + 80);
    let bg2y: i32 = 0x5400
        - crate::gl!((sRoulette.r()).wheelRotation.c) as i32
            * (gSpriteCoordOffsetX.get() as i32 + 116)
        - crate::gl!((sRoulette.r()).wheelRotation.d) as i32
            * (gSpriteCoordOffsetY.get() as i32 + 80);
    SetGpuReg(REG_OFFSET_BG2X_L, bg2x as u16);
    SetGpuReg(REG_OFFSET_BG2X_H, ((bg2x & 0x0fff0000) >> 16) as u16);
    SetGpuReg(REG_OFFSET_BG2Y_L, bg2y as u16);
    SetGpuReg(REG_OFFSET_BG2Y_H, ((bg2y & 0x0fff0000) >> 16) as u16);
}
pub(crate) fn Task_ShowMinBetYesNo(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sYesNoTable_AcceptMinBet)
            .link()
            .r(),
    );
}
pub(crate) fn Task_FadeToRouletteGame(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetVBlankCallback(None);
        SetMainCallback2(Some(CB2_LoadRoulette));
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_AcceptMinBet(taskId: u8) {
    ClearStdWindowAndFrame(0, TRUE);
    HideCoinsWindow();
    FreeAllWindowBuffers();
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    crate::gl!(gPaletteFade.set_delayCounter(crate::gl!(gPaletteFade.multipurpose2()) as u8));
    UpdatePaletteFade();
    task_set_func(taskId, Some(Task_FadeToRouletteGame));
}
pub(crate) fn Task_DeclineMinBet(taskId: u8) {
    ClearStdWindowAndFrame(0, 0);
    HideCoinsWindow();
    UnlockPlayerFieldControls();
    DestroyTask(taskId);
}
pub(crate) fn Task_NotEnoughForMinBet(taskId: u8) {
    task_set(taskId, 0, task_get(taskId, 0) + 1);
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        gSpecialVar_0x8004.set(1);
        HideCoinsWindow();
        ClearStdWindowAndFrame(0, TRUE);
        UnlockPlayerFieldControls();
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_PrintMinBet(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        let minBet: u32 = sTableMinBets
            [(gSpecialVar_0x8004.get() as i32 & 1) + (gSpecialVar_0x8004.get() >> 7) as i32 * 2]
            as u32;
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            minBet as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            1,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(Roulette_Text_PlayMinimumWagerIsX).link(),
        );
        DrawStdWindowFrame(0, 0);
        AddTextPrinterParameterized(
            0,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            0,
            1,
            TEXT_SKIP_DRAW,
            None,
        );
        CopyWindowToVram(0, COPYWIN_FULL);
        task_set_func(taskId, Some(Task_ShowMinBetYesNo));
    }
}
pub(crate) fn Task_PrintRouletteEntryMsg(taskId: u8) {
    PrintCoinsString(task_get(taskId, tCoins) as u32);
    let minBet: i32 = sTableMinBets
        [(gSpecialVar_0x8004.get() as i32 & 1) + (gSpecialVar_0x8004.get() >> 7) as i32 * 2]
        as i32;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        minBet,
        STR_CONV_MODE_LEADING_ZEROS,
        1,
    );
    if task_get(taskId, tCoins) as i32 >= minBet {
        if gSpecialVar_0x8004.get() as i32 & ROULETTE_SPECIAL_RATE != 0
            && gSpecialVar_0x8004.get() as i32 & 1 != 0
        {
            DrawStdWindowFrame(0, 0);
            AddTextPrinterParameterized(
                0,
                FONT_NORMAL,
                crate::label!(Roulette_Text_SpecialRateTable).link(),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(0, COPYWIN_FULL);
            task_set_func(taskId, Some(Task_PrintMinBet));
        } else {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::label!(Roulette_Text_PlayMinimumWagerIsX).link(),
            );
            DrawStdWindowFrame(0, 0);
            AddTextPrinterParameterized(
                0,
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(0, COPYWIN_FULL);
            task_set_func(taskId, Some(Task_ShowMinBetYesNo));
        }
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(Roulette_Text_NotEnoughCoins).link(),
        );
        DrawStdWindowFrame(0, 0);
        AddTextPrinterParameterized(
            0,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            0,
            1,
            TEXT_SKIP_DRAW,
            None,
        );
        CopyWindowToVram(0, COPYWIN_FULL);
        task_set_func(taskId, Some(Task_NotEnoughForMinBet));
        task_set(taskId, tCoins, 0);
        task_set(taskId, 0, 0);
    }
}
#[unsafe(no_mangle)]
pub fn PlayRoulette() {
    LockPlayerFieldControls();
    ShowCoinsWindow(GetCoins() as u32, 1, 1);
    let taskId: u8 = CreateTask(Some(Task_PrintRouletteEntryMsg), 0);
    task_set(taskId, tCoins, GetCoins() as i16);
}
fn LoadOrFreeMiscSpritePalettesAndSheets(free: u8) {
    if free == 0 {
        FreeAllSpritePalettes();
        LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes));
        LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Ball).link().r());
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&*sSpriteSheet_ShroomishTaillow)
                .link()
                .r(),
        );
        LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Shadow).link().r());
    } else {
        FreeSpriteTilesByTag(GFXTAG_SHADOW);
        FreeSpriteTilesByTag(GFXTAG_SHROOMISH_TAILLOW);
        FreeSpriteTilesByTag(GFXTAG_BALL);
        FreeAllSpritePalettes();
    }
}
fn CreateWheelIconSprite(
    template: &crate::global::Global<SpriteTemplate>,
    r1: u8,
    mut angle: crate::global::Loan<'_, u16>,
) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::View::of_cell(template),
        116,
        80,
        crate::gl!(template.oam).get().y() as u8,
    );
    crate::gl!(gSprites[spriteId].data[0] = *angle as i16);
    crate::gl!(gSprites[spriteId].data[1] = r1 as i16);
    crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
    crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
    crate::gl!(gSprites[spriteId].set_affineAnimPaused(TRUE));
    let temp: u16 = *angle;
    *angle += DEGREES_PER_SLOT;
    if *angle >= 360 {
        *angle = temp - 330;
    }
    spriteId
}
fn CreateGridSprites() {
    let mut spriteId: u8 = 0;
    let mut s: SpriteSheet = zeroed();
    LZ77UnCompWram(
        sSpriteSheet_Headers.data,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    s.data =
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast();
    s.size = sSpriteSheet_Headers.size;
    s.tag = sSpriteSheet_Headers.tag;
    LoadSpriteSheet(crate::global::Loan::of(&mut s));
    LZ77UnCompWram(
        sSpriteSheet_GridIcons.data,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    s.data =
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast();
    s.size = sSpriteSheet_GridIcons.size;
    s.tag = sSpriteSheet_GridIcons.tag;
    LoadSpriteSheet(crate::global::Loan::of(&mut s));
    for i in 0..NUM_BOARD_COLORS {
        let mut y: u8 = i * 24;
        for j in 0..NUM_BOARD_POKES {
            spriteId = {
                crate::gl!(
                    (sRoulette.r()).spriteIds[i as i32 * NUM_BOARD_POKES as i32
                        + SPR_GRID_ICON_ORANGE_WYNAUT
                        + j as i32] = CreateSprite(
                        crate::global::Rom::of(&sSpriteTemplates_GridIcons[j]),
                        j as i16 * 24 + 148,
                        y as i16 + 92,
                        30,
                    )
                );
                crate::gl!(
                    (sRoulette.r()).spriteIds[i as i32 * NUM_BOARD_POKES as i32
                        + SPR_GRID_ICON_ORANGE_WYNAUT
                        + j as i32]
                )
            };
            crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
            y += 24;
            if y >= 72 {
                y = 0;
            }
        }
    }
    let mut i: u8 = 0;
    while i < 4 {
        spriteId = {
            crate::gl!(
                (sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1] = CreateSprite(
                    crate::global::Rom::of(&sSpriteTemplates_PokeHeaders[i]),
                    i as i16 * 24 + 148,
                    70,
                    30,
                )
            );
            crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_POKE_HEADER_1])
        };
        crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
        i += 1;
    }
    for i in 0..3u8 {
        spriteId = {
            crate::gl!(
                (sRoulette.r()).spriteIds[i as i32 + SPR_COLOR_HEADER_1] = CreateSprite(
                    crate::global::Rom::of(&sSpriteTemplates_ColorHeaders[i]),
                    126,
                    i as i16 * 24 + 92,
                    30,
                )
            );
            crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_COLOR_HEADER_1])
        };
        crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
    }
}
fn DestroyGridSprites() {
    for i in 0..NUM_ROULETTE_SLOTS {
        DestroySprite({
            let gl_i9 =
                crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_ICON_ORANGE_WYNAUT]);
            crate::gl!(&gSprites[gl_i9])
        });
    }
}
fn ShowHideGridIcons(hideAll: u8, hideSquare: u8) {
    let mut i: u8 = 0;
    match hideAll {
        TRUE => {
            for i in 0..NUM_GRID_SELECTIONS {
                crate::gl!(
                    gSprites[crate::gl!(
                        (sRoulette.r()).spriteIds[i as i32 + SPR_GRID_ICON_ORANGE_WYNAUT]
                    )]
                    .set_invisible(TRUE as u16)
                );
            }
        }
        FALSE => {
            i = 0;
            while i < NUM_ROULETTE_SLOTS {
                if crate::gl!((sRoulette.r()).hitFlags) & sRouletteSlots[i].flag == 0 {
                    crate::gl!(
                        gSprites[crate::gl!(
                            (sRoulette.r()).spriteIds[i as i32 + SPR_GRID_ICON_ORANGE_WYNAUT]
                        )]
                        .set_invisible(FALSE as u16)
                    );
                } else if sRouletteSlots[i].gridSquare != hideSquare {
                    crate::gl!(
                        gSprites[crate::gl!(
                            (sRoulette.r()).spriteIds[i as i32 + SPR_GRID_ICON_ORANGE_WYNAUT]
                        )]
                        .set_invisible(TRUE as u16)
                    );
                } else {
                    crate::gl!(
                        gSprites[crate::gl!(
                            (sRoulette.r()).spriteIds[i as i32 + SPR_GRID_ICON_ORANGE_WYNAUT]
                        )]
                        .set_invisible(FALSE as u16)
                    );
                }
                i += 1;
            }
            while i < NUM_GRID_SELECTIONS {
                crate::gl!(
                    gSprites[crate::gl!(
                        (sRoulette.r()).spriteIds[i as i32 + SPR_GRID_ICON_ORANGE_WYNAUT]
                    )]
                    .set_invisible(FALSE as u16)
                );
                i += 1;
            }
        }
        _ => {}
    }
}
fn CreateGridBallSprites() {
    for i in 0..BALLS_PER_ROUND {
        crate::gl!(
            (sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1] =
                CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Ball), 116, 20, 10)
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1])]
                .set_invisible(TRUE as u16)
        );
        {
            let gl_i10 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1]);
            crate::gl!(gSprites[gl_i10].data[0] = 1)
        };
        {
            let gl_i11 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1]);
            crate::gl!(gSprites[gl_i11].callback = Some(SpriteCB_GridSquare))
        };
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1])]
                .oam
                .set_priority(1)
        );
        StartSpriteAnim(
            {
                let gl_i12 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1]);
                crate::gl!(&gSprites[gl_i12])
            },
            8,
        );
    }
}
fn ShowHideGridBalls(hideAll: u8, hideBallId: u8) {
    let mut i: u8 = 0;
    if hideAll != 0 {
        while i < BALLS_PER_ROUND {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1])]
                    .set_invisible(TRUE as u16)
            );
            i += 1;
        }
    } else {
        while i < BALLS_PER_ROUND {
            if crate::gl!((sRoulette.r()).hitSquares[i]) == 0 || i == hideBallId {
                crate::gl!(
                    gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1])]
                        .set_invisible(TRUE as u16)
                );
            } else {
                crate::gl!(
                    gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1])]
                        .set_invisible(FALSE as u16)
                );
                {
                    let gl_v =
                        (sGridSelections[crate::gl!((sRoulette.r()).hitSquares[i])].x as i16 + 1)
                            * 8
                            + 4;
                    let gl_i13 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1]);
                    crate::gl!(gSprites[gl_i13].x = gl_v)
                };
                {
                    let gl_v =
                        (sGridSelections[crate::gl!((sRoulette.r()).hitSquares[i])].y as i16 + 1)
                            * 8
                            + 3;
                    let gl_i14 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_GRID_BALL_1]);
                    crate::gl!(gSprites[gl_i14].y = gl_v)
                };
            }
            i += 1;
        }
    }
}
fn ShowHideWinSlotCursor(selectionId: u8) {
    if selectionId == 0 {
        crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[48])].set_invisible(TRUE as u16));
    } else {
        crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[48])].set_invisible(FALSE as u16));
        {
            let gl_i15 = crate::gl!((sRoulette.r()).spriteIds[48]);
            crate::gl!(gSprites[gl_i15].x = (sGridSelections[selectionId].x as i16 + 2) * 8)
        };
        {
            let gl_i16 = crate::gl!((sRoulette.r()).spriteIds[48]);
            crate::gl!(gSprites[gl_i16].y = (sGridSelections[selectionId].y as i16 + 2) * 8)
        };
    }
}
fn CreateWheelIconSprites() {
    let mut s: SpriteSheet = zeroed();
    LZ77UnCompWram(
        sSpriteSheet_WheelIcons.data,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    s.data =
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast();
    s.size = sSpriteSheet_WheelIcons.size;
    s.tag = sSpriteSheet_WheelIcons.tag;
    LoadSpriteSheet(crate::global::Loan::of(&mut s));
    let mut angle: u16 = 15;
    for i in 0..NUM_BOARD_COLORS {
        for j in 0..NUM_BOARD_POKES {
            let spriteId: u8 = {
                crate::gl!(
                    (sRoulette.r()).spriteIds[i as i32 * NUM_BOARD_POKES as i32
                        + SPR_WHEEL_ICON_ORANGE_WYNAUT
                        + j as i32] = CreateWheelIconSprite(
                        crate::global::Rom::of(
                            &sSpriteTemplates_WheelIcons
                                [i as i32 * NUM_BOARD_POKES as i32 + j as i32]
                        )
                        .link()
                        .r(),
                        40,
                        crate::global::Loan::of(&mut angle),
                    )
                );
                crate::gl!(
                    (sRoulette.r()).spriteIds[i as i32 * NUM_BOARD_POKES as i32
                        + SPR_WHEEL_ICON_ORANGE_WYNAUT
                        + j as i32]
                )
            };
            crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
            crate::gl!(gSprites[spriteId].set_affineAnimPaused(TRUE));
        }
    }
}
pub(crate) fn SpriteCB_WheelIcon(sprite: &crate::global::Global<Sprite>) {
    let mut matrixNum: u32 = 0;
    let mut angle: i16 = crate::gl!((sRoulette.r()).wheelAngle) + crate::gl!(sprite.data[0]);
    if angle >= 360 {
        angle -= 360;
    }
    let mut sin: i16 = Sin2(angle as u16);
    let mut cos: i16 = Cos2(angle as u16);
    crate::gl!(sprite.x2 = ((sin as i32 * crate::gl!(sprite.data[1]) as i32) >> 12) as i16);
    crate::gl!(sprite.y2 = ((-(cos as i32) * crate::gl!(sprite.data[1]) as i32) >> 12) as i16);
    matrixNum = crate::gl!(sprite.oam.matrixNum());
    sin /= 16;
    crate::gl!(
        (crate::global::oam_matrices())[matrixNum].d = {
            cos /= 16;
            cos
        }
    );
    crate::gl!((crate::global::oam_matrices())[matrixNum].a = cos);
    crate::gl!((crate::global::oam_matrices())[matrixNum].b = sin);
    crate::gl!((crate::global::oam_matrices())[matrixNum].c = -sin);
}
pub(crate) fn CreateInterfaceSprites() {
    for i in 0..5u8 {
        let mut s: SpriteSheet = zeroed();
        LZ77UnCompWram(
            sSpriteSheets_Interface[i].data,
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        );
        s.data =
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast();
        s.size = sSpriteSheets_Interface[i].size;
        s.tag = sSpriteSheets_Interface[i].tag;
        LoadSpriteSheet(crate::global::Loan::of(&mut s));
    }
    crate::gl!(
        (sRoulette.r()).spriteIds[20] =
            CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Credit), 208, 16, 4)
    );
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[20])].set_animPaused(TRUE));
    let mut i: u8 = 0;
    while i < MAX_COIN_DIGITS {
        crate::gl!(
            (sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1] = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_CreditDigit),
                i as i16 * 8 + 196,
                24,
                0,
            )
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1])]
                .set_invisible(TRUE as u16)
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1])]
                .set_animPaused(TRUE)
        );
        i += 1;
    }
    crate::gl!(
        (sRoulette.r()).spriteIds[25] = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Multiplier),
            120,
            68,
            4,
        )
    );
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[25])].set_animPaused(TRUE));
    for i in 0..3u8 {
        crate::gl!(
            (sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1] = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_BallCounter),
                i as i16 * 16 + 192,
                36,
                4,
            )
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1])]
                .set_invisible(TRUE as u16)
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1])]
                .set_animPaused(TRUE)
        );
    }
    crate::gl!(
        (sRoulette.r()).spriteIds[48] =
            CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Cursor), 152, 96, 9)
    );
    crate::gl!(
        gSprites[crate::gl!((sRoulette.r()).spriteIds[48])]
            .oam
            .set_priority(1)
    );
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[48])].set_animPaused(TRUE));
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[48])].set_invisible(TRUE as u16));
}
fn SetCreditDigits(mut num: u16) {
    let mut d: u16 = 1000;
    let mut printZero: u8 = FALSE;
    for i in 0..MAX_COIN_DIGITS {
        let digit: u8 = div_i32(num as i32, d as i32) as u8;
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1])]
                .set_invisible(TRUE as u16)
        );
        if digit > 0 || printZero != 0 || i == 3 {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1])]
                    .set_invisible(FALSE as u16)
            );
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i17 =
                                crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1]);
                            crate::gl!(gSprites[gl_i17].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i18 = crate::gl!(
                                    (sRoulette.r()).spriteIds[i as i32 + SPR_CREDIT_DIG_1]
                                );
                                crate::gl!(gSprites[gl_i18].anims)
                            })
                            .get()
                            .at(digit)
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
            printZero = TRUE;
        }
        num = rem_i32(num as i32, d as i32) as u16;
        d = (d as i32 / 10) as u16;
    }
}
fn GetMultiplierAnimId(mut selectionId: u8) -> u8 {
    let animIds: CArray<u8, 5> = CArray([0, 1, 2, 3, 4]);
    if selectionId > NUM_GRID_SELECTIONS {
        selectionId = 0;
    }
    match sGridSelections[selectionId].baseMultiplier() {
        NUM_BOARD_COLORS => {
            selectionId = (selectionId as i32 / 5) as u8 - 1;
            if crate::gl!((sRoulette.r()).colorHits[selectionId]) > 3 {
                return 0;
            }
            return animIds[crate::gl!((sRoulette.r()).colorHits[selectionId]) as i32 + 1];
        }
        NUM_BOARD_POKES => {
            selectionId -= 1;
            if crate::gl!((sRoulette.r()).pokeHits[selectionId]) > 2 {
                return 0;
            }
            return animIds[crate::gl!((sRoulette.r()).pokeHits[selectionId]) as i32 + 2];
        }
        NUM_ROULETTE_SLOTS => {
            if crate::gl!((sRoulette.r()).hitFlags) & sGridSelections[selectionId].flag != 0 {
                return 0;
            }
            return animIds[4];
        }
        _ => {}
    }
    0
}
fn SetMultiplierSprite(selectionId: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i19 = crate::gl!((sRoulette.r()).spriteIds[25]);
        crate::gl!(&gSprites[gl_i19])
    };
    crate::gl!(sprite.animCmdIndex = GetMultiplierAnimId(selectionId));
    crate::gl!(sprite.oam.set_tileNum(
        crate::gl!(sprite.sheetTileStart) + {
            /* SAFETY: the game is the only user, as in C. */
            crate::gl!(sprite.anims)
                .get()
                .at(crate::gl!(sprite.animCmdIndex))
                .get()
                .r#type()
        } as u16,
    ));
}
fn SetBallCounterNumLeft(numBalls: u8) {
    let mut t: u8 = 0;
    if crate::gl!((sRoulette.r()).minBet) == 1 {
        t = 2;
    }
    match numBalls {
        6 => {
            for i in 0..3u8 {
                crate::gl!(
                    gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1])]
                        .set_invisible(FALSE as u16)
                );
                crate::gl!(
                    gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1])]
                        .oam
                        .set_tileNum(
                            ({
                                let gl_i20 = crate::gl!(
                                    (sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1]
                                );
                                crate::gl!(gSprites[gl_i20].sheetTileStart)
                            }) + {
                                /* SAFETY: the game is the only user, as in C. */
                                ({
                                    let gl_i21 = crate::gl!(
                                        (sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1]
                                    );
                                    crate::gl!(gSprites[gl_i21].anims)
                                })
                                .get()
                                .get()
                                .r#type()
                            } as u16,
                        )
                );
            }
        }
        5 => {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[28])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i22 = crate::gl!((sRoulette.r()).spriteIds[28]);
                            crate::gl!(gSprites[gl_i22].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i23 = crate::gl!((sRoulette.r()).spriteIds[28]);
                                crate::gl!(gSprites[gl_i23].anims)
                            })
                            .get()
                            .at(t)
                            .at(1)
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
        }
        4 => {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[28])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i24 = crate::gl!((sRoulette.r()).spriteIds[28]);
                            crate::gl!(gSprites[gl_i24].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i25 = crate::gl!((sRoulette.r()).spriteIds[28]);
                                crate::gl!(gSprites[gl_i25].anims)
                            })
                            .get()
                            .at(t)
                            .at(2)
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
        }
        3 => {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[27])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i26 = crate::gl!((sRoulette.r()).spriteIds[27]);
                            crate::gl!(gSprites[gl_i26].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i27 = crate::gl!((sRoulette.r()).spriteIds[27]);
                                crate::gl!(gSprites[gl_i27].anims)
                            })
                            .get()
                            .at(t)
                            .at(1)
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
        }
        2 => {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[27])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i28 = crate::gl!((sRoulette.r()).spriteIds[27]);
                            crate::gl!(gSprites[gl_i28].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i29 = crate::gl!((sRoulette.r()).spriteIds[27]);
                                crate::gl!(gSprites[gl_i29].anims)
                            })
                            .get()
                            .at(t)
                            .at(2)
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
        }
        1 => {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[26])]
                    .oam
                    .set_tileNum(
                        ({
                            let gl_i30 = crate::gl!((sRoulette.r()).spriteIds[26]);
                            crate::gl!(gSprites[gl_i30].sheetTileStart)
                        }) + {
                            /* SAFETY: the game is the only user, as in C. */
                            ({
                                let gl_i31 = crate::gl!((sRoulette.r()).spriteIds[26]);
                                crate::gl!(gSprites[gl_i31].anims)
                            })
                            .get()
                            .at(t)
                            .at(1)
                            .get()
                            .r#type()
                        } as u16,
                    )
            );
        }
        _ => {
            for i in 0..3u8 {
                crate::gl!(
                    gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1])]
                        .oam
                        .set_tileNum(
                            ({
                                let gl_i32 = crate::gl!(
                                    (sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1]
                                );
                                crate::gl!(gSprites[gl_i32].sheetTileStart)
                            }) + {
                                /* SAFETY: the game is the only user, as in C. */
                                ({
                                    let gl_i33 = crate::gl!(
                                        (sRoulette.r()).spriteIds[i as i32 + SPR_BALL_COUNTER_1]
                                    );
                                    crate::gl!(gSprites[gl_i33].anims)
                                })
                                .get()
                                .at(t)
                                .at(2)
                                .get()
                                .r#type()
                            } as u16,
                        )
                );
            }
        }
    }
}
pub(crate) fn SpriteCB_GridSquare(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = crate::gl!((sRoulette.r()).gridX));
}
fn CreateWheelCenterSprite() {
    let mut s: SpriteSheet = zeroed();
    LZ77UnCompWram(
        sSpriteSheet_WheelCenter.data,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    s.data =
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast();
    s.size = sSpriteSheet_WheelCenter.size;
    s.tag = sSpriteSheet_WheelCenter.tag;
    LoadSpriteSheet(crate::global::Loan::of(&mut s));
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_WheelCenter),
        116,
        80,
        81,
    );
    crate::gl!(gSprites[spriteId].data[0] = crate::gl!((sRoulette.r()).wheelAngle));
    crate::gl!(gSprites[spriteId].data[1] = 0);
    crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
    crate::gl!(gSprites[spriteId].set_affineAnimPaused(TRUE));
    crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
}
pub(crate) fn SpriteCB_WheelCenter(sprite: &crate::global::Global<Sprite>) {
    let matrixNum: u32 = crate::gl!(sprite.oam.matrixNum());
    let matrix: crate::global::Loan<'_, OamMatrix> =
        crate::global::Loan::to(crate::gl!(&(crate::global::oam_matrices())[0]));
    (*matrix.at(matrixNum)).d = crate::gl!((sRoulette.r()).wheelRotation.a);
    (*matrix.at(matrixNum)).a = crate::gl!((sRoulette.r()).wheelRotation.a);
    (*matrix.at(matrixNum)).b = crate::gl!((sRoulette.r()).wheelRotation.b);
    (*matrix.at(matrixNum)).c = crate::gl!((sRoulette.r()).wheelRotation.c);
}
fn CreateWheelBallSprites() {
    for i in 0..BALLS_PER_ROUND {
        crate::gl!(
            (sRoulette.r()).spriteIds[i] = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_Ball),
                116,
                80,
                57 - i,
            )
        );
        if crate::gl!((sRoulette.r()).spriteIds[i]) != MAX_SPRITES {
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[i])].set_invisible(TRUE as u16)
            );
            crate::gl!(
                gSprites[crate::gl!((sRoulette.r()).spriteIds[i])]
                    .set_coordOffsetEnabled(TRUE as u16)
            );
        }
    }
}
fn HideWheelBalls() {
    let mut spriteId: u8 = crate::gl!((sRoulette.r()).spriteIds[0]);
    for i in 0..BALLS_PER_ROUND {
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
        crate::gl!(
            gSprites[spriteId].callback =
                Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
        );
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 0);
        for j in 0..8u8 {
            crate::gl!(gSprites[spriteId].data[j] = 0);
        }
        spriteId += 1;
    }
}
fn UpdateBallRelativeWheelAngle(sprite: &crate::global::Global<Sprite>) -> i16 {
    if crate::gl!((sRoulette.r()).wheelAngle) > crate::gl!(sprite.data[sBallAngle]) {
        crate::gl!(
            sprite.data[sBallWheelAngle] =
                360 - crate::gl!((sRoulette.r()).wheelAngle) + crate::gl!(sprite.data[sBallAngle])
        );
        if crate::gl!(sprite.data[sBallWheelAngle]) >= 360 {
            crate::gl!(sprite.data[sBallWheelAngle] -= 360);
        }
    } else {
        crate::gl!(
            sprite.data[sBallWheelAngle] =
                crate::gl!(sprite.data[sBallAngle]) - crate::gl!((sRoulette.r()).wheelAngle)
        );
    }
    crate::gl!(sprite.data[sBallWheelAngle])
}
fn UpdateSlotBelowBall(sprite: &crate::global::Global<Sprite>) -> u8 {
    crate::gl!(
        (sRoulette.r()).hitSlot =
            (UpdateBallRelativeWheelAngle(sprite) as f32 / DEGREES_PER_SLOT as i32 as f32) as u8
    );
    crate::gl!((sRoulette.r()).hitSlot)
}
fn GetBallDistanceToSlotMidpoint(sprite: &crate::global::Global<Sprite>) -> i16 {
    let angleIntoSlot: i16 = UpdateBallRelativeWheelAngle(sprite) % 30;
    let mut distanceToMidpoint: u16 = 0;
    if angleIntoSlot == SLOT_MIDPOINT {
        distanceToMidpoint = 0;
        return {
            crate::gl!(sprite.data[sSlotMidpointDist] = distanceToMidpoint as i16);
            crate::gl!(sprite.data[sSlotMidpointDist])
        };
    } else if angleIntoSlot >= SLOT_MIDPOINT {
        distanceToMidpoint = 43 - angleIntoSlot as u16;
        return {
            crate::gl!(sprite.data[sSlotMidpointDist] = distanceToMidpoint as i16);
            crate::gl!(sprite.data[sSlotMidpointDist])
        };
    } else {
        distanceToMidpoint = SLOT_MIDPOINT as u16 - angleIntoSlot as u16;
        return {
            crate::gl!(sprite.data[sSlotMidpointDist] = distanceToMidpoint as i16);
            crate::gl!(sprite.data[sSlotMidpointDist])
        };
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn UpdateBallPos(sprite: &crate::global::Global<Sprite>) {
    crate::gl!((sRoulette.r()).ballAngleSpeed += crate::gl!((sRoulette.r()).ballAngleAccel));
    crate::gl!((sRoulette.r()).ballAngle += crate::gl!((sRoulette.r()).ballAngleSpeed));
    if crate::gl!((sRoulette.r()).ballAngle) >= 360_f32 {
        crate::gl!((sRoulette.r()).ballAngle -= 360_f32);
    } else if crate::gl!((sRoulette.r()).ballAngle) < 0_f32 {
        crate::gl!((sRoulette.r()).ballAngle += 360_f32);
    }
    crate::gl!(sprite.data[sBallAngle] = crate::gl!((sRoulette.r()).ballAngle) as i16);
    crate::gl!((sRoulette.r()).ballFallSpeed += crate::gl!((sRoulette.r()).ballFallAccel));
    crate::gl!((sRoulette.r()).ballDistToCenter += crate::gl!((sRoulette.r()).ballFallSpeed));
    crate::gl!(
        sprite.data[sBallDistToCenter] = crate::gl!((sRoulette.r()).ballDistToCenter) as i16
    );
    let sin: i16 = Sin2(crate::gl!(sprite.data[sBallAngle]) as u16);
    let cos: i16 = Cos2(crate::gl!(sprite.data[sBallAngle]) as u16);
    crate::gl!(
        sprite.x2 = ((sin as i32 * crate::gl!(sprite.data[sBallDistToCenter]) as i32) >> 12) as i16
    );
    crate::gl!(
        sprite.y2 =
            ((-(cos as i32) * crate::gl!(sprite.data[sBallDistToCenter]) as i32) >> 12) as i16
    );
    if IsSEPlaying() != 0 {
        m4aMPlayPanpotControl(
            crate::gl!(&gMPlayInfo_SE1),
            TRACKS_ALL,
            crate::gl!(sprite.x2) as i8,
        );
        m4aMPlayPanpotControl(
            crate::gl!(&gMPlayInfo_SE2),
            TRACKS_ALL,
            crate::gl!(sprite.x2) as i8,
        );
    }
}
pub(crate) fn SpriteCB_BallLandInSlot(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.data[sBallAngle] =
            crate::gl!((sRoulette.r()).wheelAngle) + crate::gl!(sprite.data[sBallWheelAngle])
    );
    if crate::gl!(sprite.data[sBallAngle]) >= 360 {
        crate::gl!(sprite.data[sBallAngle] -= 360);
    }
    let sin: i16 = Sin2(crate::gl!(sprite.data[sBallAngle]) as u16);
    let cos: i16 = Cos2(crate::gl!(sprite.data[sBallAngle]) as u16);
    crate::gl!(
        sprite.x2 = ((sin as i32 * crate::gl!(sprite.data[sBallDistToCenter]) as i32) >> 12) as i16
    );
    crate::gl!(
        sprite.y2 =
            ((-(cos as i32) * crate::gl!(sprite.data[sBallDistToCenter]) as i32) >> 12) as i16
    );
    crate::gl!(sprite.y2 += gSpriteCoordOffsetY.get());
}
pub(crate) fn SpriteCB_UnstickBall_ShroomishBallFall(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    crate::gl!(sprite.data[2] += 1);
    if crate::gl!(sprite.data[sBallDistToCenter]) < -132
        || crate::gl!(sprite.data[sBallDistToCenter]) > 80
    {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
    if crate::gl!(sprite.data[2]) >= DEGREES_PER_SLOT as i16 {
        if crate::gl!(sprite.data[sStuckOnWheelLeft]) == 0 {
            if crate::gl!((sRoulette.r()).ballDistToCenter)
                <= (crate::gl!((sRoulette.r()).varA0) - 2_f32)
            {
                crate::gl!((sRoulette.r()).ballState = BALL_STATE_LANDED);
                crate::gl!((sRoulette.r()).set_ballRolling(0));
                StartSpriteAnim(sprite, crate::gl!(sprite.animCmdIndex) + 3);
                UpdateSlotBelowBall(sprite);
                crate::gl!(sprite.data[sBallDistToCenter] = 30);
                UpdateBallRelativeWheelAngle(sprite);
                crate::gl!(sprite.data[6] = crate::gl!(sprite.data[6]) / 30 * 30 + 15);
                crate::gl!(sprite.callback = Some(SpriteCB_BallLandInSlot));
                m4aSongNumStartOrChange(71);
                crate::gl!(
                    (sRoulette.r()).ballFallAccel = {
                        crate::gl!((sRoulette.r()).ballFallSpeed = 0_f32);
                        crate::gl!((sRoulette.r()).ballFallSpeed)
                    }
                );
                crate::gl!((sRoulette.r()).ballAngleSpeed = -1_f32);
            }
        } else {
            if crate::gl!((sRoulette.r()).ballDistToCenter)
                >= (crate::gl!((sRoulette.r()).varA0) - 2_f32)
            {
                crate::gl!((sRoulette.r()).ballState = BALL_STATE_LANDED);
                crate::gl!((sRoulette.r()).set_ballRolling(0));
                StartSpriteAnim(sprite, crate::gl!(sprite.animCmdIndex) + 3);
                UpdateSlotBelowBall(sprite);
                crate::gl!(sprite.data[sBallDistToCenter] = 30);
                UpdateBallRelativeWheelAngle(sprite);
                crate::gl!(sprite.data[6] = crate::gl!(sprite.data[6]) / 30 * 30 + 15);
                crate::gl!(sprite.callback = Some(SpriteCB_BallLandInSlot));
                m4aSongNumStartOrChange(71);
                crate::gl!(
                    (sRoulette.r()).ballFallAccel = {
                        crate::gl!((sRoulette.r()).ballFallSpeed = 0_f32);
                        crate::gl!((sRoulette.r()).ballFallSpeed)
                    }
                );
                crate::gl!((sRoulette.r()).ballAngleSpeed = -1_f32);
            }
        }
    }
}
pub(crate) fn SpriteCB_UnstickBall_Shroomish(sprite: &crate::global::Global<Sprite>) {
    let mut slotOffset: f32 = 0.0;
    let mut ballFallDist: f32 = 0.0;
    let mut ballFallSpeed: f32 = 0.0;
    UpdateBallPos(sprite);
    match crate::gl!(sprite.data[sBallAngle]) {
        0 => {
            if crate::gl!(sprite.data[sStuckOnWheelLeft]) != TRUE as i16 {
                slotOffset = crate::gl!(sprite.data[7]) as f32;
                ballFallDist = (slotOffset
                    * sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceHigh
                        as f32)
                    + (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow
                        as i32
                        - 1) as f32;
                ballFallSpeed = slotOffset
                    / sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                        .shroomish
                        .fallSlowdown as f32;
            } else {
                return;
            }
        }
        180 if crate::gl!(sprite.data[sStuckOnWheelLeft]) != 0 => {
            slotOffset = crate::gl!(sprite.data[7]) as f32;
            ballFallDist = (slotOffset
                * sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceHigh as f32)
                + (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow as i32
                    - 1) as f32;
            ballFallSpeed = -(slotOffset
                / sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                    .shroomish
                    .fallSlowdown as f32);
        }
        _ => {
            return;
        }
    }
    crate::gl!((sRoulette.r()).varA0 = crate::gl!((sRoulette.r()).ballDistToCenter));
    crate::gl!((sRoulette.r()).ballFallSpeed = ballFallSpeed);
    crate::gl!(
        (sRoulette.r()).ballFallAccel =
            -(((ballFallSpeed * 2_f32) / ballFallDist) + (2_f32 / (ballFallDist * ballFallDist)))
    );
    crate::gl!((sRoulette.r()).ballAngleSpeed = 0_f32);
    crate::gl!(sprite.set_animPaused(FALSE));
    crate::gl!(sprite.animNum = 0);
    crate::gl!(sprite.set_animBeginning(TRUE as u16));
    crate::gl!(sprite.set_animEnded(FALSE as u16));
    crate::gl!(sprite.callback = Some(SpriteCB_UnstickBall_ShroomishBallFall));
    crate::gl!(sprite.data[2] = 0);
}
pub(crate) fn SpriteCB_UnstickBall_TaillowDrop(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.y2 = ((crate::gl!(sprite.data[2]) as f32 * 0_f32)
            * crate::gl!(sprite.data[2]) as f32) as i16
            - 45
    );
    crate::gl!(sprite.data[2] += 1);
    if crate::gl!(sprite.data[2]) >= DEGREES_PER_SLOT as i16 && crate::gl!(sprite.y2) >= 0 {
        crate::gl!((sRoulette.r()).ballState = BALL_STATE_LANDED);
        crate::gl!((sRoulette.r()).set_ballRolling(0));
        StartSpriteAnim(sprite, crate::gl!(sprite.animCmdIndex) + 3);
        UpdateSlotBelowBall(sprite);
        crate::gl!(sprite.data[4] = 30);
        UpdateBallRelativeWheelAngle(sprite);
        crate::gl!(sprite.data[6] = crate::gl!(sprite.data[6]) / 30 * 30 + 15);
        crate::gl!(sprite.callback = Some(SpriteCB_BallLandInSlot));
        m4aSongNumStartOrChange(71);
        crate::gl!((sRoulette.r()).set_ballUnstuck(TRUE));
    }
}
pub(crate) fn SpriteCB_UnstickBall_TaillowPickUp(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[2]);
        crate::gl!(sprite.data[2] += 1);
        t1
    }) < 45
    {
        crate::gl!(sprite.y2 -= 1);
        if crate::gl!(sprite.data[2]) == 45
            && ({
                let gl_i34 = crate::gl!((sRoulette.r()).spriteIds[55]);
                crate::gl!(gSprites[gl_i34].animCmdIndex)
            }) == 1
        {
            crate::gl!(sprite.y2 += 1);
        }
    } else {
        if crate::gl!(sprite.data[2]) < crate::gl!(sprite.data[7]) {
            if crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[55])].animDelayCounter())
                == 0
            {
                if ({
                    let gl_i35 = crate::gl!((sRoulette.r()).spriteIds[55]);
                    crate::gl!(gSprites[gl_i35].animCmdIndex)
                }) == 1
                {
                    crate::gl!(sprite.y2 += 1);
                } else {
                    crate::gl!(sprite.y2 -= 1);
                }
            }
        } else {
            crate::gl!(sprite.set_animPaused(FALSE));
            crate::gl!(sprite.animNum = 1);
            crate::gl!(sprite.set_animBeginning(TRUE as u16));
            crate::gl!(sprite.set_animEnded(FALSE as u16));
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.callback = Some(SpriteCB_UnstickBall_TaillowDrop));
            m4aSongNumStart(SE_BALL_THROW);
        }
    }
}
pub(crate) fn SpriteCB_UnstickBall_Taillow(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    match crate::gl!(sprite.data[sBallAngle]) {
        90 => {
            if crate::gl!(sprite.data[sStuckOnWheelLeft]) != TRUE as i16 {
                crate::gl!(
                    sprite.callback =
                        Some(SpriteCB_UnstickBall_TaillowPickUp as fn(crate::global::Ref<Sprite>))
                );
                crate::gl!(sprite.data[2] = 0);
            }
        }
        270 if crate::gl!(sprite.data[sStuckOnWheelLeft]) != 0 => {
            crate::gl!(
                sprite.callback =
                    Some(SpriteCB_UnstickBall_TaillowPickUp as fn(crate::global::Ref<Sprite>))
            );
            crate::gl!(sprite.data[2] = 0);
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_UnstickBall(sprite: crate::global::Ref<Sprite>) {
    UpdateBallPos(sprite);
    match crate::gl!((sRoulette.r()).useTaillow()) {
        TRUE => {
            CreateTaillowSprite(sprite);
            crate::gl!(sprite.callback = Some(SpriteCB_UnstickBall_Taillow));
        }
        _ => {
            CreateShroomishSprite(sprite);
            crate::gl!(sprite.callback = Some(SpriteCB_UnstickBall_Shroomish));
        }
    }
}
pub(crate) fn SpriteCB_RollBall_TryLandAdjacent(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    if ({
        let t1 = crate::gl!(sprite.data[2]);
        crate::gl!(sprite.data[2] -= 1);
        t1
    }) == 16
    {
        crate::gl!((sRoulette.r()).ballFallSpeed *= -1_f32);
    }
    if crate::gl!(sprite.data[2]) == 0 {
        if crate::gl!(sprite.data[sStillStuck]) == 0 {
            crate::gl!((sRoulette.r()).ballState = BALL_STATE_LANDED);
            crate::gl!((sRoulette.r()).set_ballRolling(0));
            StartSpriteAnim(sprite, crate::gl!(sprite.animCmdIndex) + 3);
            UpdateSlotBelowBall(sprite);
            crate::gl!(sprite.data[4] = 30);
            UpdateBallRelativeWheelAngle(sprite);
            crate::gl!(sprite.data[6] = crate::gl!(sprite.data[6]) / 30 * 30 + 15);
            crate::gl!(sprite.callback = Some(SpriteCB_BallLandInSlot));
            m4aSongNumStartOrChange(71);
        } else {
            crate::gl!(sprite.set_animPaused(TRUE));
            m4aSongNumStart(SE_BALL_BOUNCE_1);
            SetBallStuck(sprite);
        }
    }
}
pub(crate) fn SpriteCB_RollBall_TryLand(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    crate::gl!(sprite.data[2] = 0);
    UpdateSlotBelowBall(sprite);
    if sRouletteSlots[crate::gl!((sRoulette.r()).hitSlot)].flag
        & crate::gl!((sRoulette.r()).hitFlags)
        == 0
    {
        crate::gl!((sRoulette.r()).ballState = BALL_STATE_LANDED);
        crate::gl!((sRoulette.r()).set_ballRolling(0));
        StartSpriteAnim(sprite, crate::gl!(sprite.animCmdIndex) + 3);
        UpdateSlotBelowBall(sprite);
        crate::gl!(sprite.data[4] = 30);
        UpdateBallRelativeWheelAngle(sprite);
        crate::gl!(sprite.data[6] = crate::gl!(sprite.data[6]) / 30 * 30 + 15);
        crate::gl!(sprite.callback = Some(SpriteCB_BallLandInSlot));
        m4aSongNumStartOrChange(71);
    } else {
        let mut slotId: u8 = 0;
        m4aSongNumStart(SE_BALL_BOUNCE_1);
        let fallRight: u32 = Random() as u32 & 1;
        if fallRight != 0 {
            crate::gl!((sRoulette.r()).ballAngleSpeed = 0_f32);
            crate::gl!(
                (sRoulette.r()).stuckHitSlot = {
                    slotId = ((crate::gl!((sRoulette.r()).hitSlot) as i32 + 1) % 12) as u8;
                    slotId
                }
            );
        } else {
            let mut temp: f32 = 0.0;
            crate::gl!(
                (sRoulette.r()).ballAngleSpeed = ({
                    temp = sRouletteTables[crate::gl!((sRoulette.r()).tableId())].var1C;
                    temp
                }) * 2_f32
            );
            slotId = ((crate::gl!((sRoulette.r()).hitSlot) as i32 + NUM_ROULETTE_SLOTS as i32 - 1)
                % 12) as u8;
            crate::gl!((sRoulette.r()).stuckHitSlot = crate::gl!((sRoulette.r()).hitSlot));
        }
        if sRouletteSlots[slotId].flag & crate::gl!((sRoulette.r()).hitFlags) != 0 {
            crate::gl!(sprite.data[sStillStuck] = TRUE as i16);
            crate::gl!(
                sprite.data[2] =
                    sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow as i16
            );
        } else {
            crate::gl!(sprite.data[sStillStuck] = FALSE as i16);
            if crate::gl!((sRoulette.r()).tableId()) != 0 {
                crate::gl!(
                    sprite.data[2] = sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                        .randDistanceHigh as i16
                );
            } else {
                crate::gl!(
                    sprite.data[2] = sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                        .randDistanceLow as i16
                );
                if fallRight != 0 {
                    crate::gl!((sRoulette.r()).ballAngleSpeed = 0_f32);
                } else {
                    crate::gl!((sRoulette.r()).ballAngleSpeed = -1_f32);
                }
            }
        }
        crate::gl!((sRoulette.r()).ballFallSpeed = 0_f32);
        crate::gl!(sprite.callback = Some(SpriteCB_RollBall_TryLandAdjacent));
        crate::gl!(sprite.data[sState] = 5);
    }
}
pub(crate) fn SpriteCB_RollBall_Slow(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    if crate::gl!((sRoulette.r()).ballAngleSpeed) > 0_f32 {
        return;
    }
    UpdateSlotBelowBall(sprite);
    if GetBallDistanceToSlotMidpoint(sprite) == 0 {
        crate::gl!((sRoulette.r()).ballAngleAccel = 0_f32);
        crate::gl!(
            (sRoulette.r()).ballAngleSpeed -= sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                .wheelSpeed as f32
                / (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].wheelDelay as i32 + 1)
                    as f32
        );
        crate::gl!(sprite.data[sState] = 4);
        crate::gl!(sprite.callback = Some(SpriteCB_RollBall_TryLand));
    } else {
        if crate::gl!((sRoulette.r()).ballAngleAccel) != 0_f32
            && crate::gl!((sRoulette.r()).ballAngleSpeed) < 0_f32
        {
            crate::gl!((sRoulette.r()).ballAngleAccel = 0_f32);
            crate::gl!((sRoulette.r()).ballAngleSpeed = 0_f32);
            crate::gl!((sRoulette.r()).ballFallSpeed /= 1_f32);
        }
    }
}
pub(crate) fn SpriteCB_RollBall_Medium(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    if crate::gl!((sRoulette.r()).ballDistToCenter) > 40_f32 {
        return;
    }
    crate::gl!(
        (sRoulette.r()).ballFallSpeed =
            -(4_f32 / crate::gl!((sRoulette.r()).ballTravelDistSlow) as f32)
    );
    crate::gl!(
        (sRoulette.r()).ballAngleAccel = -(crate::gl!((sRoulette.r()).ballAngleSpeed)
            / crate::gl!((sRoulette.r()).ballTravelDistSlow) as f32)
    );
    crate::gl!(sprite.animNum = 2);
    crate::gl!(sprite.set_animBeginning(TRUE as u16));
    crate::gl!(sprite.set_animEnded(FALSE as u16));
    crate::gl!(sprite.data[sState] = 3);
    crate::gl!(sprite.callback = Some(SpriteCB_RollBall_Slow));
}
pub(crate) fn SpriteCB_RollBall_Fast(sprite: &crate::global::Global<Sprite>) {
    UpdateBallPos(sprite);
    if crate::gl!((sRoulette.r()).ballDistToCenter) > 60_f32 {
        return;
    }
    m4aSongNumStartOrChange(SE_ROULETTE_BALL2);
    crate::gl!(
        (sRoulette.r()).ballFallSpeed =
            -(20_f32 / crate::gl!((sRoulette.r()).ballTravelDistMed) as f32)
    );
    crate::gl!(
        (sRoulette.r()).ballAngleAccel = (1_f32 - crate::gl!((sRoulette.r()).ballAngleSpeed))
            / crate::gl!((sRoulette.r()).ballTravelDistMed) as f32
    );
    crate::gl!(sprite.animNum = 1);
    crate::gl!(sprite.set_animBeginning(TRUE as u16));
    crate::gl!(sprite.set_animEnded(FALSE as u16));
    crate::gl!(sprite.data[sState] = 2);
    crate::gl!(sprite.callback = Some(SpriteCB_RollBall_Medium));
}
pub(crate) fn SpriteCB_RollBall_Start(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sState] = 1);
    crate::gl!(sprite.data[2] = 0);
    UpdateBallPos(sprite);
    crate::gl!(sprite.set_invisible(FALSE as u16));
    crate::gl!(sprite.callback = Some(SpriteCB_RollBall_Fast));
}
fn CreateShroomishSprite(ball: crate::global::Ref<Sprite>) {
    let mut coords: CArray<CArray<i16, 2>, 2> = zeroed();
    coords[0][0] = 116;
    coords[0][1] = 44;
    coords[1][0] = 116;
    coords[1][1] = 112;
    let t: u16 = crate::gl!(ball.data[7]) as u16 - 2;
    let roulette: &crate::global::Global<Roulette> = sRoulette.r();
    crate::gl!(
        (sRoulette.r()).spriteIds[55] = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Shroomish),
            36,
            -12,
            50,
        )
    );
    crate::gl!(
        (sRoulette.r()).spriteIds[56] = CreateSprite(
            crate::global::Rom::of(&sSpriteTemplate_ShroomishShadow[0]),
            coords[crate::gl!(ball.data[sStuckOnWheelLeft])][0],
            coords[crate::gl!(ball.data[sStuckOnWheelLeft])][1],
            59,
        )
    );
    crate::gl!(
        (sRoulette.r()).spriteIds[57] = CreateSprite(
            crate::global::Rom::of(&sSpriteTemplate_ShroomishShadow[1]),
            36,
            140,
            51,
        )
    );
    crate::gl!(
        gSprites[crate::gl!((sRoulette.r()).spriteIds[57])]
            .oam
            .set_objMode(ST_OAM_OBJ_BLEND)
    );
    for i in 0..3u8 {
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON])]
                .set_coordOffsetEnabled(FALSE as u16)
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON])]
                .set_invisible(TRUE as u16)
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON])]
                .set_animPaused(TRUE)
        );
        crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON])]
                .set_affineAnimPaused(TRUE)
        );
        {
            let gl_v = crate::gl!((sRoulette.r()).spriteIds[55]) as i16;
            let gl_i36 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON]);
            let gl_i37 = sMonSpriteId;
            crate::gl!(gSprites[gl_i36].data[gl_i37] = gl_v)
        };
        {
            let gl_v = crate::gl!((sRoulette.r()).spriteIds[56]) as i16;
            let gl_i38 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON]);
            let gl_i39 = sBallShadowSpriteId;
            crate::gl!(gSprites[gl_i38].data[gl_i39] = gl_v)
        };
        {
            let gl_v = crate::gl!((sRoulette.r()).spriteIds[57]) as i16;
            let gl_i40 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON]);
            let gl_i41 = sMonShadowSpriteId;
            crate::gl!(gSprites[gl_i40].data[gl_i41] = gl_v)
        };
        {
            let gl_i42 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON]);
            crate::gl!(gSprites[gl_i42].data[2] = t as i16)
        };
        {
            let gl_v = crate::gl!(ball.data[7])
                * sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceHigh as i16
                + (sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceLow as i16
                    + -1);
            let gl_i43 = crate::gl!((sRoulette.r()).spriteIds[i as i32 + SPR_CLEAR_MON]);
            crate::gl!(gSprites[gl_i43].data[3] = gl_v)
        };
    }
    crate::gl!(
        gSprites[crate::gl!((sRoulette.r()).spriteIds[56])].set_coordOffsetEnabled(TRUE as u16)
    );
    crate::gl!(
        (sRoulette.r()).ball = {
            // SAFETY: a global.
            crate::global::Loan::to(ball)
        }
    );
}
fn CreateTaillowSprite(ball: crate::global::Ref<Sprite>) {
    let mut coords: CArray<CArray<i16, 2>, 2> = zeroed();
    coords[0][0] = 256;
    coords[0][1] = 84;
    coords[1][0] = -16;
    coords[1][1] = 84;
    let t: i16 = crate::gl!(ball.data[7]) - 2;
    crate::gl!(
        (sRoulette.r()).spriteIds[55] = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Taillow),
            coords[crate::gl!(ball.data[sStuckOnWheelLeft])][0],
            coords[crate::gl!(ball.data[sStuckOnWheelLeft])][1],
            50,
        )
    );
    StartSpriteAnim(
        {
            let gl_i44 = crate::gl!((sRoulette.r()).spriteIds[55]);
            crate::gl!(&gSprites[gl_i44])
        },
        crate::gl!(ball.data[sStuckOnWheelLeft]) as u8,
    );
    crate::gl!(
        (sRoulette.r()).spriteIds[56] = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_TaillowShadow),
            coords[crate::gl!(ball.data[sStuckOnWheelLeft])][0],
            coords[crate::gl!(ball.data[sStuckOnWheelLeft])][1],
            51,
        )
    );
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[56])].set_affineAnimPaused(TRUE));
    crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[56])].set_animPaused(TRUE));
    crate::gl!(
        ball.data[7] = t * sRouletteTables[crate::gl!((sRoulette.r()).tableId())].randDistanceHigh
            as i16
            + (sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                .taillow
                .baseDropDelay as i16
                + 45)
    );
    for i in 0..2u8 {
        {
            let gl_v = crate::gl!((sRoulette.r()).spriteIds[55]) as i16;
            let gl_i45 = crate::gl!((sRoulette.r()).spriteIds[SPR_CLEAR_MON + i as i32]);
            let gl_i46 = sMonSpriteId;
            crate::gl!(gSprites[gl_i45].data[gl_i46] = gl_v)
        };
        {
            let gl_v = crate::gl!((sRoulette.r()).spriteIds[56]) as i16;
            let gl_i47 = crate::gl!((sRoulette.r()).spriteIds[SPR_CLEAR_MON + i as i32]);
            let gl_i48 = sBallShadowSpriteId;
            crate::gl!(gSprites[gl_i47].data[gl_i48] = gl_v)
        };
        {
            let gl_v = crate::gl!((sRoulette.r()).spriteIds[56]) as i16;
            let gl_i49 = crate::gl!((sRoulette.r()).spriteIds[SPR_CLEAR_MON + i as i32]);
            let gl_i50 = sMonShadowSpriteId;
            crate::gl!(gSprites[gl_i49].data[gl_i50] = gl_v)
        };
        {
            let gl_i51 = crate::gl!((sRoulette.r()).spriteIds[SPR_CLEAR_MON + i as i32]);
            crate::gl!(gSprites[gl_i51].data[2] = t)
        };
        {
            let gl_i52 = crate::gl!((sRoulette.r()).spriteIds[SPR_CLEAR_MON + i as i32]);
            crate::gl!(gSprites[gl_i52].data[3] = crate::gl!(ball.data[7]) - 45)
        };
    }
    crate::gl!(
        (sRoulette.r()).ball = {
            // SAFETY: a global.
            crate::global::Loan::to(ball)
        }
    );
}
fn SetBallStuck(sprite: &crate::global::Global<Sprite>) {
    let mut numCandidates: u8 = 0;
    let mut maxSlotToCheck: u8 = 5;
    let mut betSlotId: u8 = 0;
    let mut slotCandidates: CArray<u8, 10> = CArray([0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let rand: u16 = Random();
    crate::gl!((sRoulette.r()).ballState = BALL_STATE_STUCK);
    crate::gl!((sRoulette.r()).set_ballStuck(TRUE));
    crate::gl!((sRoulette.r()).set_ballUnstuck(FALSE));
    crate::gl!((sRoulette.r()).hitSlot = 0xFF);
    crate::gl!((sRoulette.r()).ballAngle = crate::gl!(sprite.data[sBallAngle]) as f32);
    crate::gl!((sRoulette.r()).ballFallSpeed = 0_f32);
    crate::gl!(
        (sRoulette.r()).ballAngleSpeed =
            sRouletteTables[crate::gl!((sRoulette.r()).tableId())].var1C
    );
    let mut angle: u16 = crate::gl!((sRoulette.r()).tableId()) as u16 * DEGREES_PER_SLOT
        + 33
        + (1 - crate::gl!((sRoulette.r()).useTaillow()) as u16) * 15;
    let mut i: u8 = 0;
    while i < 4 {
        if (angle as i32) < crate::gl!(sprite.data[sBallAngle]) as i32
            && crate::gl!(sprite.data[sBallAngle]) as i32 <= angle as i32 + 90
        {
            crate::gl!(sprite.data[sStuckOnWheelLeft] = (i as i32 / 2) as i16);
            crate::gl!((sRoulette.r()).set_useTaillow((i as i32 % 2) as u8));
            break;
        }
        if i == 3 {
            crate::gl!(sprite.data[sStuckOnWheelLeft] = TRUE as i16);
            crate::gl!((sRoulette.r()).set_useTaillow(TRUE));
            break;
        }
        angle += 90;
        i += 1;
    }
    if crate::gl!((sRoulette.r()).useTaillow()) != 0 {
        if crate::gl!(sprite.data[sStuckOnWheelLeft]) != 0 {
            PlayCry_Normal(SPECIES_TAILLOW, -63);
        } else {
            PlayCry_Normal(SPECIES_TAILLOW, 63);
        }
    } else {
        PlayCry_Normal(SPECIES_SHROOMISH as u16, -63);
    }
    let slotsToSkip: u8 = 2;
    let mut slotId: u8 = ((crate::gl!((sRoulette.r()).stuckHitSlot) as i32 + 2) % 12) as u8;
    if crate::gl!((sRoulette.r()).useTaillow()) == 1 && crate::gl!((sRoulette.r()).tableId()) == 1 {
        maxSlotToCheck += 6;
    } else {
        maxSlotToCheck += slotsToSkip;
    }
    for i in slotsToSkip..maxSlotToCheck {
        if crate::gl!((sRoulette.r()).hitFlags) & sRouletteSlots[slotId].flag == 0 {
            slotCandidates[{
                let t1 = numCandidates;
                numCandidates += 1;
                t1
            }] = i;
            if betSlotId == 0
                && sRouletteSlots[slotId].flag
                    & sGridSelections[crate::gl!(
                        (sRoulette.r()).betSelection[crate::gl!((sRoulette.r()).curBallNum())]
                    )]
                    .inSelectionFlags
                    != 0
            {
                betSlotId = i;
            }
        }
        slotId = ((slotId as i32 + 1) % 12) as u8;
    }
    if (crate::gl!((sRoulette.r()).useTaillow()) as i32 + 1)
        & crate::gl!((sRoulette.r()).partySpeciesFlags) as i32
        != 0
    {
        if betSlotId != 0 && rand as i32 % 256 < 192 {
            crate::gl!(sprite.data[7] = betSlotId as i16);
        } else {
            crate::gl!(
                sprite.data[7] = slotCandidates[rem_i32(rand as i32, numCandidates as i32)] as i16
            );
        }
    } else {
        crate::gl!(
            sprite.data[7] = slotCandidates[rem_i32(rand as i32, numCandidates as i32)] as i16
        );
    }
    crate::gl!(sprite.callback = Some(SpriteCB_UnstickBall));
}
pub(crate) fn SpriteCB_ShroomishExit(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) >= crate::gl!(sprite.data[3])
    {
        crate::gl!(sprite.x -= 2);
        if crate::gl!(sprite.x) < -16 {
            if crate::gl!((sRoulette.r()).ballUnstuck()) == 0 {
                crate::gl!((sRoulette.r()).set_ballUnstuck(TRUE));
            }
            DestroySprite(sprite);
            crate::gl!((sRoulette.r()).shroomishShadowTimer = 0);
            crate::gl!((sRoulette.r()).shroomishShadowAlpha = sShroomishShadowAlphas[0]);
        }
    }
}
pub(crate) fn SpriteCB_ShroomishShakeScreen(sprite: &crate::global::Global<Sprite>) {
    let mut screenShakeIdx: i32 = 0;
    let mut screenShakeOffsets: CArray<CArray<u16, 4>, 3> = zeroed();
    screenShakeOffsets[0][0] = 65535;
    screenShakeOffsets[0][1] = 0;
    screenShakeOffsets[0][2] = 1;
    screenShakeOffsets[0][3] = 0;
    screenShakeOffsets[1][0] = 65534;
    screenShakeOffsets[1][1] = 0;
    screenShakeOffsets[1][2] = 2;
    screenShakeOffsets[1][3] = 0;
    screenShakeOffsets[2][0] = 65533;
    screenShakeOffsets[2][1] = 0;
    screenShakeOffsets[2][2] = 3;
    screenShakeOffsets[2][3] = 0;
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) < crate::gl!(sprite.data[3])
    {
        if crate::gl!(sprite.data[1]) as i32 & 1 != 0 {
            gSpriteCoordOffsetY.set(
                screenShakeOffsets[crate::gl!(sprite.data[2]) / 2][crate::gl!(sprite.data[7])]
                    as i16,
            );
            screenShakeIdx = crate::gl!(sprite.data[7]) as i32 + 1;
            crate::gl!(sprite.data[7] = screenShakeIdx as i16 - (screenShakeIdx / 4) as i16 * 4);
        }
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    } else {
        gSpriteCoordOffsetY.set(0);
        crate::gl!(gSprites[crate::gl!((sRoulette.r()).spriteIds[55])].set_animPaused(FALSE));
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_ShroomishFall(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[1] += 1);
    let timer: f32 = crate::gl!(sprite.data[1]) as f32;
    crate::gl!(sprite.y2 = ((timer * 0_f32) * timer) as i16);
    crate::gl!(
        (sRoulette.r()).shroomishShadowAlpha = sShroomishShadowAlphas
            [(crate::gl!((sRoulette.r()).shroomishShadowTimer) as i32 - 1) / 2]
    );
    if crate::gl!((sRoulette.r()).shroomishShadowTimer) < 19 {
        crate::gl!((sRoulette.r()).shroomishShadowTimer += 1);
    }
    if crate::gl!(sprite.data[1]) > 60 {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_ShroomishExit));
        {
            let gl_i53 = crate::gl!(sprite.data[sMonShadowSpriteId]);
            crate::gl!(gSprites[gl_i53].callback = Some(SpriteCB_ShroomishExit))
        };
        {
            let gl_i54 = crate::gl!(sprite.data[sMonShadowSpriteId]);
            crate::gl!(gSprites[gl_i54].data[1] = -2)
        };
        crate::gl!(
            gSprites[crate::gl!(sprite.data[sBallShadowSpriteId])].set_invisible(FALSE as u16)
        );
        {
            let gl_i55 = crate::gl!(sprite.data[sBallShadowSpriteId]);
            crate::gl!(gSprites[gl_i55].callback = Some(SpriteCB_ShroomishShakeScreen))
        };
        m4aSongNumStart(SE_M_STRENGTH);
    }
}
pub(crate) fn SpriteCB_Shroomish(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) == 0 {
        if (*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft] == 0 {
            if (*crate::gl!((sRoulette.r()).ball)).data[sBallAngle] as i32
                != sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                    .shroomish
                    .startAngle as i32
            {
                return;
            }
        } else {
            if (*crate::gl!((sRoulette.r()).ball)).data[sBallAngle] as i32
                != sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                    .shroomish
                    .startAngle as i32
                    + 180
            {
                return;
            }
        }
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.data[7] += 1);
        m4aSongNumStart(SE_FALL);
        crate::gl!((sRoulette.r()).shroomishShadowTimer = 1);
        crate::gl!((sRoulette.r()).shroomishShadowAlpha = sShroomishShadowAlphas[0]);
    } else {
        crate::gl!(
            (sRoulette.r()).shroomishShadowAlpha = sShroomishShadowAlphas
                [(crate::gl!((sRoulette.r()).shroomishShadowTimer) as i32 - 1) / 2]
        );
        if crate::gl!((sRoulette.r()).shroomishShadowTimer) < 19 {
            crate::gl!((sRoulette.r()).shroomishShadowTimer += 1);
        }
        if (*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft] == 0 {
            if (*crate::gl!((sRoulette.r()).ball)).data[sBallAngle] as i32
                != sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                    .shroomish
                    .dropAngle as i32
            {
                return;
            }
        } else {
            if (*crate::gl!((sRoulette.r()).ball)).data[sBallAngle] as i32
                != sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                    .shroomish
                    .dropAngle as i32
                    + 180
            {
                return;
            }
        }
        {
            let gl_i56 = crate::gl!(sprite.data[sMonSpriteId]);
            crate::gl!(gSprites[gl_i56].callback = Some(SpriteCB_ShroomishFall))
        };
        crate::gl!(gSprites[crate::gl!(sprite.data[sMonSpriteId])].set_invisible(FALSE as u16));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>)));
        crate::gl!(sprite.data[7] = 0);
    }
}
pub(crate) fn SpriteCB_TaillowShadow_Flash(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
}
pub(crate) fn SpriteCB_Taillow_FlyAway(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.y) > -16 {
        crate::gl!(sprite.y -= 1);
    } else {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.set_animPaused(TRUE));
        m4aSongNumStop(SE_TAILLOW_WING_FLAP);
        DestroySprite(sprite);
        FreeOamMatrix(crate::gl!(
            gSprites[crate::gl!((sRoulette.r()).spriteIds[56])]
                .oam
                .matrixNum()
        ) as u8);
        DestroySprite({
            let gl_i57 = crate::gl!((sRoulette.r()).spriteIds[56]);
            crate::gl!(&gSprites[gl_i57])
        });
    }
}
pub(crate) fn SpriteCB_Taillow_PickUpBall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) >= 0 {
        crate::gl!(sprite.data[1] -= 1);
        crate::gl!(sprite.y -= 1);
        if crate::gl!(sprite.data[1]) == 0 && crate::gl!(sprite.animCmdIndex) == 1 {
            crate::gl!(sprite.y2 += 1);
        }
    } else {
        if crate::gl!(sprite.data[3]) >= 0 {
            crate::gl!(sprite.data[3] -= 1);
            if crate::gl!(sprite.animDelayCounter()) == 0 {
                if crate::gl!(sprite.animCmdIndex) == 1 {
                    crate::gl!(sprite.y2 += 1);
                } else {
                    crate::gl!(sprite.y2 -= 1);
                }
            }
        } else {
            m4aSongNumStart(SE_FALL);
            StartSpriteAnim(
                sprite,
                (*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft] as u8 + 4,
            );
            crate::gl!(sprite.callback = Some(SpriteCB_Taillow_FlyAway));
            crate::gl!(
                gSprites[crate::gl!(sprite.data[sMonShadowSpriteId])].set_affineAnimPaused(FALSE)
            );
        }
    }
}
pub(crate) fn SpriteCB_Taillow_FlyIn(sprite: &crate::global::Global<Sprite>) {
    let xMoveOffsets: CArray<i8, 2> = CArray([-1, 1]);
    let mut yMoveOffsets: CArray<CArray<i8, 2>, 8> = zeroed();
    yMoveOffsets[0][0] = 2;
    yMoveOffsets[0][1] = 0;
    yMoveOffsets[1][0] = 2;
    yMoveOffsets[1][1] = 0;
    yMoveOffsets[2][0] = 2;
    yMoveOffsets[2][1] = -1;
    yMoveOffsets[3][0] = 2;
    yMoveOffsets[3][1] = -1;
    yMoveOffsets[4][0] = 2;
    yMoveOffsets[4][1] = -1;
    yMoveOffsets[5][0] = 2;
    yMoveOffsets[5][1] = -1;
    yMoveOffsets[6][0] = 2;
    yMoveOffsets[6][1] = -2;
    yMoveOffsets[7][0] = 2;
    yMoveOffsets[7][1] = -2;
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] -= 1);
        t1
    }) > 7
    {
        crate::gl!(
            sprite.x += xMoveOffsets[(*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft]]
                as i16
                * 2
        );
        if IsSEPlaying() != 0 {
            let pan: i8 = -(((116 - crate::gl!(sprite.x) as i32) / 2) as i8);
            m4aMPlayPanpotControl(crate::gl!(&gMPlayInfo_SE1), TRACKS_ALL, pan);
            m4aMPlayPanpotControl(crate::gl!(&gMPlayInfo_SE2), TRACKS_ALL, pan);
        }
    } else {
        if crate::gl!(sprite.data[1]) >= 0 {
            crate::gl!(
                sprite.x += xMoveOffsets
                    [(*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft]]
                    as i16
                    * yMoveOffsets[7 - crate::gl!(sprite.data[1]) as i32][0] as i16
            );
            crate::gl!(sprite.y += yMoveOffsets[7 - crate::gl!(sprite.data[1]) as i32][1] as i16);
        } else {
            m4aSongNumStartOrChange(SE_TAILLOW_WING_FLAP);
            if (*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft] == 0 {
                PlayCry_Normal(SPECIES_TAILLOW, 63);
            } else {
                PlayCry_Normal(SPECIES_TAILLOW, -63);
            }
            StartSpriteAnim(
                sprite,
                (*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft] as u8 + 2,
            );
            crate::gl!(sprite.data[1] = 45);
            crate::gl!(sprite.callback = Some(SpriteCB_Taillow_PickUpBall));
        }
    }
}
pub(crate) fn SpriteCB_TaillowShadow_FlyIn(sprite: &crate::global::Global<Sprite>) {
    let moveDir: CArray<i8, 2> = CArray([-1, 1]);
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] -= 1);
        t1
    }) >= 0
    {
        crate::gl!(
            sprite.x +=
                moveDir[(*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft]] as i16 * 2
        );
        crate::gl!(
            gSprites[crate::gl!(sprite.data[sMonShadowSpriteId])].set_invisible(
                crate::gl!(gSprites[crate::gl!(sprite.data[sMonShadowSpriteId])].invisible()) ^ 1,
            )
        );
    } else {
        crate::gl!(sprite.callback = Some(SpriteCB_TaillowShadow_Flash));
    }
}
pub(crate) fn SpriteCB_Taillow(sprite: &crate::global::Global<Sprite>) {
    if (*crate::gl!((sRoulette.r()).ball)).data[sStuckOnWheelLeft] == FALSE as i16 {
        if (*crate::gl!((sRoulette.r()).ball)).data[sBallAngle] as i32
            == sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                .taillow
                .rightStartAngle as i32
                + 90
        {
            {
                let gl_i58 = crate::gl!(sprite.data[sMonShadowSpriteId]);
                crate::gl!(gSprites[gl_i58].data[1] = 52)
            };
            {
                let gl_i59 = crate::gl!(sprite.data[sMonSpriteId]);
                crate::gl!(gSprites[gl_i59].data[1] = 52)
            };
        } else {
            return;
        }
    } else {
        if (*crate::gl!((sRoulette.r()).ball)).data[sBallAngle] as i32
            == sRouletteTables[crate::gl!((sRoulette.r()).tableId())]
                .taillow
                .leftStartAngle as i32
                + 270
        {
            {
                let gl_i60 = crate::gl!(sprite.data[sMonShadowSpriteId]);
                crate::gl!(gSprites[gl_i60].data[1] = 46)
            };
            {
                let gl_i61 = crate::gl!(sprite.data[sMonSpriteId]);
                crate::gl!(gSprites[gl_i61].data[1] = 46)
            };
        } else {
            return;
        }
    }
    {
        let gl_i62 = crate::gl!(sprite.data[sMonShadowSpriteId]);
        crate::gl!(gSprites[gl_i62].callback = Some(SpriteCB_TaillowShadow_FlyIn))
    };
    {
        let gl_i63 = crate::gl!(sprite.data[sMonSpriteId]);
        crate::gl!(gSprites[gl_i63].callback = Some(SpriteCB_Taillow_FlyIn))
    };
    m4aSongNumStart(SE_FALL);
}
