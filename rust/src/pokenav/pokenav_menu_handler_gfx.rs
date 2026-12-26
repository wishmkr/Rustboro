//! Translated from `src/pokenav_menu_handler_gfx.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, IsDma3ManagerBusyWithBgCopy, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::fieldmap::gMapHeader;
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::menu::{
    AddTextPrinterParameterized3, DecompressAndCopyTileDataToVram,
    FreeTempTileDataBuffersIfPossible,
};
use crate::palette::{LoadPalette, TransferPlttBuffer};
use crate::pokenav::{
    AllocSubstruct, FreePokenavSubstruct, GetSubstructPtr, IsLoopedTaskActive,
    SetPokenavVBlankCallback, SetVBlankCallback_,
};
use crate::pokenav_main_menu::{
    AreLeftHeaderSpritesMoving, CopyPaletteIntoBufferUnfaded, HideMainOrSubMenuLeftHeader,
    InitBgTemplates, IsPaletteFadeActive, LoadLeftHeaderGfxForIndex, Pokenav_AllocAndLoadPalettes,
    PokenavCopyPalette, PokenavFadeScreen, PrintHelpBarText, ShowLeftHeaderGfx, SlideMenuHeaderUp,
    WaitForHelpBar,
};
use crate::pokenav_match_call_list::{GetMatchTableMapSectionId, IsRematchEntryRegistered};
use crate::pokenav_menu_handler::{
    GetCurrentMenuItemId, GetHelpBarTextId, GetPokenavCursorPos, GetPokenavMenuType,
};
use crate::scanline_effect::{ScanlineEffect_InitHBlankDmaTransfer, ScanlineEffect_Stop};
use crate::sound::PlaySE;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    FreeOamMatrix, FreeSpritePaletteByTag, FreeSpriteTilesByTag, GetSpriteTileStartByTag,
    IndexOfSpritePaletteTag, LoadOam, ProcessSpriteCopyRequests,
};
use crate::task::{DestroyTask, GetWordTaskArg, SetWordTaskArg};
use crate::task::{gTasks, task_set};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
}
/// `CreateLoopedTask` with this module's view of its types.
#[inline]
fn CreateLoopedTask(a0: Option<fn(i32) -> u32>, a1: u32) -> u32 {
    crate::pokenav::CreateLoopedTask(a0, a1)
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
// The C's names for task and sprite data slots.
const sSlideTime: usize = 0;
const sZoomDelay: usize = 0;
const sSlideAccel: usize = 1;
const sZoomSetAffine: usize = 1;
const sSlideSpeed: usize = 2;
const sZoomSpeed: usize = 2;
const sSlideEndX: usize = 7;
const sZoomSubspriteId: usize = 7;
// Data tables (translate with cdata.py): sPokenavBgDotsPal sPokenavBgDotsTiles sPokenavBgDotsTilemap sPokenavDeviceBgPal sPokenavDeviceBgTiles sPokenavDeviceBgTilemap sMatchCallBlueLightPal sMatchCallBlueLightTiles sPokenavMainMenuBgTemplates sMenuHandlerLoopTaskFuncs sPokenavOptionsSpriteSheets sPokenavOptionsSpritePalettes sOptionsLabelGfx_RegionMap sOptionsLabelGfx_Condition sOptionsLabelGfx_MatchCall sOptionsLabelGfx_Ribbons sOptionsLabelGfx_SwitchOff sOptionsLabelGfx_Party sOptionsLabelGfx_Search sOptionsLabelGfx_Cool sOptionsLabelGfx_Beauty sOptionsLabelGfx_Cute sOptionsLabelGfx_Smart sOptionsLabelGfx_Tough sOptionsLabelGfx_Cancel sPokenavMenuOptionLabelGfx sOptionDescWindowTemplate sPageDescriptions sOptionDescTextColors sOptionDescTextColors2 sOamData_MenuOption sAffineAnim_MenuOption_Normal sAffineAnim_MenuOption_Zoom sAffineAnims_MenuOption sMenuOptionSpriteTemplate sBlueLightOamData sMatchCallBlueLightSpriteTemplate sPokenavMainMenuScanlineEffectParams

/// `struct Pokenav_MenuGfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_MenuGfx {
    pub isTaskActiveCB: Option<fn() -> u32>,
    pub loopedTaskId: u32,
    pub optionDescWindowId: u16,
    pub bg3ScrollTaskId: u8,
    pub cursorPos: u8,
    pub numIconsBlending: u8,
    pub pokenavAlreadyOpen: u8,
    pub iconVisible: CArray<u32, 6>,
    pub blueLightSprite: crate::global::Link<Sprite>,
    pub iconSprites: CArray<CArray<crate::global::Link<Sprite>, 4>, 6>,
    pub bg1TilemapBuffer: CArray<u8, 2048>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_MenuGfx {}

unsafe impl Sync for Pokenav_MenuGfx {}

/// `__typeof__(sPokenavMenuOptionLabelGfx[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sPokenavMenuOptionLabelGfx_0_t {
    pub yStart: u16,
    pub deltaY: u16,
    pub gfx: CArray<crate::global::Link<u16>, 6>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPokenavMenuOptionLabelGfx_0_t {}

unsafe impl Sync for sPokenavMenuOptionLabelGfx_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Pokenav_MenuGfx>() == 2188);
    assert!(offset_of!(Pokenav_MenuGfx, isTaskActiveCB) == 0);
    assert!(offset_of!(Pokenav_MenuGfx, loopedTaskId) == 4);
    assert!(offset_of!(Pokenav_MenuGfx, optionDescWindowId) == 8);
    assert!(offset_of!(Pokenav_MenuGfx, bg3ScrollTaskId) == 10);
    assert!(offset_of!(Pokenav_MenuGfx, cursorPos) == 11);
    assert!(offset_of!(Pokenav_MenuGfx, numIconsBlending) == 12);
    assert!(offset_of!(Pokenav_MenuGfx, pokenavAlreadyOpen) == 13);
    assert!(offset_of!(Pokenav_MenuGfx, iconVisible) == 16);
    assert!(offset_of!(Pokenav_MenuGfx, blueLightSprite) == 40);
    assert!(offset_of!(Pokenav_MenuGfx, iconSprites) == 44);
    assert!(offset_of!(Pokenav_MenuGfx, bg1TilemapBuffer) == 140);
    assert!(size_of::<sPokenavMenuOptionLabelGfx_0_t>() == 28);
    assert!(offset_of!(sPokenavMenuOptionLabelGfx_0_t, yStart) == 0);
    assert!(offset_of!(sPokenavMenuOptionLabelGfx_0_t, deltaY) == 2);
    assert!(offset_of!(sPokenavMenuOptionLabelGfx_0_t, gfx) == 4);
};

