//! Translated from `src/frontier_pass.c` by tools/rustport/c2rs.py.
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
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_pyramid::CurrentBattlePyramidLocation;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, HideBg, ResetBgsAndClearDma3BusyFlags, SetBgAffine,
    SetBgAttribute, ShowBg, UnsetBgTilemapBuffer,
};
use crate::bg::{CopyToBgTilemapBuffer, CopyToBgTilemapBufferRect_ChangePalette};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::FlagGet;
use crate::gpu_regs::{DisableInterrupts, SetGpuReg};
use crate::international_string_util::{GetStringCenterAlignXOffset, GetStringRightAlignXOffset};
use crate::math_util::MathUtil_Inv16;
use crate::menu::{
    AddTextPrinterParameterized3, DecompressAndCopyTileDataToVram,
    FreeTempTileDataBuffersIfPossible, ResetTempTileDataBuffers, malloc_and_decompress,
};
use crate::menu_helpers::SetVBlankHBlankCallbacksToNull;
use crate::overworld::{GetCurrentRegionMapSectionId, Overworld_PlaySpecialMapMusic};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, ResetPaletteFade, TransferPlttBuffer,
    UpdatePaletteFade,
};
use crate::recorded_battle::{CanCopyRecordedBattleSaveData, PlayRecordedBattle};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::{PlayBGM, PlaySE};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeSpriteTilesByTag, LoadOam,
    ProcessSpriteCopyRequests, ResetAffineAnimData, ResetSpriteData,
};
use crate::string_util::ConvertIntToDecimalStringN;
use crate::string_util::gStringVar4;
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::trainer_card::{CountPlayerTrainerStars, ShowPlayerTrainerCard};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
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
// The C's names for task and sprite data slots.
const tZoomOut: usize = 0;
// Data tables (translate with cdata.py): sMaleHead_Pal sFemaleHead_Pal sMapScreen_Gfx sCursor_Gfx sHeads_Gfx sMapCursor_Gfx sMapScreen_Tilemap sMapAndCard_ZoomedOut_Tilemap sCardBall_Filled_Tilemap sBattleRecord_Tilemap sMapAndCard_Zooming_Tilemap sBgAffineCoords sPassBgTemplates sMapBgTemplates sPassWindowTemplates sMapWindowTemplates sTextColors sPassAreasLayout sCursorSpriteSheets sHeadsSpriteSheet sSpritePalettes sAnim_Frame1_Unused sAnim_Frame1 sAnim_Frame2 sAnim_Frame3 sAnim_Frame4 sAnim_Frame5 sAnim_Frame6 sAnim_Frame7 sAnim_MapIndicatorCursor_Rectangle sAnim_MapIndicatorCursor_Square sAnims_TwoFrame sAnims_Medal sAnims_MapIndicatorCursor sAffineAnim_Unused sAffineAnims_Unused sSpriteTemplates_Cursors sSpriteTemplate_Medal sSpriteTemplate_PlayerHead sPassAreaDescriptions sMapLandmarks

/// `struct FrontierPassData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontierPassData {
    pub callback: Option<fn()>,
    pub state: u16,
    pub battlePoints: u16,
    pub cursorX: i16,
    pub cursorY: i16,
    pub cursorArea: u8,
    pub previousCursorArea: u8,
    bits_14: u8,
    pub facilitySymbols: CArray<u8, 7>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FrontierPassData {}