const GFXTAG_BLUE_LIGHT: u16 = 1;
const GFXTAG_OPTIONS: u16 = 3;
const NUM_OPTION_SUBSPRITES: i32 = 4;
const OPTION_DEFAULT_X: i32 = 140;
const OPTION_EXIT_X: i32 = 256;
const OPTION_SELECTED_X: i32 = 130;
const PALTAG_BLUE_LIGHT: u16 = 3;
const PALTAG_OPTIONS_BEIGE: u16 = 7;
const PALTAG_OPTIONS_BLUE: u16 = 5;
const PALTAG_OPTIONS_DEFAULT: u16 = 4;
const PALTAG_OPTIONS_PINK: u16 = 6;
const PALTAG_OPTIONS_RED: u16 = 8;
const PALTAG_OPTIONS_START: u16 = 4;

static sMatchCallBlueLightSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::pokenav_menu_handler_gfx::sMatchCallBlueLightSpriteTemplate).cast(),
);
static sMenuHandlerLoopTaskFuncs: Table<CArray<Option<fn(i32) -> u32>, 9>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sMenuHandlerLoopTaskFuncs).cast());
static sMenuOptionSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sMenuOptionSpriteTemplate).cast());
static sOptionDescTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sOptionDescTextColors).cast());
static sOptionDescTextColors2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sOptionDescTextColors2).cast());
static sOptionDescWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sOptionDescWindowTemplate).cast());
static sPageDescriptions: Table<CArray<crate::global::Link<u8>, 14>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPageDescriptions).cast());
static sPokenavBgDotsPal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavBgDotsPal).cast());
static sPokenavBgDotsTilemap: Table<CArray<u32, 40>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavBgDotsTilemap).cast());
static sPokenavBgDotsTiles: Table<CArray<u32, 5>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavBgDotsTiles).cast());
static sPokenavDeviceBgPal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavDeviceBgPal).cast());
static sPokenavDeviceBgTilemap: Table<CArray<u32, 68>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavDeviceBgTilemap).cast());
static sPokenavDeviceBgTiles: Table<CArray<u32, 162>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavDeviceBgTiles).cast());
static sPokenavMainMenuBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavMainMenuBgTemplates).cast());
static sPokenavMainMenuScanlineEffectParams: Table<ScanlineEffectParams> = Table(
    (&raw const crate::data::pokenav_menu_handler_gfx::sPokenavMainMenuScanlineEffectParams).cast(),
);
static sPokenavMenuOptionLabelGfx: Table<CArray<sPokenavMenuOptionLabelGfx_0_t, 5>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavMenuOptionLabelGfx).cast());
static sPokenavOptionsSpritePalettes: Table<CArray<SpritePalette, 7>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavOptionsSpritePalettes).cast());
static sPokenavOptionsSpriteSheets: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::pokenav_menu_handler_gfx::sPokenavOptionsSpriteSheets).cast());

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