impl FrontierPassData {
    #[inline(always)]
    pub fn hasBattleRecord(&self) -> u8 {
        ((self.bits_14 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_hasBattleRecord(&mut self, v: u8) {
        self.bits_14 = (self.bits_14 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn areaToShow(&self) -> u8 {
        ((self.bits_14 as u32 >> 1) & 0x7) as u8
    }
    #[inline(always)]
    pub fn set_areaToShow(&mut self, v: u8) {
        self.bits_14 = (self.bits_14 & !(0x7 << 1)) | ((v & 0x7) << 1);
    }
    #[inline(always)]
    pub fn trainerStars(&self) -> u8 {
        ((self.bits_14 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_trainerStars(&mut self, v: u8) {
        self.bits_14 = (self.bits_14 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for FrontierPassData {}

unsafe impl Sync for FrontierPassData {}

/// `struct FrontierPassGfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontierPassGfx {
    pub cursorSprite: crate::global::Link<Sprite>,
    pub symbolSprites: CArray<crate::global::Link<Sprite>, 7>,
    pub mapAndCardZoomTilemap: crate::global::Link<u8>,
    pub mapAndCardTilemap: crate::global::Link<u8>,
    pub battleRecordTilemap: crate::global::Link<u8>,
    pub zooming: u8,
    pub scaleX: i16,
    pub scaleY: i16,
    pub tilemapBuff1: CArray<u8, 4096>,
    pub tilemapBuff2: CArray<u8, 4096>,
    pub tilemapBuff3: CArray<u8, 1024>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FrontierPassGfx {}

unsafe impl Sync for FrontierPassGfx {}

/// `struct FrontierMapData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontierMapData {
    pub callback: Option<fn()>,
    pub cursorSprite: crate::global::Link<Sprite>,
    pub playerHeadSprite: crate::global::Link<Sprite>,
    pub mapIndicatorSprite: crate::global::Link<Sprite>,
    pub cursorPos: u8,
    pub unused: u8,
    pub tilemapBuff0: CArray<u8, 4096>,
    pub tilemapBuff1: CArray<u8, 4096>,
    pub tilemapBuff2: CArray<u8, 4096>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FrontierMapData {}

unsafe impl Sync for FrontierMapData {}

/// `struct FrontierPassSaved`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontierPassSaved {
    pub callback: Option<fn()>,
    pub cursorX: i16,
    pub cursorY: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FrontierPassSaved {}

unsafe impl Sync for FrontierPassSaved {}

/// `__typeof__(sMapLandmarks[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sMapLandmarks_0_t {
    pub name: crate::global::Link<u8>,
    pub description: crate::global::Link<u8>,
    pub x: i16,
    pub y: i16,
    pub animNum: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sMapLandmarks_0_t {}

unsafe impl Sync for sMapLandmarks_0_t {}

/// `__typeof__(sPassAreasLayout[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sPassAreasLayout_0_t {
    pub yStart: i16,
    pub yEnd: i16,
    pub xStart: i16,
    pub xEnd: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPassAreasLayout_0_t {}

unsafe impl Sync for sPassAreasLayout_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<FrontierPassData>() == 24);
    assert!(offset_of!(FrontierPassData, callback) == 0);
    assert!(offset_of!(FrontierPassData, state) == 4);
    assert!(offset_of!(FrontierPassData, battlePoints) == 6);
    assert!(offset_of!(FrontierPassData, cursorX) == 8);
    assert!(offset_of!(FrontierPassData, cursorY) == 10);
    assert!(offset_of!(FrontierPassData, cursorArea) == 12);
    assert!(offset_of!(FrontierPassData, previousCursorArea) == 13);
    assert!(offset_of!(FrontierPassData, bits_14) == 14);
    assert!(offset_of!(FrontierPassData, facilitySymbols) == 15);
    assert!(size_of::<FrontierPassGfx>() == 9268);
    assert!(offset_of!(FrontierPassGfx, cursorSprite) == 0);
    assert!(offset_of!(FrontierPassGfx, symbolSprites) == 4);
    assert!(offset_of!(FrontierPassGfx, mapAndCardZoomTilemap) == 32);
    assert!(offset_of!(FrontierPassGfx, mapAndCardTilemap) == 36);
    assert!(offset_of!(FrontierPassGfx, battleRecordTilemap) == 40);
    assert!(offset_of!(FrontierPassGfx, zooming) == 44);
    assert!(offset_of!(FrontierPassGfx, scaleX) == 46);
    assert!(offset_of!(FrontierPassGfx, scaleY) == 48);
    assert!(offset_of!(FrontierPassGfx, tilemapBuff1) == 50);
    assert!(offset_of!(FrontierPassGfx, tilemapBuff2) == 4146);
    assert!(offset_of!(FrontierPassGfx, tilemapBuff3) == 8242);
    assert!(size_of::<FrontierMapData>() == 12308);
    assert!(offset_of!(FrontierMapData, callback) == 0);
    assert!(offset_of!(FrontierMapData, cursorSprite) == 4);
    assert!(offset_of!(FrontierMapData, playerHeadSprite) == 8);
    assert!(offset_of!(FrontierMapData, mapIndicatorSprite) == 12);
    assert!(offset_of!(FrontierMapData, cursorPos) == 16);
    assert!(offset_of!(FrontierMapData, unused) == 17);
    assert!(offset_of!(FrontierMapData, tilemapBuff0) == 18);
    assert!(offset_of!(FrontierMapData, tilemapBuff1) == 4114);
    assert!(offset_of!(FrontierMapData, tilemapBuff2) == 8210);
    assert!(size_of::<FrontierPassSaved>() == 8);
    assert!(offset_of!(FrontierPassSaved, callback) == 0);
    assert!(offset_of!(FrontierPassSaved, cursorX) == 4);
    assert!(offset_of!(FrontierPassSaved, cursorY) == 6);
    assert!(size_of::<sMapLandmarks_0_t>() == 16);
    assert!(offset_of!(sMapLandmarks_0_t, name) == 0);
    assert!(offset_of!(sMapLandmarks_0_t, description) == 4);
    assert!(offset_of!(sMapLandmarks_0_t, x) == 8);
    assert!(offset_of!(sMapLandmarks_0_t, y) == 10);
    assert!(offset_of!(sMapLandmarks_0_t, animNum) == 12);
    assert!(size_of::<sPassAreasLayout_0_t>() == 8);
    assert!(offset_of!(sPassAreasLayout_0_t, yStart) == 0);
    assert!(offset_of!(sPassAreasLayout_0_t, yEnd) == 2);
    assert!(offset_of!(sPassAreasLayout_0_t, xStart) == 4);
    assert!(offset_of!(sPassAreasLayout_0_t, xEnd) == 6);
};

const CURSOR_AREA_CANCEL: u8 = 4;
const CURSOR_AREA_CARD: u8 = 2;
const CURSOR_AREA_COUNT: i32 = 14;
const CURSOR_AREA_MAP: u8 = 1;
const CURSOR_AREA_NOTHING: u8 = 0;
const CURSOR_AREA_RECORD: u8 = 3;
const CURSOR_AREA_SYMBOL_TOWER: i32 = 7;
const ERR_ALLOC_FAILED: u32 = 2;
const ERR_ALREADY_DONE: u32 = 1;
const MAP_WINDOW_COUNT: u8 = 3;
const MAP_WINDOW_DESCRIPTION: u8 = 2;
const MAP_WINDOW_NAME: u8 = 1;
const NUM_BG_PAL_SLOTS: i32 = 13;
const SUCCESS: u32 = 0;
const TAG_CURSOR: u16 = 0;
const TAG_HEAD_MALE: u16 = 4;
const TAG_MAP_INDICATOR: u16 = 1;
const TAG_MEDAL_SILVER: u16 = 2;
const WINDOW_BATTLE_POINTS: u8 = 2;
const WINDOW_BATTLE_RECORD: u8 = 1;
const WINDOW_COUNT: u8 = 5;
const WINDOW_DESCRIPTION: u8 = 3;
const WINDOW_EARNED_SYMBOLS: u8 = 0;

static sBattleRecord_Tilemap: Table<CArray<u32, 14>> =
    Table((&raw const crate::data::frontier_pass::sBattleRecord_Tilemap).cast());
static sBgAffineCoords: Table<CArray<CArray<i16, 2>, 2>> =
    Table((&raw const crate::data::frontier_pass::sBgAffineCoords).cast());
static sCursorSpriteSheets: Table<CArray<CompressedSpriteSheet, 3>> =
    Table((&raw const crate::data::frontier_pass::sCursorSpriteSheets).cast());
static sHeadsSpriteSheet: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::frontier_pass::sHeadsSpriteSheet).cast());
static sMapAndCard_ZoomedOut_Tilemap: Table<CArray<u32, 142>> =
    Table((&raw const crate::data::frontier_pass::sMapAndCard_ZoomedOut_Tilemap).cast());
static sMapAndCard_Zooming_Tilemap: Table<CArray<u32, 58>> =
    Table((&raw const crate::data::frontier_pass::sMapAndCard_Zooming_Tilemap).cast());
static sMapBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::frontier_pass::sMapBgTemplates).cast());
static sMapLandmarks: Table<CArray<sMapLandmarks_0_t, 7>> =
    Table((&raw const crate::data::frontier_pass::sMapLandmarks).cast());
static sMapScreen_Gfx: Table<CArray<u32, 1019>> =
    Table((&raw const crate::data::frontier_pass::sMapScreen_Gfx).cast());
static sMapScreen_Tilemap: Table<CArray<u32, 152>> =
    Table((&raw const crate::data::frontier_pass::sMapScreen_Tilemap).cast());
static sMapWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::frontier_pass::sMapWindowTemplates).cast());
static sPassAreaDescriptions: Table<CArray<crate::global::Link<u8>, 15>> =
    Table((&raw const crate::data::frontier_pass::sPassAreaDescriptions).cast());
static sPassAreasLayout: Table<CArray<sPassAreasLayout_0_t, 13>> =
    Table((&raw const crate::data::frontier_pass::sPassAreasLayout).cast());
static sPassBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::frontier_pass::sPassBgTemplates).cast());
static sPassWindowTemplates: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::frontier_pass::sPassWindowTemplates).cast());
static sSpritePalettes: Table<CArray<SpritePalette, 7>> =
    Table((&raw const crate::data::frontier_pass::sSpritePalettes).cast());
static sSpriteTemplate_Medal: Table<SpriteTemplate> =
    Table((&raw const crate::data::frontier_pass::sSpriteTemplate_Medal).cast());
static sSpriteTemplate_PlayerHead: Table<SpriteTemplate> =
    Table((&raw const crate::data::frontier_pass::sSpriteTemplate_PlayerHead).cast());
static sSpriteTemplates_Cursors: Table<CArray<SpriteTemplate, 2>> =
    Table((&raw const crate::data::frontier_pass::sSpriteTemplates_Cursors).cast());
static sTextColors: Table<CArray<CArray<u8, 3>, 3>> =
    Table((&raw const crate::data::frontier_pass::sTextColors).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPassData: crate::global::Slot<FrontierPassData> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPassGfx: crate::global::Slot<FrontierPassGfx> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMapData: crate::global::Slot<FrontierMapData> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavedPassData: crate::global::Global<FrontierPassSaved> =
    crate::global::Global::new(zeroed());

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
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}