fn AreAnyTrainerRematchesNearby() -> u32 {
    for i in 0..REMATCH_TABLE_ENTRIES {
        if GetMatchTableMapSectionId(i) == crate::gl!(gMapHeader.regionMapSectionId)
            && IsRematchEntryRegistered(i) != 0
            && crate::gl!((crate::save_blocks::save1()).trainerRematches[i]) != 0
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub fn OpenPokenavMenuInitial() -> u32 {
    let mut gfx: crate::global::Loan<'_, Pokenav_MenuGfx> = OpenPokenavMenu();
    if gfx.is_null() {
        return FALSE as u32;
    }
    (*gfx).pokenavAlreadyOpen = FALSE;
    TRUE as u32
}
pub fn OpenPokenavMenuNotInitial() -> u32 {
    let mut gfx: crate::global::Loan<'_, Pokenav_MenuGfx> = OpenPokenavMenu();
    if gfx.is_null() {
        return FALSE as u32;
    }
    (*gfx).pokenavAlreadyOpen = TRUE;
    TRUE as u32
}
fn OpenPokenavMenu() -> crate::global::Link<Pokenav_MenuGfx> {
    let mut gfx: crate::global::Loan<'_, Pokenav_MenuGfx> =
        AllocSubstruct(POKENAV_SUBSTRUCT_MENU_GFX, 2188).cast();
    if !gfx.is_null() {
        (*gfx).numIconsBlending = 0;
        (*gfx).loopedTaskId = CreateLoopedTask(Some(LoopedTask_OpenMenu), 1);
        (*gfx).isTaskActiveCB = Some(GetCurrentLoopedTaskActive);
    }
    gfx
}
pub fn CreateMenuHandlerLoopedTask(ltIdx: i32) {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    crate::gl!(gfx.loopedTaskId = CreateLoopedTask(sMenuHandlerLoopTaskFuncs[ltIdx], 1));
    crate::gl!(gfx.isTaskActiveCB = Some(GetCurrentLoopedTaskActive));
}
pub fn IsMenuHandlerLoopedTaskActive() -> u32 {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    crate::gl!(gfx.isTaskActiveCB).unwrap_or_else(|| crate::c::missing())()
}
pub fn FreeMenuHandlerSubstruct2() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    DestroyMovingDotsBgTask();
    RemoveWindow(crate::gl!(gfx.optionDescWindowId) as u8);
    FreeAndDestroyMainMenuSprites();
    DestroyMenuOptionGlowTask();
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_MENU_GFX);
}
pub(crate) fn GetCurrentLoopedTaskActive() -> u32 {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    IsLoopedTaskActive(crate::gl!(gfx.loopedTaskId))
}
pub(crate) fn LoopedTask_OpenMenu(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    match state {
        0 => {
            InitBgTemplates(crate::global::Link::first(&sPokenavMainMenuBgTemplates), 3);
            DecompressAndCopyTileDataToVram(
                1,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokenavMessageBox_Gfx,
                    )
                    .cast()
                },
                0,
                0,
                0,
            );
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&gfx.bg1TilemapBuffer[0])).cast(),
            );
            CopyToBgTilemapBuffer(
                1,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokenavMessageBox_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            CopyBgTilemapBufferToVram(1);
            CopyPaletteIntoBufferUnfaded(
                crate::global::Link::table(&crate::data::graphics::gPokenavMessageBox_Pal),
                16,
                32,
            );
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            DecompressAndCopyTileDataToVram(
                2,
                crate::global::Rom::of(&*sPokenavDeviceBgTiles)
                    .link()
                    .cast(),
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                2,
                crate::global::Rom::of(&*sPokenavDeviceBgTilemap)
                    .link()
                    .cast(),
                0,
                0,
                1,
            );
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sPokenavDeviceBgPal), 32, 32);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            DecompressAndCopyTileDataToVram(
                3,
                crate::global::Rom::of(&*sPokenavBgDotsTiles).link().cast(),
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                3,
                crate::global::Rom::of(&*sPokenavBgDotsTilemap)
                    .link()
                    .cast(),
                0,
                0,
                1,
            );
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sPokenavBgDotsPal), 48, 32);
            if GetPokenavMenuType() == POKENAV_MENU_TYPE_CONDITION as i32
                || GetPokenavMenuType() == POKENAV_MENU_TYPE_CONDITION_SEARCH
            {
                ChangeBgDotsColorToPurple();
            }
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            AddOptionDescriptionWindow();
            CreateMovingBgDotsTask();
            return LT_INC_AND_CONTINUE;
        }
        4 => {
            LoadPokenavOptionPalettes();
            return LT_INC_AND_CONTINUE;
        }
        5 => {
            PrintCurrentOptionDescription();
            CreateMenuOptionSprites();
            CreateMatchCallBlueLightSprite();
            DrawCurrentMenuOptionLabels();
            return LT_INC_AND_PAUSE;
        }
        6 => {
            if IsDma3ManagerBusyWithBgCopy_() != 0 {
                return LT_PAUSE;
            }
            return LT_INC_AND_CONTINUE;
        }
        7 => {
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            if crate::gl!(gfx.pokenavAlreadyOpen) != 0 {
                PokenavFadeScreen(POKENAV_FADE_FROM_BLACK);
            } else {
                PlaySE(SE_POKENAV_ON);
                PokenavFadeScreen(POKENAV_FADE_FROM_BLACK_ALL);
            }
            'l2: {
                let sw1: i32 = GetPokenavMenuType();
                let matched = sw1 == POKENAV_MENU_TYPE_CONDITION_SEARCH || sw1 == 3;
                let mut fall = false;
                if sw1 == POKENAV_MENU_TYPE_CONDITION_SEARCH {
                    fall = true;
                    LoadLeftHeaderGfxForIndex(7);
                }
                if fall || sw1 == 3 {
                    LoadLeftHeaderGfxForIndex(1);
                    break 'l2;
                }
                if !matched {
                    LoadLeftHeaderGfxForIndex(0);
                    break 'l2;
                }
            }
            return LT_INC_AND_PAUSE;
        }
        8 => {
            if IsPaletteFadeActive() != 0 {
                return LT_PAUSE;
            }
            'l3: {
                let sw2: i32 = GetPokenavMenuType();
                let matched = sw2 == POKENAV_MENU_TYPE_CONDITION_SEARCH || sw2 == 3;
                let mut fall = false;
                if sw2 == POKENAV_MENU_TYPE_CONDITION_SEARCH {
                    fall = true;
                    ShowLeftHeaderGfx(7, FALSE as u32, FALSE as u32);
                }
                if fall || sw2 == 3 {
                    ShowLeftHeaderGfx(1, FALSE as u32, FALSE as u32);
                    break 'l3;
                }
                if !matched {
                    ShowLeftHeaderGfx(0, 0, 0);
                    break 'l3;
                }
            }
            StartOptionAnimations_Enter();
            SetupPokenavMenuScanlineEffects();
            return LT_INC_AND_CONTINUE;
        }
        9 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_MoveMenuCursor(state: i32) -> u32 {
    match state {
        0 => {
            SetMenuOptionGlow();
            StartOptionAnimations_CursorMoved();
            PrintCurrentOptionDescription();
            PlaySE(SE_SELECT);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if IsDma3ManagerBusyWithBgCopy_() != 0 {
                return LT_PAUSE;
            }
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_OpenConditionMenu(state: i32) -> u32 {
    match state {
        0 => {
            ResetBldCnt();
            StartOptionAnimations_Exit();
            HideMainOrSubMenuLeftHeader(POKENAV_GFX_MAIN_MENU, FALSE as u32);
            PlaySE(SE_SELECT);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            DrawCurrentMenuOptionLabels();
            LoadLeftHeaderGfxForIndex(1);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            StartOptionAnimations_Enter();
            ShowLeftHeaderGfx(1, FALSE as u32, FALSE as u32);
            CreateBgDotPurplePalTask();
            PrintCurrentOptionDescription();
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if IsTaskActive_UpdateBgDotsPalette() != 0 {
                return LT_PAUSE;
            }
            if IsDma3ManagerBusyWithBgCopy_() != 0 {
                return LT_PAUSE;
            }
            InitMenuOptionGlow();
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ReturnToMainMenu(state: i32) -> u32 {
    match state {
        0 => {
            ResetBldCnt();
            StartOptionAnimations_Exit();
            HideMainOrSubMenuLeftHeader(POKENAV_GFX_CONDITION_MENU, FALSE as u32);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            DrawCurrentMenuOptionLabels();
            LoadLeftHeaderGfxForIndex(0);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            StartOptionAnimations_Enter();
            ShowLeftHeaderGfx(0, 0, 0);
            CreateBgDotLightBluePalTask();
            PrintCurrentOptionDescription();
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if IsTaskActive_UpdateBgDotsPalette() != 0 {
                return LT_PAUSE;
            }
            if IsDma3ManagerBusyWithBgCopy_() != 0 {
                return LT_PAUSE;
            }
            InitMenuOptionGlow();
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_OpenConditionSearchMenu(state: i32) -> u32 {
    match state {
        0 => {
            ResetBldCnt();
            StartOptionAnimations_Exit();
            PlaySE(SE_SELECT);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            LoadLeftHeaderGfxForIndex(7);
            DrawCurrentMenuOptionLabels();
            return LT_INC_AND_PAUSE;
        }
        2 => {
            StartOptionAnimations_Enter();
            ShowLeftHeaderGfx(7, FALSE as u32, FALSE as u32);
            PrintCurrentOptionDescription();
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if IsTaskActive_UpdateBgDotsPalette() != 0 {
                return LT_PAUSE;
            }
            InitMenuOptionGlow();
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ReturnToConditionMenu(state: i32) -> u32 {
    match state {
        0 => {
            ResetBldCnt();
            StartOptionAnimations_Exit();
            HideMainOrSubMenuLeftHeader(POKENAV_GFX_SEARCH_MENU, FALSE as u32);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            DrawCurrentMenuOptionLabels();
            return LT_INC_AND_PAUSE;
        }
        2 => {
            StartOptionAnimations_Enter();
            PrintCurrentOptionDescription();
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if IsTaskActive_UpdateBgDotsPalette() != 0 {
                return LT_PAUSE;
            }
            InitMenuOptionGlow();
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_SelectRibbonsNoWinners(state: i32) -> u32 {
    match state {
        0 => {
            PlaySE(SE_FAILURE);
            PrintNoRibbonWinners();
            return LT_INC_AND_PAUSE;
        }
        1 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ReShowDescription(state: i32) -> u32 {
    match state {
        0 => {
            PlaySE(SE_SELECT);
            PrintCurrentOptionDescription();
            return LT_INC_AND_PAUSE;
        }
        1 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_OpenPokenavFeature(state: i32) -> u32 {
    match state {
        0 => {
            PrintHelpBarText(GetHelpBarTextId() as u32);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if WaitForHelpBar() != 0 {
                return LT_PAUSE;
            }
            SlideMenuHeaderUp();
            ResetBldCnt();
            StartOptionAnimations_Exit();
            'l2: {
                let sw1: i32 = GetPokenavMenuType();
                let matched = sw1 == POKENAV_MENU_TYPE_CONDITION_SEARCH || sw1 == 3;
                let mut fall = false;
                if sw1 == POKENAV_MENU_TYPE_CONDITION_SEARCH {
                    fall = true;
                    HideMainOrSubMenuLeftHeader(POKENAV_GFX_SEARCH_MENU, FALSE as u32);
                }
                if fall || sw1 == 3 {
                    HideMainOrSubMenuLeftHeader(POKENAV_GFX_CONDITION_MENU, FALSE as u32);
                    break 'l2;
                }
                if !matched {
                    HideMainOrSubMenuLeftHeader(POKENAV_GFX_MAIN_MENU, FALSE as u32);
                    break 'l2;
                }
            }
            PlaySE(SE_SELECT);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if AreMenuOptionSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            if AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            PokenavFadeScreen(POKENAV_FADE_TO_BLACK);
            return LT_INC_AND_PAUSE;
        }
        3 if IsPaletteFadeActive() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
fn LoadPokenavOptionPalettes() {
    for i in 0..2i32 {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sPokenavOptionsSpriteSheets[i])
                .link()
                .r(),
        );
    }
    Pokenav_AllocAndLoadPalettes(
        crate::global::Rom::first(&sPokenavOptionsSpritePalettes)
            .link()
            .r(),
    );
}
fn FreeAndDestroyMainMenuSprites() {
    FreeSpriteTilesByTag(GFXTAG_OPTIONS);
    FreeSpriteTilesByTag(GFXTAG_BLUE_LIGHT);
    FreeSpritePaletteByTag(PALTAG_OPTIONS_DEFAULT);
    FreeSpritePaletteByTag(PALTAG_OPTIONS_BLUE);
    FreeSpritePaletteByTag(PALTAG_OPTIONS_PINK);
    FreeSpritePaletteByTag(PALTAG_OPTIONS_BEIGE);
    FreeSpritePaletteByTag(PALTAG_OPTIONS_RED);
    FreeSpritePaletteByTag(PALTAG_BLUE_LIGHT);
    DestroyMenuOptionSprites();
    DestroyRematchBlueLightSprite();
}
fn CreateMenuOptionSprites() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    for i in 0..MAX_POKENAV_MENUITEMS {
        for j in 0..NUM_OPTION_SUBSPRITES {
            let spriteId: u8 = CreateSprite(
                crate::global::Rom::of(&*sMenuOptionSpriteTemplate),
                0x8c,
                20 * i as i16 + 40,
                3,
            );
            crate::gl!(
                gfx.iconSprites[i][j] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            crate::gl!(gSprites[spriteId].x2 = 32 * j as i16);
        }
    }
}
fn DestroyMenuOptionSprites() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    for i in 0..MAX_POKENAV_MENUITEMS {
        for j in 0..NUM_OPTION_SUBSPRITES {
            FreeSpriteOamMatrix(crate::gl!(gfx.iconSprites[i][j]).r());
            DestroySprite(crate::gl!(gfx.iconSprites[i][j]).r());
        }
    }
}
fn DrawCurrentMenuOptionLabels() {
    let menuType: i32 = GetPokenavMenuType();
    DrawOptionLabelGfx(
        crate::global::Link::first(&sPokenavMenuOptionLabelGfx[menuType].gfx),
        sPokenavMenuOptionLabelGfx[menuType].yStart as i32,
        sPokenavMenuOptionLabelGfx[menuType].deltaY as i32,
    );
}
fn DrawOptionLabelGfx(
    mut optionGfx: crate::global::Loan<'_, crate::global::Link<u16>>,
    mut yPos: i32,
    deltaY: i32,
) {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    let baseTile: i32 = GetSpriteTileStartByTag(GFXTAG_OPTIONS) as i32;
    for i in 0..MAX_POKENAV_MENUITEMS {
        if !(*optionGfx).is_null() {
            for j in 0..NUM_OPTION_SUBSPRITES {
                (*crate::gl!(gfx.iconSprites[i][j]))
                    .oam
                    .set_tileNum(*(*optionGfx) + baseTile as u16 + 8 * j as u16);
                (*crate::gl!(gfx.iconSprites[i][j]))
                    .oam
                    .set_paletteNum(IndexOfSpritePaletteTag(
                        *(*optionGfx).at(1) + PALTAG_OPTIONS_START,
                    ) as u16);
                (*crate::gl!(gfx.iconSprites[i][j])).set_invisible(TRUE as u16);
                (*crate::gl!(gfx.iconSprites[i][j])).y = yPos as i16;
                (*crate::gl!(gfx.iconSprites[i][j])).x = OPTION_DEFAULT_X as i16;
                (*crate::gl!(gfx.iconSprites[i][j])).x2 = 32 * j as i16;
            }
            crate::gl!(gfx.iconVisible[i] = TRUE as u32);
        } else {
            for j in 0..NUM_OPTION_SUBSPRITES {
                (*crate::gl!(gfx.iconSprites[i][j])).set_invisible(TRUE as u16);
            }
            crate::gl!(gfx.iconVisible[i] = FALSE as u32);
        }
        optionGfx = optionGfx.at(1);
        yPos += deltaY;
    }
}
fn StartOptionAnimations_Enter() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    let cursorPos: i32 = GetPokenavCursorPos();
    let mut iconCount: i32 = 0;
    let mut x: i32 = 0;
    for i in 0..MAX_POKENAV_MENUITEMS {
        if crate::gl!(gfx.iconVisible[i]) != 0 {
            if ({
                let t1 = iconCount;
                iconCount += 1;
                t1
            }) == cursorPos
            {
                x = OPTION_SELECTED_X;
                crate::gl!(gfx.cursorPos = i as u8);
            } else {
                x = OPTION_DEFAULT_X;
            }
            StartOptionSlide(
                crate::global::Loan::to(crate::gl!(&gfx.iconSprites[i][0])),
                OPTION_EXIT_X,
                x,
                12,
            );
            SetOptionInvisibility(
                crate::global::Loan::to(crate::gl!(&gfx.iconSprites[i][0])),
                FALSE as u32,
            );
        } else {
            SetOptionInvisibility(
                crate::global::Loan::to(crate::gl!(&gfx.iconSprites[i][0])),
                TRUE as u32,
            );
        }
    }
}
fn StartOptionAnimations_CursorMoved() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    let prevPos: i32 = GetPokenavCursorPos();
    let mut newPos: i32 = 0;
    for i in 0..MAX_POKENAV_MENUITEMS {
        if crate::gl!(gfx.iconVisible[i]) != 0 {
            if newPos == prevPos {
                newPos = i;
                break;
            }
            newPos += 1;
        }
    }
    StartOptionSlide(
        crate::global::Loan::to(crate::gl!(&gfx.iconSprites[crate::gl!(gfx.cursorPos)][0])),
        OPTION_SELECTED_X,
        OPTION_DEFAULT_X,
        4,
    );
    StartOptionSlide(
        crate::global::Loan::to(crate::gl!(&gfx.iconSprites[newPos][0])),
        OPTION_DEFAULT_X,
        OPTION_SELECTED_X,
        4,
    );
    crate::gl!(gfx.cursorPos = newPos as u8);
}
fn StartOptionAnimations_Exit() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    for i in 0..MAX_POKENAV_MENUITEMS {
        if crate::gl!(gfx.iconVisible[i]) != 0 {
            if crate::gl!(gfx.cursorPos) as i32 != i {
                StartOptionSlide(
                    crate::global::Loan::to(crate::gl!(&gfx.iconSprites[i][0])),
                    OPTION_DEFAULT_X,
                    OPTION_EXIT_X,
                    8,
                );
            } else {
                StartOptionZoom(crate::global::Loan::to(crate::gl!(&gfx.iconSprites[i][0])));
            }
        }
    }
}
fn AreMenuOptionSpritesMoving() -> u32 {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    for i in 0..MAX_POKENAV_MENUITEMS {
        if (*crate::gl!(gfx.iconSprites[i][0])).callback
            != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
        {
            return TRUE as u32;
        }
    }
    if crate::gl!(gfx.numIconsBlending) != 0 {
        return TRUE as u32;
    }
    FALSE as u32
}
fn StartOptionSlide(
    mut sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>,
    startX: i32,
    endX: i32,
    time: i32,
) {
    for i in 0..NUM_OPTION_SUBSPRITES {
        (*(*sprites)).x = startX as i16;
        (*(*sprites)).data[sSlideTime] = time as i16;
        (*(*sprites)).data[sSlideAccel] = div_i32(16 * (endX - startX), time) as i16;
        (*(*sprites)).data[sSlideSpeed] = 16 * startX as i16;
        (*(*sprites)).data[sSlideEndX] = endX as i16;
        (*(*sprites)).callback = Some(SpriteCB_OptionSlide);
        sprites = sprites.at(1);
    }
}
fn StartOptionZoom(mut sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>) {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    for i in 0..NUM_OPTION_SUBSPRITES {
        (*(*sprites)).oam.set_objMode(ST_OAM_OBJ_BLEND);
        (*(*sprites)).oam.set_affineMode(ST_OAM_AFFINE_DOUBLE);
        (*(*sprites)).callback = Some(SpriteCB_OptionZoom);
        (*(*sprites)).data[0] = 8;
        (*(*sprites)).data[sZoomSetAffine] = FALSE as i16;
        (*(*sprites)).data[sZoomSubspriteId] = i as i16;
        InitSpriteAffineAnim((*sprites).r());
        StartSpriteAffineAnim((*sprites).r(), 0);
        sprites = sprites.at(1);
    }
    SetGpuReg(REG_OFFSET_BLDALPHA, 16);
    let taskId: u8 = CreateTask(Some(Task_OptionBlend), 3);
    task_set(taskId, 0, 8);
    crate::gl!(gfx.numIconsBlending += 1);
}
fn SetOptionInvisibility(
    mut sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>,
    invisible: u32,
) {
    for i in 0..NUM_OPTION_SUBSPRITES {
        (*(*sprites)).set_invisible(invisible as u16);
        sprites = sprites.at(1);
    }
}
pub(crate) fn SpriteCB_OptionSlide(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sSlideTime] -= 1);
    if crate::gl!(sprite.data[sSlideTime]) != -1 {
        crate::gl!(sprite.data[sSlideSpeed] += crate::gl!(sprite.data[sSlideAccel]));
        crate::gl!(sprite.x = crate::gl!(sprite.data[sSlideSpeed]) >> 4);
    } else {
        crate::gl!(sprite.x = crate::gl!(sprite.data[sSlideEndX]));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub(crate) fn SpriteCB_OptionZoom(sprite: &crate::global::Global<Sprite>) {
    let mut temp: i32 = 0;
    let mut x: i32 = 0;
    if crate::gl!(sprite.data[sZoomDelay]) == 0 {
        if crate::gl!(sprite.data[sZoomSetAffine]) == 0 {
            StartSpriteAffineAnim(sprite, 1);
            crate::gl!(sprite.data[sZoomSetAffine] += 1);
            crate::gl!(sprite.data[sZoomSpeed] = 0x100);
            crate::gl!(sprite.x += crate::gl!(sprite.x2));
            crate::gl!(sprite.x2 = 0);
        } else {
            crate::gl!(sprite.data[sZoomSpeed] += 16);
            temp = crate::gl!(sprite.data[sZoomSpeed]) as i32;
            x = temp >> 3;
            x = (x - 32) / 2;
            match crate::gl!(sprite.data[sZoomSubspriteId]) {
                0 => {
                    crate::gl!(sprite.x2 = -(x as i16) * 3);
                }
                1 => {
                    crate::gl!(sprite.x2 = -(x as i16));
                }
                2 => {
                    crate::gl!(sprite.x2 = x as i16);
                }
                3 => {
                    crate::gl!(sprite.x2 = x as i16 * 3);
                }
                _ => {}
            }
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
                FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
                CalcCenterToCornerVec(
                    sprite,
                    crate::gl!(sprite.oam.shape()) as u8,
                    crate::gl!(sprite.oam.size()) as u8,
                    ST_OAM_AFFINE_OFF as u8,
                );
                crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
                crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_NORMAL as u32));
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
            }
        }
    } else {
        crate::gl!(sprite.data[sZoomDelay] -= 1);
    }
}
pub(crate) fn Task_OptionBlend(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data == 0 {
        match *data.at(1) {
            0 => {
                *data.at(2) = 16;
                *data.at(3) = 0;
                SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT2_ALL);
                SetGpuReg(REG_OFFSET_BLDALPHA, 16);
                *data.at(1) += 1;
            }
            1 => {
                if *data.at(4) as i32 & 1 != 0 {
                    *data.at(2) -= 3;
                    if *data.at(2) < 0 {
                        *data.at(2) = 0;
                    }
                } else {
                    *data.at(3) += 3;
                    if *data.at(3) > 16 {
                        *data.at(3) = 16;
                    }
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (*data.at(3) as u16) << 8 | *data.at(2) as u16,
                );
                *data.at(4) += 1;
                if *data.at(4) == 12 {
                    let p1 = &raw mut (*GetSubstructPtr(POKENAV_SUBSTRUCT_MENU_GFX)
                        .cast::<Pokenav_MenuGfx>())
                    .numIconsBlending;
                    unsafe {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        *p1 -= 1
                    };
                    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
                    DestroyTask(taskId);
                }
            }
            _ => {}
        }
    } else {
        *data -= 1;
    }
}
fn CreateMatchCallBlueLightSprite() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sMatchCallBlueLightSpriteTemplate),
        0x10,
        0x60,
        4,
    );
    crate::gl!(gfx.blueLightSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
    if AreAnyTrainerRematchesNearby() != 0 {
        (*crate::gl!(gfx.blueLightSprite)).callback = Some(SpriteCB_BlinkingBlueLight);
    } else {
        (*crate::gl!(gfx.blueLightSprite)).set_invisible(TRUE as u16);
    }
}
fn DestroyRematchBlueLightSprite() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    DestroySprite(crate::gl!(gfx.blueLightSprite).r());
}
pub(crate) fn SpriteCB_BlinkingBlueLight(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) > 8 {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
}
fn AddOptionDescriptionWindow() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    crate::gl!(gfx.optionDescWindowId = AddWindow(&*sOptionDescWindowTemplate));
    PutWindowTilemap(crate::gl!(gfx.optionDescWindowId) as u8);
    FillWindowPixelBuffer(crate::gl!(gfx.optionDescWindowId) as u8, 102);
    CopyWindowToVram(crate::gl!(gfx.optionDescWindowId) as u8, COPYWIN_FULL);
}
fn PrintCurrentOptionDescription() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    let menuItem: i32 = GetCurrentMenuItemId();
    let desc: crate::global::Loan<'_, u8> = sPageDescriptions[menuItem];
    let width: u32 = GetStringWidth(FONT_NORMAL, desc, -1) as u32;
    FillWindowPixelBuffer(crate::gl!(gfx.optionDescWindowId) as u8, 102);
    AddTextPrinterParameterized3(
        crate::gl!(gfx.optionDescWindowId) as u8,
        FONT_NORMAL,
        ((192 - width) / 2) as u8,
        1,
        crate::global::Link::first(&sOptionDescTextColors),
        0,
        desc,
    );
}
fn PrintNoRibbonWinners() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    let s: crate::global::Loan<'_, u8> =
        { crate::global::Link::<u8>::table(&crate::data::strings::gText_NoRibbonWinners) };
    let width: u32 = GetStringWidth(FONT_NORMAL, s, -1) as u32;
    FillWindowPixelBuffer(crate::gl!(gfx.optionDescWindowId) as u8, 102);
    AddTextPrinterParameterized3(
        crate::gl!(gfx.optionDescWindowId) as u8,
        FONT_NORMAL,
        ((192 - width) / 2) as u8,
        1,
        crate::global::Link::first(&sOptionDescTextColors2),
        0,
        s,
    );
}
pub(crate) fn IsDma3ManagerBusyWithBgCopy_() -> u32 {
    IsDma3ManagerBusyWithBgCopy() as u32
}
fn CreateMovingBgDotsTask() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    crate::gl!(gfx.bg3ScrollTaskId = CreateTask(Some(Task_MoveBgDots), 2));
}
fn DestroyMovingDotsBgTask() {
    let gfx: &crate::global::Global<Pokenav_MenuGfx> =
        crate::global::Link::<Pokenav_MenuGfx>::substruct(POKENAV_SUBSTRUCT_MENU_GFX).r();
    DestroyTask(crate::gl!(gfx.bg3ScrollTaskId));
}
pub(crate) fn Task_MoveBgDots(taskId: u8) {
    ChangeBgX(3, 0x80, BG_COORD_ADD);
}
fn CreateBgDotPurplePalTask() {
    let taskId: u8 = CreateTask(Some(Task_UpdateBgDotsPalette), 3);
    SetWordTaskArg(
        taskId,
        1,
        sPokenavBgDotsPal.as_ptr().cast_mut().at(1) as usize as u32,
    );
    SetWordTaskArg(
        taskId,
        3,
        sPokenavBgDotsPal.as_ptr().cast_mut().at(7) as usize as u32,
    );
}
fn ChangeBgDotsColorToPurple() {
    CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&*sPokenavBgDotsPal).at(7), 49, 4);
}
fn CreateBgDotLightBluePalTask() {
    let taskId: u8 = CreateTask(Some(Task_UpdateBgDotsPalette), 3);
    SetWordTaskArg(
        taskId,
        1,
        sPokenavBgDotsPal.as_ptr().cast_mut().at(7) as usize as u32,
    );
    SetWordTaskArg(
        taskId,
        3,
        sPokenavBgDotsPal.as_ptr().cast_mut().at(1) as usize as u32,
    );
}
fn IsTaskActive_UpdateBgDotsPalette() -> u32 {
    FuncIsActiveTask(Some(Task_UpdateBgDotsPalette)) as u32
}
pub(crate) fn Task_UpdateBgDotsPalette(taskId: u8) {
    let mut sp8: CArray<u16, 2> = zeroed();
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let pal1: crate::global::Loan<'_, u16> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(GetWordTaskArg(taskId, 1) as usize as *mut u16)
    };
    let pal2: crate::global::Loan<'_, u16> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(GetWordTaskArg(taskId, 3) as usize as *mut u16)
    };
    PokenavCopyPalette(
        pal1,
        pal2,
        2,
        12,
        ({
            *data += 1;
            *data
        }) as i32,
        crate::global::Loan::items(&mut sp8),
    );
    LoadPalette(crate::global::Loan::items(&mut sp8).cast(), 49, 4);
    if *data == 12 {
        DestroyTask(taskId);
    }
}
pub(crate) fn VBlankCB_PokenavMainMenu() {
    TransferPlttBuffer();
    LoadOam();
    ProcessSpriteCopyRequests();
    ScanlineEffect_InitHBlankDmaTransfer();
}
fn SetupPokenavMenuScanlineEffects() {
    SetGpuReg(REG_OFFSET_BLDCNT, 144);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
    SetGpuRegBits(REG_OFFSET_WININ, WININ_WIN0_ALL);
    SetGpuRegBits(REG_OFFSET_WINOUT, 31);
    SetGpuRegBits(REG_OFFSET_WIN0V, DISPLAY_HEIGHT);
    ScanlineEffect_Stop();
    SetMenuOptionGlow();
    ScanlineEffect_SetParams(*sPokenavMainMenuScanlineEffectParams);
    SetVBlankCallback_(Some(VBlankCB_PokenavMainMenu));
    CreateTask(Some(Task_CurrentMenuOptionGlow), 3);
}
fn DestroyMenuOptionGlowTask() {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
    ScanlineEffect_Stop();
    DestroyTask(FindTaskIdByFunc(Some(Task_CurrentMenuOptionGlow)));
    SetPokenavVBlankCallback();
}
fn ResetBldCnt() {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
}
fn InitMenuOptionGlow() {
    SetMenuOptionGlow();
    SetGpuReg(REG_OFFSET_BLDCNT, 144);
}
pub(crate) fn Task_CurrentMenuOptionGlow(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data += 1;
    if *data > 0 {
        *data = 0;
        *data.at(1) += 3;
        *data.at(1) &= 0x7F;
        SetGpuReg(
            REG_OFFSET_BLDY,
            ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[*data.at(1)] >> 5)
                as u16,
        );
    }
}
fn SetMenuOptionGlow() {
    let menuType: i32 = GetPokenavMenuType();
    let cursorPos: i32 = GetPokenavCursorPos();
    let r4: i32 = sPokenavMenuOptionLabelGfx[menuType].deltaY as i32 * cursorPos
        + sPokenavMenuOptionLabelGfx[menuType].yStart as i32
        - 8;
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0]))
                    .cast(),
                0x10000a0,
            );
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][0]))
                    .cast(),
                0x10000a0,
            );
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 29424);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][r4]))
                    .cast(),
                0x1000010,
            );
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 29424);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][r4]))
                    .cast(),
                0x1000010,
            );
        }
    }
}
pub fn ResetBldCnt_() {
    ResetBldCnt();
}