fn ResetGpuRegsAndBgs() {
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WIN1H, 0);
    SetGpuReg(REG_OFFSET_WIN1V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                0x100c000,
            );
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video(OAM as usize).cast(),
                0x5000100,
            );
        }
    }
}
pub fn ShowFrontierPass(callback: Option<fn()>) {
    AllocateFrontierPassData(callback);
    SetMainCallback2(Some(CB2_InitFrontierPass));
}
fn LeaveFrontierPass() {
    SetMainCallback2(crate::gl!((sPassData.r()).callback));
    FreeFrontierPassData();
}
fn AllocateFrontierPassData(callback: Option<fn()>) -> u32 {
    if !sPassData.link().is_null() {
        return ERR_ALREADY_DONE;
    }
    sPassData.alloc_zeroed(24);
    if sPassData.link().is_null() {
        return ERR_ALLOC_FAILED;
    }
    crate::gl!((sPassData.r()).callback = callback);
    let i: u8 = GetCurrentRegionMapSectionId();
    if i != MAPSEC_BATTLE_FRONTIER && i != MAPSEC_ARTISAN_CAVE {
        crate::gl!((sPassData.r()).cursorX = 176);
        crate::gl!((sPassData.r()).cursorY = 104);
    } else {
        crate::gl!((sPassData.r()).cursorX = 176);
        crate::gl!((sPassData.r()).cursorY = 48);
    }
    crate::gl!(
        (sPassData.r()).battlePoints =
            crate::gl!((crate::save_blocks::save2()).frontier.battlePoints)
    );
    crate::gl!((sPassData.r()).set_hasBattleRecord(CanCopyRecordedBattleSaveData() as u8));
    crate::gl!((sPassData.r()).set_areaToShow(CURSOR_AREA_NOTHING));
    crate::gl!((sPassData.r()).set_trainerStars(CountPlayerTrainerStars() as u8));
    for i in 0..NUM_FRONTIER_FACILITIES {
        if FlagGet(FLAG_SYS_TOWER_SILVER + i as u16 * 2) != 0 {
            crate::gl!((sPassData.r()).facilitySymbols[i] += 1);
        }
        if FlagGet(FLAG_SYS_TOWER_GOLD + i as u16 * 2) != 0 {
            crate::gl!((sPassData.r()).facilitySymbols[i] += 1);
        }
    }
    SUCCESS
}
fn FreeFrontierPassData() -> u32 {
    if sPassData.link().is_null() {
        return ERR_ALREADY_DONE;
    }
    crate::c::fill(sPassData.link().cast::<u8>(), 0, 24);
    Free(sPassData.link().cast());
    sPassData.clear();
    SUCCESS
}
fn AllocateFrontierPassGfx() -> u32 {
    if !sPassGfx.link().is_null() {
        return ERR_ALREADY_DONE;
    }
    sPassGfx.alloc_zeroed(9268);
    if sPassGfx.link().is_null() {
        return ERR_ALLOC_FAILED;
    }
    SUCCESS
}
fn FreeFrontierPassGfx() -> u32 {
    FreeAllWindowBuffers();
    if sPassGfx.link().is_null() {
        return ERR_ALREADY_DONE;
    }
    if !crate::gl!((sPassGfx.r()).battleRecordTilemap).is_null() {
        Free(crate::gl!((sPassGfx.r()).battleRecordTilemap).cast());
        crate::gl!((sPassGfx.r()).battleRecordTilemap = crate::global::Link::NULL);
    }
    if !crate::gl!((sPassGfx.r()).mapAndCardTilemap).is_null() {
        Free(crate::gl!((sPassGfx.r()).mapAndCardTilemap).cast());
        crate::gl!((sPassGfx.r()).mapAndCardTilemap = crate::global::Link::NULL);
    }
    if !crate::gl!((sPassGfx.r()).mapAndCardZoomTilemap).is_null() {
        Free(crate::gl!((sPassGfx.r()).mapAndCardZoomTilemap).cast());
        crate::gl!((sPassGfx.r()).mapAndCardZoomTilemap = crate::global::Link::NULL);
    }
    crate::c::fill(sPassGfx.link().cast::<u8>(), 0, 9268);
    Free(sPassGfx.link().cast());
    sPassGfx.clear();
    SUCCESS
}
pub(crate) fn VBlankCB_FrontierPass() {
    if crate::gl!((sPassGfx.r()).zooming) != 0 {
        SetBgAffine(
            2,
            (sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][0] as i32) << 8,
            (sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][1] as i32) << 8,
            sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][0],
            sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][1],
            crate::gl!((sPassGfx.r()).scaleX),
            crate::gl!((sPassGfx.r()).scaleY),
            0,
        );
    }
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_FrontierPass() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
}
pub(crate) fn CB2_InitFrontierPass() {
    if InitFrontierPass() != 0 {
        CreateTask(Some(Task_HandleFrontierPassInput), 0);
        SetMainCallback2(Some(CB2_FrontierPass));
    }
}
pub(crate) fn CB2_HideFrontierPass() {
    if HideFrontierPass() != 0 {
        LeaveFrontierPass();
    }
}
fn InitFrontierPass() -> u32 {
    let mut sizeOut: u32 = 0;
    match crate::gl!((sPassData.r()).state) {
        0 => {
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            SetVBlankHBlankCallbacksToNull();
            DisableInterrupts(INTR_FLAG_HBLANK);
        }
        1 => {
            ResetGpuRegsAndBgs();
        }
        2 => {
            ResetTasks();
            ResetSpriteData();
            FreeAllSpritePalettes();
            ResetPaletteFade();
            ResetTempTileDataBuffers();
        }
        3 => {
            AllocateFrontierPassGfx();
        }
        4 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(1, crate::global::Link::first(&sPassBgTemplates), 3);
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&(sPassGfx.r()).tilemapBuff1[0])).cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sPassGfx.r()).tilemapBuff2[0])).cast(),
            );
            SetBgTilemapBuffer(
                3,
                crate::global::Loan::to(crate::gl!(&(sPassGfx.r()).tilemapBuff3[0])).cast(),
            );
            SetBgAttribute(2, BG_ATTR_WRAPAROUND, 1);
        }
        5 => {
            InitWindows(crate::global::Rom::of(&sPassWindowTemplates[0]));
            DeactivateAllTextPrinters();
        }
        6 => {
            crate::gl!(
                (sPassGfx.r()).mapAndCardZoomTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sMapAndCard_Zooming_Tilemap)
                        .link()
                        .cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
            );
            crate::gl!(
                (sPassGfx.r()).mapAndCardTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sMapAndCard_ZoomedOut_Tilemap)
                        .link()
                        .cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
            );
            crate::gl!(
                (sPassGfx.r()).battleRecordTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sBattleRecord_Tilemap)
                        .link()
                        .cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
            );
            DecompressAndCopyTileDataToVram(
                1,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gFrontierPassBg_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gFrontierPassMapAndCard_Gfx,
                    )
                    .cast()
                },
                0,
                0,
                0,
            );
        }
        7 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return FALSE as u32;
            }
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
        }
        8 => {
            LoadPalette(
                {
                    crate::global::Link::<CArray<u16, 16>>::table(
                        &crate::data::graphics::gFrontierPassBg_Pal,
                    )
                    .cast()
                },
                0,
                416,
            );
            LoadPalette(
                {
                    crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u16, 16>, 0>, _>(
                            &crate::data::graphics::gFrontierPassBg_Pal,
                        ))[1 + crate::gl!((sPassData.r()).trainerStars()) as i32],
                    )
                    .cast()
                },
                16,
                32,
            );
            LoadPalette((GetTextWindowPalette(0)).cast(), 240, 32);
            DrawFrontierPassBg();
            UpdateAreaHighlight(
                crate::gl!((sPassData.r()).cursorArea),
                crate::gl!((sPassData.r()).previousCursorArea),
            );
            if crate::gl!((sPassData.r()).areaToShow()) == CURSOR_AREA_MAP
                || crate::gl!((sPassData.r()).areaToShow()) == CURSOR_AREA_CARD
            {
                crate::gl!((sPassData.r()).state = 0);
                return TRUE as u32;
            }
        }
        9 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            LoadCursorAndSymbolSprites();
            SetVBlankCallback(Some(VBlankCB_FrontierPass));
            BlendPalettes(PALETTES_ALL, 16, 0);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
        }
        10 => {
            AnimateSprites();
            BuildOamBuffer();
            if UpdatePaletteFade() != 0 {
                return FALSE as u32;
            }
            crate::gl!((sPassData.r()).state = 0);
            return TRUE as u32;
        }
        _ => {}
    }
    crate::gl!((sPassData.r()).state += 1);
    FALSE as u32
}
fn HideFrontierPass() -> u32 {
    match crate::gl!((sPassData.r()).state) {
        0 => {
            if crate::gl!((sPassData.r()).areaToShow()) != CURSOR_AREA_MAP
                && crate::gl!((sPassData.r()).areaToShow()) != CURSOR_AREA_CARD
            {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            } else {
                crate::gl!((sPassData.r()).state = 2);
                return FALSE as u32;
            }
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return FALSE as u32;
            }
        }
        2 => {
            SetGpuReg(0x0, 0);
            HideBg(0);
            HideBg(1);
            HideBg(2);
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            SetVBlankHBlankCallbacksToNull();
        }
        3 => {
            FreeCursorAndSymbolSprites();
        }
        4 => {
            ResetGpuRegsAndBgs();
            ResetTasks();
            ResetSpriteData();
            FreeAllSpritePalettes();
        }
        5 => {
            UnsetBgTilemapBuffer(0);
            UnsetBgTilemapBuffer(1);
            UnsetBgTilemapBuffer(2);
            FreeFrontierPassGfx();
            crate::gl!((sPassData.r()).state = 0);
            return TRUE as u32;
        }
        _ => {}
    }
    crate::gl!((sPassData.r()).state += 1);
    FALSE as u32
}
fn GetCursorAreaFromCoords(x: i16, y: i16) -> u8 {
    for i in 0..13u8 {
        if sPassAreasLayout[i].yStart <= y
            && sPassAreasLayout[i].yEnd >= y
            && sPassAreasLayout[i].xStart <= x
            && sPassAreasLayout[i].xEnd >= x
        {
            if i >= 6
                && crate::gl!(
                    (sPassData.r()).facilitySymbols[i as i32 - CURSOR_AREA_SYMBOL_TOWER + 1]
                ) == 0
            {
                break;
            }
            return i + 1;
        }
    }
    CURSOR_AREA_NOTHING
}
pub fn CB2_ReshowFrontierPass() {
    let mut taskId: u8 = 0;
    if InitFrontierPass() == 0 {
        return;
    }
    match crate::gl!((sPassData.r()).areaToShow()) {
        CURSOR_AREA_MAP | CURSOR_AREA_CARD => {
            taskId = CreateTask(Some(Task_PassAreaZoom), 0);
            task_set(taskId, tZoomOut, TRUE as i16);
        }
        _ => {
            crate::gl!((sPassData.r()).set_areaToShow(CURSOR_AREA_NOTHING));
            taskId = CreateTask(Some(Task_HandleFrontierPassInput), 0);
        }
    }
    SetMainCallback2(Some(CB2_FrontierPass));
}
pub(crate) fn CB2_ReturnFromRecord() {
    AllocateFrontierPassData(crate::gl!(sSavedPassData.callback));
    crate::gl!((sPassData.r()).cursorX = crate::gl!(sSavedPassData.cursorX));
    crate::gl!((sPassData.r()).cursorY = crate::gl!(sSavedPassData.cursorY));
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&sSavedPassData)).cast::<u8>(),
        0,
        8,
    );
    match CurrentBattlePyramidLocation() {
        PYRAMID_LOCATION_FLOOR => {
            PlayBGM(MUS_B_PYRAMID);
        }
        PYRAMID_LOCATION_TOP => {
            PlayBGM(MUS_B_PYRAMID_TOP);
        }
        _ => {
            Overworld_PlaySpecialMapMusic();
        }
    }
    SetMainCallback2(Some(CB2_ReshowFrontierPass));
}
pub(crate) fn CB2_ShowFrontierPassFeature() {
    if HideFrontierPass() == 0 {
        return;
    }
    match crate::gl!((sPassData.r()).areaToShow()) {
        CURSOR_AREA_MAP => {
            ShowFrontierMap(Some(CB2_ReshowFrontierPass));
        }
        CURSOR_AREA_RECORD => {
            crate::gl!(sSavedPassData.callback = crate::gl!((sPassData.r()).callback));
            crate::gl!(sSavedPassData.cursorX = crate::gl!((sPassData.r()).cursorX));
            crate::gl!(sSavedPassData.cursorY = crate::gl!((sPassData.r()).cursorY));
            FreeFrontierPassData();
            PlayRecordedBattle(Some(CB2_ReturnFromRecord));
        }
        CURSOR_AREA_CARD => {
            ShowPlayerTrainerCard(Some(CB2_ReshowFrontierPass));
        }
        _ => {}
    }
}
fn TryCallPassAreaFunction(taskId: u8, cursorArea: u8) -> u32 {
    match cursorArea {
        CURSOR_AREA_RECORD => {
            if crate::gl!((sPassData.r()).hasBattleRecord()) == 0 {
                return FALSE as u32;
            }
            crate::gl!((sPassData.r()).set_areaToShow(CURSOR_AREA_RECORD));
            DestroyTask(taskId);
            SetMainCallback2(Some(CB2_ShowFrontierPassFeature));
        }
        CURSOR_AREA_MAP | CURSOR_AREA_CARD => {
            crate::gl!((sPassData.r()).set_areaToShow(cursorArea));
            task_set_func(taskId, Some(Task_PassAreaZoom));
            task_set(taskId, tZoomOut, FALSE as i16);
        }
        _ => {
            return FALSE as u32;
        }
    }
    crate::gl!(
        (sPassData.r()).cursorX = crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x)
    );
    crate::gl!(
        (sPassData.r()).cursorY = crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y)
    );
    TRUE as u32
}
pub(crate) fn Task_HandleFrontierPassInput(taskId: u8) {
    let mut var: u8 = FALSE;
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_UP != 0
        && crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y) >= 9
    {
        crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y -= 2);
        if crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y) <= 7 {
            crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y = 2);
        }
        var = TRUE;
    }
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_DOWN != 0
        && crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y) <= 135
    {
        crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y += 2);
        if crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y) >= 137 {
            crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y = 136);
        }
        var = TRUE;
    }
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_LEFT != 0
        && crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x) >= 6
    {
        crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x -= 2);
        if crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x) <= 4 {
            crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x = 5);
        }
        var = TRUE;
    }
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_RIGHT != 0
        && crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x) <= 231
    {
        crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x += 2);
        if crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x) >= 233 {
            crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x = 232);
        }
        var = TRUE;
    }
    if var == 0 {
        if crate::gl!((sPassData.r()).cursorArea) != CURSOR_AREA_NOTHING
            && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        {
            if crate::gl!((sPassData.r()).cursorArea) <= CURSOR_AREA_RECORD {
                PlaySE(SE_SELECT);
                if TryCallPassAreaFunction(taskId, crate::gl!((sPassData.r()).cursorArea)) != 0 {
                    return;
                }
            } else if crate::gl!((sPassData.r()).cursorArea) == CURSOR_AREA_CANCEL {
                PlaySE(SE_PC_OFF);
                SetMainCallback2(Some(CB2_HideFrontierPass));
                DestroyTask(taskId);
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_PC_OFF);
            SetMainCallback2(Some(CB2_HideFrontierPass));
            DestroyTask(taskId);
        }
    } else {
        var = GetCursorAreaFromCoords(
            crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).x) - 5,
            crate::gl!((crate::gl!((sPassGfx.r()).cursorSprite).r()).y) + 5,
        );
        if crate::gl!((sPassData.r()).cursorArea) != var {
            PrintAreaDescription(var);
            crate::gl!((sPassData.r()).previousCursorArea = crate::gl!((sPassData.r()).cursorArea));
            crate::gl!((sPassData.r()).cursorArea = var);
            UpdateAreaHighlight(
                crate::gl!((sPassData.r()).cursorArea),
                crate::gl!((sPassData.r()).previousCursorArea),
            );
        }
    }
}
pub(crate) fn Task_PassAreaZoom(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match crate::gl!((sPassData.r()).state) {
        0 => {
            if *data == 0 {
                ShowHideZoomingArea(TRUE, FALSE);
                *data.at(1) = 256;
                *data.at(2) = 256;
                *data.at(3) = 0x15;
                *data.at(4) = 0x15;
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 32767);
            } else {
                *data.at(1) = (1_f32 * 256_f32) as i16;
                *data.at(2) = (1_f32 * 256_f32) as i16;
                *data.at(3) = -21;
                *data.at(4) = -21;
                SetGpuReg(REG_OFFSET_DISPCNT, 4160);
                ShowBg(0);
                ShowBg(1);
                ShowBg(2);
                LoadCursorAndSymbolSprites();
                SetVBlankCallback(Some(VBlankCB_FrontierPass));
                BlendPalettes(PALETTES_ALL, 16, 32767);
                BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 32767);
            }
            crate::gl!((sPassGfx.r()).zooming = TRUE);
            crate::gl!((sPassGfx.r()).scaleX = MathUtil_Inv16(*data.at(1)));
            crate::gl!((sPassGfx.r()).scaleY = MathUtil_Inv16(*data.at(2)));
        }
        1 => {
            UpdatePaletteFade();
            *data.at(1) += *data.at(3);
            *data.at(2) += *data.at(4);
            crate::gl!((sPassGfx.r()).scaleX = MathUtil_Inv16(*data.at(1)));
            crate::gl!((sPassGfx.r()).scaleY = MathUtil_Inv16(*data.at(2)));
            if *data == 0 {
                if *data.at(1) <= (1_f32 * 256_f32) as i16 {
                    return;
                }
            } else {
                if *data.at(1) != 256 {
                    return;
                }
            }
        }
        2 => {
            if crate::gl!((sPassGfx.r()).zooming) != 0 {
                crate::gl!((sPassGfx.r()).zooming = FALSE);
            }
            if UpdatePaletteFade() != 0 {
                return;
            }
            if *data == 0 {
                DestroyTask(taskId);
                SetMainCallback2(Some(CB2_ShowFrontierPassFeature));
            } else {
                ShowHideZoomingArea(FALSE, FALSE);
                crate::gl!((sPassData.r()).set_areaToShow(CURSOR_AREA_NOTHING));
                task_set_func(taskId, Some(Task_HandleFrontierPassInput));
            }
            SetBgAttribute(2, BG_ATTR_WRAPAROUND, 0);
            crate::gl!((sPassData.r()).state = 0);
            return;
        }
        _ => {}
    }
    crate::gl!((sPassData.r()).state += 1);
}
fn ShowAndPrintWindows() {
    let mut i: u8 = 0;
    while i < WINDOW_COUNT {
        PutWindowTilemap(i);
        FillWindowPixelBuffer(i, 0);
        i += 1;
    }
    let mut x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Rom::table(&crate::data::strings::gText_SymbolsEarned),
        96,
    );
    AddTextPrinterParameterized3(
        WINDOW_EARNED_SYMBOLS,
        FONT_NORMAL,
        x as u8,
        5,
        crate::global::Link::first(&sTextColors[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_SymbolsEarned),
    );
    x = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Rom::table(&crate::data::strings::gText_BattleRecord),
        96,
    );
    AddTextPrinterParameterized3(
        WINDOW_BATTLE_RECORD,
        FONT_NORMAL,
        x as u8,
        5,
        crate::global::Link::first(&sTextColors[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_BattleRecord),
    );
    AddTextPrinterParameterized3(
        WINDOW_BATTLE_POINTS,
        FONT_SMALL_NARROW,
        5,
        4,
        crate::global::Link::first(&sTextColors[0]),
        0,
        crate::global::Link::table(&crate::data::strings::gText_BattlePoints),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::gl!((sPassData.r()).battlePoints) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        5,
    );
    x = GetStringRightAlignXOffset(
        FONT_SMALL_NARROW as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        91,
    );
    AddTextPrinterParameterized3(
        WINDOW_BATTLE_POINTS,
        FONT_SMALL_NARROW,
        x as u8,
        16,
        crate::global::Link::first(&sTextColors[0]),
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    crate::gl!(
        (sPassData.r()).cursorArea = GetCursorAreaFromCoords(
            crate::gl!((sPassData.r()).cursorX) - 5,
            crate::gl!((sPassData.r()).cursorY) + 5,
        )
    );
    crate::gl!((sPassData.r()).previousCursorArea = CURSOR_AREA_NOTHING);
    PrintAreaDescription(crate::gl!((sPassData.r()).cursorArea));
    for i in 0..WINDOW_COUNT {
        CopyWindowToVram(i, COPYWIN_FULL);
    }
    CopyBgTilemapBufferToVram(0);
}
fn PrintAreaDescription(cursorArea: u8) {
    FillWindowPixelBuffer(WINDOW_DESCRIPTION, 0);
    if cursorArea == CURSOR_AREA_RECORD && crate::gl!((sPassData.r()).hasBattleRecord()) == 0 {
        AddTextPrinterParameterized3(
            WINDOW_DESCRIPTION,
            FONT_NORMAL,
            2,
            0,
            crate::global::Link::first(&sTextColors[1]),
            0,
            sPassAreaDescriptions[0],
        );
    } else if cursorArea != CURSOR_AREA_NOTHING {
        AddTextPrinterParameterized3(
            WINDOW_DESCRIPTION,
            FONT_NORMAL,
            2,
            0,
            crate::global::Link::first(&sTextColors[1]),
            0,
            sPassAreaDescriptions[cursorArea],
        );
    }
    CopyWindowToVram(WINDOW_DESCRIPTION, COPYWIN_FULL);
    CopyBgTilemapBufferToVram(0);
}
fn ShowHideZoomingArea(show: u8, zoomedIn: u8) {
    match crate::gl!((sPassData.r()).areaToShow()) {
        CURSOR_AREA_MAP => {
            if show != 0 {
                CopyToBgTilemapBufferRect_ChangePalette(
                    2,
                    crate::gl!((sPassGfx.r()).mapAndCardZoomTilemap)
                        .rom()
                        .cast(),
                    16,
                    3,
                    12,
                    7,
                    16,
                );
            } else {
                FillBgTilemapBufferRect(2, 0, 16, 3, 12, 7, 16);
            }
        }
        CURSOR_AREA_CARD => {
            if show != 0 {
                CopyToBgTilemapBufferRect_ChangePalette(
                    2,
                    crate::gl!((sPassGfx.r()).mapAndCardZoomTilemap)
                        .at(84)
                        .rom()
                        .cast(),
                    16,
                    10,
                    12,
                    7,
                    16,
                );
            } else {
                FillBgTilemapBufferRect(2, 0, 16, 10, 12, 7, 16);
            }
        }
        _ => {
            return;
        }
    }
    CopyBgTilemapBufferToVram(2);
    if zoomedIn != 0 {
        SetBgAffine(
            2,
            (sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][0] as i32) << 8,
            (sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][1] as i32) << 8,
            sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][0],
            sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][1],
            MathUtil_Inv16((1_f32 * 256_f32) as i16),
            MathUtil_Inv16((1_f32 * 256_f32) as i16),
            0,
        );
    } else {
        SetBgAffine(
            2,
            (sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][0] as i32) << 8,
            (sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][1] as i32) << 8,
            sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][0],
            sBgAffineCoords[crate::gl!((sPassData.r()).areaToShow()) as i32 - 1][1],
            MathUtil_Inv16(256),
            MathUtil_Inv16(256),
            0,
        );
    }
}
fn UpdateAreaHighlight(cursorArea: u8, previousCursorArea: u8) {
    match previousCursorArea {
        CURSOR_AREA_MAP => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::gl!((sPassGfx.r()).mapAndCardTilemap).rom().cast(),
                16,
                3,
                12,
                7,
                17,
            );
        }
        CURSOR_AREA_CARD => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::gl!((sPassGfx.r()).mapAndCardTilemap)
                    .at(336)
                    .rom()
                    .cast(),
                16,
                10,
                12,
                7,
                17,
            );
        }
        CURSOR_AREA_RECORD => {
            if crate::gl!((sPassData.r()).hasBattleRecord()) != 0 {
                CopyToBgTilemapBufferRect_ChangePalette(
                    1,
                    crate::gl!((sPassGfx.r()).battleRecordTilemap).rom().cast(),
                    2,
                    10,
                    12,
                    3,
                    17,
                );
            } else if cursorArea == CURSOR_AREA_NOTHING || cursorArea > CURSOR_AREA_CANCEL {
                return;
            }
        }
        CURSOR_AREA_CANCEL => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                {
                    crate::global::Rom::<u32>::table(
                        &crate::data::graphics::gFrontierPassCancelButton_Tilemap,
                    )
                    .cast()
                },
                21,
                0,
                9,
                2,
                17,
            );
        }
        _ => {
            if cursorArea == CURSOR_AREA_NOTHING || cursorArea > CURSOR_AREA_CANCEL {
                return;
            }
        }
    }
    match cursorArea {
        CURSOR_AREA_MAP => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::gl!((sPassGfx.r()).mapAndCardTilemap)
                    .at(168)
                    .rom()
                    .cast(),
                16,
                3,
                12,
                7,
                17,
            );
        }
        CURSOR_AREA_CARD => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::gl!((sPassGfx.r()).mapAndCardTilemap)
                    .at(504)
                    .rom()
                    .cast(),
                16,
                10,
                12,
                7,
                17,
            );
        }
        CURSOR_AREA_RECORD => {
            if crate::gl!((sPassData.r()).hasBattleRecord()) != 0 {
                CopyToBgTilemapBufferRect_ChangePalette(
                    1,
                    crate::gl!((sPassGfx.r()).battleRecordTilemap)
                        .at(72)
                        .rom()
                        .cast(),
                    2,
                    10,
                    12,
                    3,
                    17,
                );
            } else {
                return;
            }
        }
        CURSOR_AREA_CANCEL => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                {
                    crate::global::Rom::<u32>::table(
                        &crate::data::graphics::gFrontierPassCancelButtonHighlighted_Tilemap,
                    )
                    .cast()
                },
                21,
                0,
                9,
                2,
                17,
            );
        }
        _ => {
            if previousCursorArea == CURSOR_AREA_NOTHING || previousCursorArea > CURSOR_AREA_CANCEL
            {
                return;
            }
        }
    }
    CopyBgTilemapBufferToVram(1);
}
fn DrawFrontierPassBg() {
    CopyToBgTilemapBuffer(
        1,
        {
            crate::global::Rom::<u32>::table(&crate::data::graphics::gFrontierPassBg_Tilemap).cast()
        },
        0,
        0,
    );
    UpdateAreaHighlight(
        crate::gl!((sPassData.r()).cursorArea),
        crate::gl!((sPassData.r()).previousCursorArea),
    );
    ShowHideZoomingArea(TRUE, crate::gl!((sPassData.r()).areaToShow()));
    ShowAndPrintWindows();
    CopyBgTilemapBufferToVram(1);
}
fn LoadCursorAndSymbolSprites() {
    FreeAllSpritePalettes();
    ResetAffineAnimData();
    LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes));
    LoadCompressedSpriteSheet(crate::global::Rom::of(&sCursorSpriteSheets[0]).link().r());
    LoadCompressedSpriteSheet(crate::global::Rom::of(&sCursorSpriteSheets[2]).link().r());
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&sSpriteTemplates_Cursors[0]),
        crate::gl!((sPassData.r()).cursorX),
        crate::gl!((sPassData.r()).cursorY),
        0,
    );
    crate::gl!(
        (sPassGfx.r()).cursorSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!(
        (crate::gl!((sPassGfx.r()).cursorSprite).r())
            .oam
            .set_priority(0)
    );
    for i in 0..NUM_FRONTIER_FACILITIES {
        if crate::gl!((sPassData.r()).facilitySymbols[i]) != 0 {
            let mut sprite: SpriteTemplate = *sSpriteTemplate_Medal;
            sprite.paletteTag += crate::gl!((sPassData.r()).facilitySymbols[i]) as u16 - 1;
            spriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const sprite)
                },
                sPassAreasLayout[i as i32 + CURSOR_AREA_SYMBOL_TOWER - 1].xStart + 8,
                sPassAreasLayout[i as i32 + CURSOR_AREA_SYMBOL_TOWER - 1].yStart + 6,
                i + 1,
            );
            crate::gl!(
                (sPassGfx.r()).symbolSprites[i] =
                    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            (*crate::gl!((sPassGfx.r()).symbolSprites[i]))
                .oam
                .set_priority(2);
            StartSpriteAnim(crate::gl!((sPassGfx.r()).symbolSprites[i]).r(), i);
        }
    }
}
fn FreeCursorAndSymbolSprites() {
    DestroySprite(crate::gl!((sPassGfx.r()).cursorSprite).r());
    crate::gl!((sPassGfx.r()).cursorSprite = crate::global::Link::NULL);
    for i in 0..NUM_FRONTIER_FACILITIES {
        if !crate::gl!((sPassGfx.r()).symbolSprites[i]).is_null() {
            DestroySprite(crate::gl!((sPassGfx.r()).symbolSprites[i]).r());
            crate::gl!((sPassGfx.r()).symbolSprites[i] = crate::global::Link::NULL);
        }
    }
    FreeAllSpritePalettes();
    FreeSpriteTilesByTag(TAG_MEDAL_SILVER);
    FreeSpriteTilesByTag(TAG_CURSOR);
}
pub(crate) fn SpriteCB_PlayerHead(sprite: &crate::global::Global<Sprite>) {}
fn ShowFrontierMap(callback: Option<fn()>) {
    if !sMapData.link().is_null() {
        SetMainCallback2(callback);
    }
    sMapData.alloc_zeroed(12308);
    crate::gl!((sMapData.r()).callback = callback);
    ResetTasks();
    CreateTask(Some(Task_HandleFrontierMap), 0);
    SetMainCallback2(Some(CB2_FrontierPass));
}
fn FreeFrontierMap() {
    ResetTasks();
    SetMainCallback2(crate::gl!((sMapData.r()).callback));
    crate::c::fill(sMapData.link().cast::<u8>(), 0, 12308);
    Free(sMapData.link().cast());
    sMapData.clear();
}
fn InitFrontierMap() -> u32 {
    match crate::gl!((sPassData.r()).state) {
        0 => {
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            SetVBlankHBlankCallbacksToNull();
        }
        1 => {
            ResetGpuRegsAndBgs();
        }
        2 => {
            ResetSpriteData();
            FreeAllSpritePalettes();
            ResetPaletteFade();
            ResetTempTileDataBuffers();
        }
        3 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sMapBgTemplates), 3);
            SetBgTilemapBuffer(
                0,
                crate::global::Loan::to(crate::gl!(&(sMapData.r()).tilemapBuff0[0])).cast(),
            );
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&(sMapData.r()).tilemapBuff1[0])).cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sMapData.r()).tilemapBuff2[0])).cast(),
            );
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
        }
        4 => {
            InitWindows(crate::global::Rom::of(&sMapWindowTemplates[0]));
            DeactivateAllTextPrinters();
            PrintOnFrontierMap();
            DecompressAndCopyTileDataToVram(
                1,
                crate::global::Rom::of(&*sMapScreen_Gfx).link().cast(),
                0,
                0,
                0,
            );
        }
        5 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return FALSE as u32;
            }
            LoadPalette(
                {
                    crate::global::Link::<CArray<u16, 16>>::table(
                        &crate::data::graphics::gFrontierPassBg_Pal,
                    )
                    .cast()
                },
                0,
                416,
            );
            LoadPalette((GetTextWindowPalette(0)).cast(), 240, 32);
            CopyToBgTilemapBuffer(2, crate::global::Rom::of(&*sMapScreen_Tilemap).cast(), 0, 0);
            CopyBgTilemapBufferToVram(2);
        }
        6 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            InitFrontierMapSprites();
            SetVBlankCallback(Some(VBlankCB_FrontierPass));
            BlendPalettes(PALETTES_ALL, 16, 32767);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 32767);
        }
        7 => {
            if UpdatePaletteFade() != 0 {
                return FALSE as u32;
            }
            crate::gl!((sPassData.r()).state = 0);
            return TRUE as u32;
        }
        _ => {}
    }
    crate::gl!((sPassData.r()).state += 1);
    FALSE as u32
}
fn ExitFrontierMap() -> u32 {
    match crate::gl!((sPassData.r()).state) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 32767);
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return FALSE as u32;
            }
            SetGpuReg(0x0, 0);
            HideBg(0);
            HideBg(1);
            HideBg(2);
        }
        2 => {
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            SetVBlankHBlankCallbacksToNull();
        }
        3 => {
            if !crate::gl!((sMapData.r()).cursorSprite).is_null() {
                DestroySprite(crate::gl!((sMapData.r()).cursorSprite).r());
                FreeSpriteTilesByTag(TAG_CURSOR);
            }
            if !crate::gl!((sMapData.r()).mapIndicatorSprite).is_null() {
                DestroySprite(crate::gl!((sMapData.r()).mapIndicatorSprite).r());
                FreeSpriteTilesByTag(TAG_MAP_INDICATOR);
            }
            if !crate::gl!((sMapData.r()).playerHeadSprite).is_null() {
                DestroySprite(crate::gl!((sMapData.r()).playerHeadSprite).r());
                FreeSpriteTilesByTag(TAG_HEAD_MALE);
            }
            FreeAllWindowBuffers();
        }
        4 => {
            ResetGpuRegsAndBgs();
            ResetSpriteData();
            FreeAllSpritePalettes();
        }
        5 => {
            UnsetBgTilemapBuffer(0);
            UnsetBgTilemapBuffer(1);
            UnsetBgTilemapBuffer(2);
            crate::gl!((sPassData.r()).state = 0);
            return TRUE as u32;
        }
        _ => {}
    }
    crate::gl!((sPassData.r()).state += 1);
    FALSE as u32
}
pub(crate) fn Task_HandleFrontierMap(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        match *data {
            0 => {
                if InitFrontierMap() != 0 {
                    break 'l1;
                }
                return;
            }
            1 => {
                if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                    PlaySE(SE_PC_OFF);
                    *data = 4;
                } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
                    if crate::gl!((sMapData.r()).cursorPos) >= 6 {
                        HandleFrontierMapCursorMove(0);
                    } else {
                        *data = 2;
                    }
                } else if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
                    if crate::gl!((sMapData.r()).cursorPos) == 0 {
                        HandleFrontierMapCursorMove(1);
                    } else {
                        *data = 3;
                    }
                }
                return;
            }
            2 => {
                if *data.at(1) > 3 {
                    HandleFrontierMapCursorMove(0);
                    *data.at(1) = 0;
                    *data = 1;
                } else {
                    crate::gl!((crate::gl!((sMapData.r()).cursorSprite).r()).y += 4);
                    *data.at(1) += 1;
                }
                return;
            }
            3 => {
                if *data.at(1) > 3 {
                    HandleFrontierMapCursorMove(1);
                    *data.at(1) = 0;
                    *data = 1;
                } else {
                    crate::gl!((crate::gl!((sMapData.r()).cursorSprite).r()).y -= 4);
                    *data.at(1) += 1;
                }
                return;
            }
            4 => {
                if ExitFrontierMap() != 0 {
                    break 'l1;
                }
                return;
            }
            5 => {
                DestroyTask(taskId);
                FreeFrontierMap();
                return;
            }
            _ => {}
        }
    }
    *data += 1;
}
fn MapNumToFrontierFacilityId(mapNum: u16) -> u8 {
    if (5..=8).contains(&mapNum) || (15..=17).contains(&mapNum) {
        return 1;
    } else if mapNum == 18 || mapNum == 19 || mapNum == 20 || mapNum == 21 {
        return 2;
    } else if mapNum == 22 || mapNum == 23 || mapNum == 24 {
        return 3;
    } else if mapNum == 28 || mapNum == 29 || mapNum == 30 {
        return 4;
    } else if mapNum == 31 || mapNum == 32 || mapNum == 33 {
        return 5;
    } else if mapNum == 34
        || mapNum == 35
        || mapNum == 36
        || mapNum == 37
        || mapNum == 38
        || mapNum == 39
    {
        return 6;
    } else if mapNum == 25 || mapNum == 26 || mapNum == 27 {
        return 7;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InitFrontierMapSprites() {
    let mut sprite: SpriteTemplate = zeroed();
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    FreeAllSpritePalettes();
    LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes));
    LoadCompressedSpriteSheet(crate::global::Rom::of(&sCursorSpriteSheets[0]).link().r());
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&sSpriteTemplates_Cursors[0]),
        155,
        crate::gl!((sMapData.r()).cursorPos) as i16 * 16 + 8,
        2,
    );
    crate::gl!(
        (sMapData.r()).cursorSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!(
        (crate::gl!((sMapData.r()).cursorSprite).r())
            .oam
            .set_priority(0)
    );
    crate::gl!((crate::gl!((sMapData.r()).cursorSprite).r()).set_hFlip(TRUE as u16));
    StartSpriteAnim(crate::gl!((sMapData.r()).cursorSprite).r(), 1);
    LoadCompressedSpriteSheet(crate::global::Rom::of(&sCursorSpriteSheets[1]).link().r());
    spriteId = CreateSprite(
        crate::global::Rom::of(&sSpriteTemplates_Cursors[1]),
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].x,
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].y,
        1,
    );
    crate::gl!(
        (sMapData.r()).mapIndicatorSprite =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    (*crate::gl!((sMapData.r()).mapIndicatorSprite))
        .oam
        .set_priority(0);
    StartSpriteAnim(
        crate::gl!((sMapData.r()).mapIndicatorSprite).r(),
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].animNum,
    );
    let mut id: u8 = GetCurrentRegionMapSectionId();
    if id == MAPSEC_BATTLE_FRONTIER || id == MAPSEC_ARTISAN_CAVE {
        let mapNum: i8 = crate::gl!((crate::save_blocks::save1()).location.mapNum);
        if mapNum == 4
            || mapNum == 14
                && ({
                    x = 55;
                    x
                }) != 0
        {
            x += crate::gl!((crate::save_blocks::save1()).pos.x);
            y = crate::gl!((crate::save_blocks::save1()).pos.y);
            x /= 8;
            y /= 8;
            id = 0;
        } else {
            id = MapNumToFrontierFacilityId(mapNum as u16);
            if id != 0 {
                x = sMapLandmarks[id as i32 - 1].x;
                y = sMapLandmarks[id as i32 - 1].y;
            } else {
                if crate::gl!((crate::save_blocks::save1()).escapeWarp.mapNum) == 14 {
                    x = crate::gl!((crate::save_blocks::save1()).escapeWarp.x) + 55;
                } else {
                    x = crate::gl!((crate::save_blocks::save1()).escapeWarp.x);
                }
                y = crate::gl!((crate::save_blocks::save1()).escapeWarp.y);
                x /= 8;
                y /= 8;
            }
        }
        LoadCompressedSpriteSheet(crate::global::Rom::first(&sHeadsSpriteSheet).link().r());
        sprite = *sSpriteTemplate_PlayerHead;
        sprite.paletteTag =
            crate::gl!((crate::save_blocks::save2()).playerGender) as u16 + TAG_HEAD_MALE;
        if id != 0 {
            spriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const sprite)
                },
                x,
                y,
                0,
            );
        } else {
            x *= 8;
            y *= 8;
            spriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const sprite)
                },
                x + 20,
                y + 36,
                0,
            );
        }
        crate::gl!(
            (sMapData.r()).playerHeadSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!((sMapData.r()).playerHeadSprite))
            .oam
            .set_priority(0);
        if crate::gl!((crate::save_blocks::save2()).playerGender) != MALE {
            StartSpriteAnim(crate::gl!((sMapData.r()).playerHeadSprite).r(), 1);
        }
    }
}
fn PrintOnFrontierMap() {
    for i in 0..MAP_WINDOW_COUNT {
        PutWindowTilemap(i);
        FillWindowPixelBuffer(i, 0);
    }
    let mut i: u8 = 0;
    while i < NUM_FRONTIER_FACILITIES {
        if i == crate::gl!((sMapData.r()).cursorPos) {
            AddTextPrinterParameterized3(
                MAP_WINDOW_NAME,
                FONT_NARROW,
                4,
                i * 16 + 1,
                crate::global::Link::first(&sTextColors[2]),
                0,
                sMapLandmarks[i].name,
            );
        } else {
            AddTextPrinterParameterized3(
                MAP_WINDOW_NAME,
                FONT_NARROW,
                4,
                i * 16 + 1,
                crate::global::Link::first(&sTextColors[1]),
                0,
                sMapLandmarks[i].name,
            );
        }
        i += 1;
    }
    AddTextPrinterParameterized3(
        MAP_WINDOW_DESCRIPTION,
        FONT_NORMAL,
        4,
        0,
        crate::global::Link::first(&sTextColors[0]),
        0,
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].description,
    );
    for i in 0..MAP_WINDOW_COUNT {
        CopyWindowToVram(i, COPYWIN_FULL);
    }
    CopyBgTilemapBufferToVram(0);
}
fn HandleFrontierMapCursorMove(direction: u8) {
    let mut oldCursorPos: u8 = 0;
    if direction != 0 {
        oldCursorPos = crate::gl!((sMapData.r()).cursorPos);
        crate::gl!((sMapData.r()).cursorPos = ((oldCursorPos as i32 + 6) % 7) as u8);
    } else {
        oldCursorPos = crate::gl!((sMapData.r()).cursorPos);
        crate::gl!((sMapData.r()).cursorPos = ((oldCursorPos as i32 + 1) % 7) as u8);
    }
    AddTextPrinterParameterized3(
        MAP_WINDOW_NAME,
        FONT_NARROW,
        4,
        oldCursorPos * 16 + 1,
        crate::global::Link::first(&sTextColors[1]),
        0,
        sMapLandmarks[oldCursorPos].name,
    );
    AddTextPrinterParameterized3(
        MAP_WINDOW_NAME,
        FONT_NARROW,
        4,
        crate::gl!((sMapData.r()).cursorPos) * 16 + 1,
        crate::global::Link::first(&sTextColors[2]),
        0,
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].name,
    );
    crate::gl!(
        (crate::gl!((sMapData.r()).cursorSprite).r()).y =
            crate::gl!((sMapData.r()).cursorPos) as i16 * 16 + 8
    );
    StartSpriteAnim(
        crate::gl!((sMapData.r()).mapIndicatorSprite).r(),
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].animNum,
    );
    (*crate::gl!((sMapData.r()).mapIndicatorSprite)).x =
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].x;
    (*crate::gl!((sMapData.r()).mapIndicatorSprite)).y =
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].y;
    FillWindowPixelBuffer(MAP_WINDOW_DESCRIPTION, 0);
    AddTextPrinterParameterized3(
        MAP_WINDOW_DESCRIPTION,
        FONT_NORMAL,
        4,
        0,
        crate::global::Link::first(&sTextColors[0]),
        0,
        sMapLandmarks[crate::gl!((sMapData.r()).cursorPos)].description,
    );
    for i in 0..MAP_WINDOW_COUNT {
        CopyWindowToVram(i, COPYWIN_FULL);
    }
    CopyBgTilemapBufferToVram(0);
    PlaySE(SE_DEX_SCROLL);
}
