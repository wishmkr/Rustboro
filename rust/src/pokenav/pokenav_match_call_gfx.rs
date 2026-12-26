//! Translated from `src/pokenav_match_call_gfx.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0,
    IsDma3ManagerBusyWithBgCopy, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dma3_manager::CheckForSpaceForDma3Request;
use crate::match_call::{DrawMatchCallTextBoxBorder, LoadMatchCallWindowGfx};
use crate::menu::{
    BgDmaFill, DecompressAndCopyTileDataToVram, FreeTempTileDataBuffersIfPossible,
    GetPlayerTextSpeedDelay,
};
use crate::overworld::GetGameStat;
use crate::palette::{LoadPalette, gPaletteFade};
use crate::pokenav::{AllocSubstruct, FreePokenavSubstruct, IsLoopedTaskActive};
use crate::pokenav_list::{
    CreatePokenavList, DestroyPokenavList, IsCreatePokenavListTaskActive,
    PokenavList_DrawCurrentItemIcon, PokenavList_EraseListForCheckPage,
    PokenavList_GetSelectedIndex, PokenavList_GetTopIndex, PokenavList_IsMoveWindowTaskActive,
    PokenavList_IsTaskActive, PokenavList_MoveCursorDown, PokenavList_MoveCursorUp,
    PokenavList_PageDown, PokenavList_PageUp, PokenavList_ReshowListFromCheckPage,
    PokenavList_ToggleVerticalArrows, PrintCheckPageInfo,
};
use crate::pokenav_main_menu::{
    AreLeftHeaderSpritesMoving, CopyPaletteIntoBufferUnfaded, FadeToBlackExceptPrimary,
    GetSpinningPokenavSprite, HideSpinningPokenavSprite, InitBgTemplates, IsPaletteFadeActive,
    LoadLeftHeaderGfxForIndex, MainMenuLoopedTaskIsBusy, Pokenav_AllocAndLoadPalettes,
    PokenavCopyPalette, PokenavFadeScreen, PrintHelpBarText, SetLeftHeaderSpritesInvisibility,
    ShowLeftHeaderGfx, SlideMenuHeaderDown, WaitForHelpBar,
};
use crate::pokenav_match_call_list::{
    BufferMatchCallNameAndDesc, GetIndexDeltaOfNextCheckPageDown, GetIndexDeltaOfNextCheckPageUp,
    GetMatchCallList, GetMatchCallMapSec, GetMatchCallMessageText, GetMatchCallOptionCursorPos,
    GetMatchCallOptionId, GetMatchCallTrainerPic, GetNumberRegistered, IsMatchCallListInitFinished,
    ShouldDrawRematchPokeballIcon,
};
use crate::region_map::GetMapName;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{AllocSpritePalette, FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_set};
use crate::text::{IsTextPrinterActive, RunTextPrinters};
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, GetWindowAttribute, PutWindowTilemap, RemoveWindow,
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
/// `DecompressPicFromTable` with this module's view of its types.
#[inline]
fn DecompressPicFromTable(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) {
    crate::decompress::DecompressPicFromTable(crate::global::View::of_cell(a0).cast(), a1, a2);
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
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
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `RequestDma3Copy` with this module's view of its types.
#[inline]
fn RequestDma3Copy(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
    a2: u16,
    a3: u8,
) -> i16 {
    crate::dma3_manager::RequestDma3Copy(a0.rom(), a1, a2, a3)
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
const tActive: usize = 15;
// Data tables (translate with cdata.py): sMatchCallUI_Pal sMatchCallUI_Gfx sMatchCallUI_Tilemap sOptionsCursor_Pal sOptionsCursor_Gfx sCallWindow_Pal sListWindow_Pal sPokeball_Pal sPokeball_Gfx sMatchCallBgTemplates sMatchCallLoopTaskFuncs sMatchCallLocationWindowTemplate sMatchCallInfoBoxWindowTemplate sMatchCallOptionTexts sText_CallingDots sCallMsgBoxWindowTemplate sOptionsCursorSpriteSheets sOptionsCursorSpritePalettes sOptionsCursorOamData sOptionsCursorSpriteTemplate sTrainerPicOamData sTrainerPicSpriteTemplate

/// `struct Pokenav_MatchCallGfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_MatchCallGfx {
    pub isTaskActiveCB: Option<fn() -> u32>,
    pub loopTaskId: u32,
    pub filler8: CArray<u8, 6>,
    pub skipHangUpSE: u8,
    pub newRematchRequest: u8,
    pub locWindowId: u16,
    pub infoBoxWindowId: u16,
    pub msgBoxWindowId: u16,
    pub pageDelta: i16,
    pub unused18: u8,
    pub unused19: u8,
    pub trainerPicPalOffset: u16,
    pub optionsCursorSprite: crate::global::Link<Sprite>,
    pub trainerPicSprite: crate::global::Link<Sprite>,
    pub bgTilemapBuffer1: CArray<u8, 2048>,
    pub unusedTilemapBuffer: CArray<u8, 2048>,
    pub bgTilemapBuffer2: CArray<u8, 2048>,
    pub trainerPicGfxPtr: crate::global::Link<u8>,
    pub trainerPicGfx: CArray<u8, 2048>,
    pub trainerPicPal: CArray<u8, 32>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_MatchCallGfx {}

unsafe impl Sync for Pokenav_MatchCallGfx {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Pokenav_MatchCallGfx>() == 8264);
    assert!(offset_of!(Pokenav_MatchCallGfx, isTaskActiveCB) == 0);
    assert!(offset_of!(Pokenav_MatchCallGfx, loopTaskId) == 4);
    assert!(offset_of!(Pokenav_MatchCallGfx, filler8) == 8);
    assert!(offset_of!(Pokenav_MatchCallGfx, skipHangUpSE) == 14);
    assert!(offset_of!(Pokenav_MatchCallGfx, newRematchRequest) == 15);
    assert!(offset_of!(Pokenav_MatchCallGfx, locWindowId) == 16);
    assert!(offset_of!(Pokenav_MatchCallGfx, infoBoxWindowId) == 18);
    assert!(offset_of!(Pokenav_MatchCallGfx, msgBoxWindowId) == 20);
    assert!(offset_of!(Pokenav_MatchCallGfx, pageDelta) == 22);
    assert!(offset_of!(Pokenav_MatchCallGfx, unused18) == 24);
    assert!(offset_of!(Pokenav_MatchCallGfx, unused19) == 25);
    assert!(offset_of!(Pokenav_MatchCallGfx, trainerPicPalOffset) == 26);
    assert!(offset_of!(Pokenav_MatchCallGfx, optionsCursorSprite) == 28);
    assert!(offset_of!(Pokenav_MatchCallGfx, trainerPicSprite) == 32);
    assert!(offset_of!(Pokenav_MatchCallGfx, bgTilemapBuffer1) == 36);
    assert!(offset_of!(Pokenav_MatchCallGfx, unusedTilemapBuffer) == 2084);
    assert!(offset_of!(Pokenav_MatchCallGfx, bgTilemapBuffer2) == 4132);
    assert!(offset_of!(Pokenav_MatchCallGfx, trainerPicGfxPtr) == 6180);
    assert!(offset_of!(Pokenav_MatchCallGfx, trainerPicGfx) == 6184);
    assert!(offset_of!(Pokenav_MatchCallGfx, trainerPicPal) == 8232);
};

const GFXTAG_CURSOR: u16 = 7;
const GFXTAG_TRAINER_PIC: u16 = 8;
const PALTAG_CURSOR: u16 = 12;
const PALTAG_TRAINER_PIC: u16 = 13;
const POKEBALL_ICON_BOTTOM: u16 = 20481;
const POKEBALL_ICON_EMPTY: u16 = 20482;
const POKEBALL_ICON_TOP: u16 = 20480;

static sCallMsgBoxWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sCallMsgBoxWindowTemplate).cast());
static sCallWindow_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sCallWindow_Pal).cast());
static sListWindow_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sListWindow_Pal).cast());
static sMatchCallBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallBgTemplates).cast());
static sMatchCallInfoBoxWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallInfoBoxWindowTemplate).cast());
static sMatchCallLocationWindowTemplate: Table<WindowTemplate> = Table(
    (&raw const crate::data::pokenav_match_call_gfx::sMatchCallLocationWindowTemplate).cast(),
);
static sMatchCallLoopTaskFuncs: Table<CArray<Option<fn(i32) -> u32>, 16>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallLoopTaskFuncs).cast());
static sMatchCallOptionTexts: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallOptionTexts).cast());
static sMatchCallUI_Gfx: Table<CArray<u32, 41>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallUI_Gfx).cast());
static sMatchCallUI_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallUI_Pal).cast());
static sMatchCallUI_Tilemap: Table<CArray<u32, 49>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sMatchCallUI_Tilemap).cast());
static sOptionsCursorSpritePalettes: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sOptionsCursorSpritePalettes).cast());
static sOptionsCursorSpriteSheets: Table<CArray<CompressedSpriteSheet, 1>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sOptionsCursorSpriteSheets).cast());
static sOptionsCursorSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sOptionsCursorSpriteTemplate).cast());
static sPokeball_Gfx: Table<CArray<u32, 11>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sPokeball_Gfx).cast());
static sPokeball_Pal: Table<CArray<u16, 32>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sPokeball_Pal).cast());
static sText_CallingDots: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sText_CallingDots).cast());
static sTrainerPicSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_match_call_gfx::sTrainerPicSpriteTemplate).cast());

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
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub fn OpenMatchCall() -> u32 {
    let mut gfx: crate::global::Loan<'_, Pokenav_MatchCallGfx> =
        AllocSubstruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN, 8264).cast();
    if gfx.is_null() {
        return FALSE as u32;
    }
    (*gfx).unused19 = 0;
    (*gfx).loopTaskId = CreateLoopedTask(Some(LoopedTask_OpenMatchCall), 1);
    (*gfx).isTaskActiveCB = Some(GetCurrentLoopedTaskActive);
    TRUE as u32
}
pub fn CreateMatchCallLoopedTask(index: i32) {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    crate::gl!(gfx.loopTaskId = CreateLoopedTask(sMatchCallLoopTaskFuncs[index], 1));
    crate::gl!(gfx.isTaskActiveCB = Some(GetCurrentLoopedTaskActive));
}
pub fn IsMatchCallLoopedTaskActive() -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    crate::gl!(gfx.isTaskActiveCB).unwrap_or_else(|| crate::c::missing())()
}
pub fn FreeMatchCallSubstruct2() {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    FreeMatchCallSprites();
    DestroyMatchCallList();
    RemoveWindow(crate::gl!(gfx.infoBoxWindowId) as u8);
    RemoveWindow(crate::gl!(gfx.locWindowId) as u8);
    RemoveWindow(crate::gl!(gfx.msgBoxWindowId) as u8);
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN);
}
pub(crate) fn GetCurrentLoopedTaskActive() -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    IsLoopedTaskActive(crate::gl!(gfx.loopTaskId))
}
pub(crate) fn LoopedTask_OpenMatchCall(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            InitBgTemplates(crate::global::Link::first(&sMatchCallBgTemplates), 3);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            DecompressAndCopyTileDataToVram(
                2,
                crate::global::Rom::of(&*sMatchCallUI_Gfx).link().cast(),
                0,
                0,
                0,
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&gfx.bgTilemapBuffer2[0])).cast(),
            );
            CopyToBgTilemapBuffer(
                2,
                crate::global::Rom::of(&*sMatchCallUI_Tilemap).link().cast(),
                0,
                0,
            );
            CopyBgTilemapBufferToVram(2);
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sMatchCallUI_Pal), 32, 32);
            CopyBgTilemapBufferToVram(2);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            BgDmaFill(1, 0, 0, 1);
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&gfx.bgTilemapBuffer1[0])).cast(),
            );
            FillBgTilemapBufferRect_Palette0(1, 0x1000, 0, 0, 32, 20);
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sCallWindow_Pal), 16, 32);
            CopyBgTilemapBufferToVram(1);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            LoadCallWindowAndFade(gfx);
            DecompressAndCopyTileDataToVram(
                3,
                crate::global::Rom::of(&*sPokeball_Gfx).link().cast(),
                0,
                0,
                0,
            );
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sListWindow_Pal), 48, 32);
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sPokeball_Pal), 80, 32);
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() != 0 || IsMatchCallListInitFinished() == 0 {
                return LT_PAUSE;
            }
            CreateMatchCallList();
            return LT_INC_AND_PAUSE;
        }
        4 => {
            if IsCreatePokenavListTaskActive() != 0 {
                return LT_PAUSE;
            }
            DrawMatchCallLeftColumnWindows(gfx);
            return LT_INC_AND_PAUSE;
        }
        5 => {
            UpdateMatchCallInfoBox(gfx);
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        6 => {
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ShowBg(2);
            ShowBg(3);
            ShowBg(1);
            AllocMatchCallSprites();
            LoadLeftHeaderGfxForIndex(3);
            ShowLeftHeaderGfx(POKENAV_GFX_MATCH_CALL_MENU, TRUE as u32, FALSE as u32);
            PokenavFadeScreen(POKENAV_FADE_FROM_BLACK);
            return LT_INC_AND_PAUSE;
        }
        7 => {
            if IsPaletteFadeActive() != 0 || AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            SetPokeballIconsFlashing(TRUE as u32);
            return LT_FINISH;
        }
        _ => {
            return LT_FINISH;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn MatchCallListCursorDown(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => 'l2: {
            let sw1: i32 = PokenavList_MoveCursorDown();
            let matched = sw1 == 0 || sw1 == 1 || sw1 == 2;
            let mut fall = false;
            if sw1 == 0 {
                break 'l2;
            }
            if sw1 == 1 {
                PlaySE(SE_SELECT);
                return 7;
            }
            if sw1 == 2 {
                fall = true;
                PlaySE(SE_SELECT);
            }
            if fall || !matched {
                return LT_INC_AND_PAUSE;
            }
        }
        1 => {
            if PokenavList_IsMoveWindowTaskActive() != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        3 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn MatchCallListCursorUp(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => 'l2: {
            let sw1: i32 = PokenavList_MoveCursorUp();
            let matched = sw1 == 0 || sw1 == 1 || sw1 == 2;
            let mut fall = false;
            if sw1 == 0 {
                break 'l2;
            }
            if sw1 == 1 {
                PlaySE(SE_SELECT);
                return 7;
            }
            if sw1 == 2 {
                fall = true;
                PlaySE(SE_SELECT);
            }
            if fall || !matched {
                return LT_INC_AND_PAUSE;
            }
        }
        1 => {
            if PokenavList_IsMoveWindowTaskActive() != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        3 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn MatchCallListPageDown(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => 'l2: {
            let sw1: i32 = PokenavList_PageDown();
            let matched = sw1 == 0 || sw1 == 1 || sw1 == 2;
            let mut fall = false;
            if sw1 == 0 {
                break 'l2;
            }
            if sw1 == 1 {
                PlaySE(SE_SELECT);
                return 7;
            }
            if sw1 == 2 {
                fall = true;
                PlaySE(SE_SELECT);
            }
            if fall || !matched {
                return LT_INC_AND_PAUSE;
            }
        }
        1 => {
            if PokenavList_IsMoveWindowTaskActive() != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        3 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn MatchCallListPageUp(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => 'l2: {
            let sw1: i32 = PokenavList_PageUp();
            let matched = sw1 == 0 || sw1 == 1 || sw1 == 2;
            let mut fall = false;
            if sw1 == 0 {
                break 'l2;
            }
            if sw1 == 1 {
                PlaySE(SE_SELECT);
                return 7;
            }
            if sw1 == 2 {
                fall = true;
                PlaySE(SE_SELECT);
            }
            if fall || !matched {
                return LT_INC_AND_PAUSE;
            }
        }
        1 => {
            if PokenavList_IsMoveWindowTaskActive() != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintMatchCallLocation(gfx, 0);
            return LT_INC_AND_PAUSE;
        }
        3 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn SelectMatchCallEntry(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            PrintMatchCallSelectionOptions(gfx);
            PrintHelpBarText(HELPBAR_MC_CALL_MENU);
            return LT_INC_AND_PAUSE;
        }
        1 if ShowOptionsCursor(gfx) != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn MoveMatchCallOptionsCursor(state: i32) -> u32 {
    PlaySE(SE_SELECT);
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    let cursorPos: u16 = GetMatchCallOptionCursorPos();
    UpdateCursorGfxPos(gfx, cursorPos as i32);
    LT_FINISH
}
pub(crate) fn CancelMatchCallSelection(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            UpdateWindowsReturnToTrainerList(gfx);
            PrintHelpBarText(HELPBAR_MC_TRAINER_LIST);
            return LT_INC_AND_PAUSE;
        }
        1 if IsDma3ManagerBusyWithBgCopy1(gfx) != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn DoMatchCallMessage(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            PokenavList_ToggleVerticalArrows(TRUE as u32);
            DrawMsgBoxForMatchCallMsg(gfx);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy2(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintCallingDots(gfx);
            PlaySE(SE_POKENAV_CALL);
            crate::gl!(gfx.skipHangUpSE = FALSE);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if WaitForCallingDotsText(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallMessage(gfx);
            return LT_INC_AND_PAUSE;
        }
        3 if WaitForMatchCallMessageText(gfx) != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn DoTrainerCloseByMessage(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            DrawMsgBoxForCloseByMsg(gfx);
            PokenavList_ToggleVerticalArrows(TRUE as u32);
            crate::gl!(gfx.skipHangUpSE = TRUE);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy2(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintTrainerIsCloseBy(gfx);
            return LT_INC_AND_PAUSE;
        }
        2 if WaitForTrainerIsCloseByText(gfx) != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn CloseMatchCallMessage(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    let mut result: u32 = LT_INC_AND_PAUSE;
    match state {
        0 => {
            if crate::gl!(gfx.skipHangUpSE) == 0 {
                PlaySE(SE_POKENAV_HANG_UP);
            }
            PlaySE(SE_SELECT);
        }
        1 => {
            EraseCallMessageBox(gfx);
        }
        2 => {
            if WaitForCallMessageBoxErase(gfx) != 0 {
                result = LT_PAUSE;
            }
        }
        3 => {
            UpdateWindowsReturnToTrainerList(gfx);
        }
        4 => {
            if IsDma3ManagerBusyWithBgCopy1(gfx) != 0 {
                result = LT_PAUSE;
            }
            PrintHelpBarText(HELPBAR_MC_TRAINER_LIST);
        }
        5 => {
            if WaitForHelpBar() != 0 {
                result = LT_PAUSE;
            } else {
                if crate::gl!(gfx.newRematchRequest) != 0 {
                    PokenavList_DrawCurrentItemIcon();
                    result = LT_INC_AND_CONTINUE;
                } else {
                    PokenavList_ToggleVerticalArrows(FALSE as u32);
                    result = LT_FINISH;
                }
            }
        }
        6 => {
            if IsDma3ManagerBusyWithBgCopy() != 0 {
                result = LT_PAUSE;
            } else {
                PokenavList_ToggleVerticalArrows(FALSE as u32);
                result = LT_FINISH;
            }
        }
        _ => {}
    }
    result
}
pub(crate) fn ShowCheckPage(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            PokenavList_EraseListForCheckPage();
            UpdateWindowsToShowCheckPage(gfx);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if PokenavList_IsTaskActive() != 0 || IsDma3ManagerBusyWithBgCopy1(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintHelpBarText(HELPBAR_MC_CHECK_PAGE);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintCheckPageInfo(0);
            LoadCheckPageTrainerPic(gfx);
            return LT_INC_AND_PAUSE;
        }
        3 if (PokenavList_IsTaskActive() != 0
            || WaitForTrainerPic(gfx) != 0
            || WaitForHelpBar() != 0) =>
        {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn ShowCheckPageDown(state: i32) -> u32 {
    let mut topId: i32 = 0;
    let mut delta: i32 = 0;
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            topId = PokenavList_GetTopIndex() as i32;
            delta = GetIndexDeltaOfNextCheckPageDown(topId);
            if delta != 0 {
                PlaySE(SE_SELECT);
                crate::gl!(gfx.pageDelta = delta as i16);
                TrainerPicSlideOffscreen(gfx);
                return LT_INC_AND_PAUSE;
            }
        }
        1 => {
            if WaitForTrainerPic(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallLocation(gfx, crate::gl!(gfx.pageDelta) as i32);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintCheckPageInfo(crate::gl!(gfx.pageDelta));
            return LT_INC_AND_PAUSE;
        }
        3 => {
            LoadCheckPageTrainerPic(gfx);
            return LT_INC_AND_PAUSE;
        }
        4 if (PokenavList_IsTaskActive() != 0 || WaitForTrainerPic(gfx) != 0) => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn ExitCheckPage(state: i32) -> u32 {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            TrainerPicSlideOffscreen(gfx);
            PokenavList_ReshowListFromCheckPage();
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if PokenavList_IsTaskActive() != 0 || WaitForTrainerPic(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintHelpBarText(HELPBAR_MC_TRAINER_LIST);
            UpdateMatchCallInfoBox(gfx);
            return LT_INC_AND_PAUSE;
        }
        2 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn ShowCheckPageUp(state: i32) -> u32 {
    let mut topId: i32 = 0;
    let mut delta: i32 = 0;
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    match state {
        0 => {
            topId = PokenavList_GetTopIndex() as i32;
            delta = GetIndexDeltaOfNextCheckPageUp(topId);
            if delta != 0 {
                PlaySE(SE_SELECT);
                crate::gl!(gfx.pageDelta = delta as i16);
                TrainerPicSlideOffscreen(gfx);
                return LT_INC_AND_PAUSE;
            }
        }
        1 => {
            if WaitForTrainerPic(gfx) != 0 {
                return LT_PAUSE;
            }
            PrintMatchCallLocation(gfx, crate::gl!(gfx.pageDelta) as i32);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            PrintCheckPageInfo(crate::gl!(gfx.pageDelta));
            return LT_INC_AND_PAUSE;
        }
        3 => {
            LoadCheckPageTrainerPic(gfx);
            return LT_INC_AND_PAUSE;
        }
        4 if (PokenavList_IsTaskActive() != 0 || WaitForTrainerPic(gfx) != 0) => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn ExitMatchCall(state: i32) -> u32 {
    match state {
        0 => {
            PlaySE(SE_SELECT);
            SetPokeballIconsFlashing(FALSE as u32);
            PokenavFadeScreen(POKENAV_FADE_TO_BLACK);
            SlideMenuHeaderDown();
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsPaletteFadeActive() != 0 || MainMenuLoopedTaskIsBusy() != 0 {
                return LT_PAUSE;
            }
            SetLeftHeaderSpritesInvisibility();
        }
        _ => {}
    }
    LT_FINISH
}
fn CreateMatchCallList() {
    let mut template: PokenavListTemplate = zeroed();
    template.list = GetMatchCallList().cast();
    template.count = GetNumberRegistered() as u16;
    template.itemSize = 4;
    template.startIndex = 0;
    template.item_X = 13;
    template.windowWidth = 16;
    template.listTop = 1;
    template.maxShowed = 8;
    template.fillValue = 3;
    template.fontId = FONT_NARROW;
    template.bufferItemFunc = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<
            Option<fn(crate::global::Ref<PokenavMatchCallEntry>, crate::global::Link<u8>)>,
            Option<fn(crate::global::Ref<PokenavListItem>, crate::global::Link<u8>)>,
        >(Some(BufferMatchCallNameAndDesc))
    };
    template.iconDrawFunc = Some(TryDrawRematchPokeballIcon);
    CreatePokenavList(
        crate::global::Rom::of(&sMatchCallBgTemplates[2]).link().r(),
        crate::global::lend(&mut template),
        2,
    );
    CreateTask(Some(Task_FlashPokeballIcons), 7);
}
fn DestroyMatchCallList() {
    DestroyPokenavList();
    DestroyTask(FindTaskIdByFunc(Some(Task_FlashPokeballIcons)));
}
fn SetPokeballIconsFlashing(active: u32) {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_FlashPokeballIcons));
    if taskId != TASK_NONE {
        task_set(taskId, tActive, active as i16);
    }
}
pub(crate) fn Task_FlashPokeballIcons(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(15) != 0 {
        *data += 4;
        *data &= 0x7F;
        *data.at(1) = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[*data] >> 4;
        PokenavCopyPalette(
            crate::global::Link::first(&sPokeball_Pal),
            crate::global::Rom::of(&sPokeball_Pal[16]).link(),
            0x10,
            0x10,
            *data.at(1) as i32,
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[80])),
        );
        if crate::gl!(gPaletteFade.active()) == 0 {
            CpuSet(
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[80]))
                    .cast(),
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;[80]))
                    .cast(),
                0x4000008,
            );
        }
    }
}
pub(crate) fn TryDrawRematchPokeballIcon(windowId: u16, rematchId: u32, tileOffset: u32) {
    let bg: u8 = GetWindowAttribute(windowId as u8, WINDOW_BG) as u8;
    let mut tilemap: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(bg).cast();
    tilemap = tilemap.at(tileOffset * 64 + 0x1D);
    if ShouldDrawRematchPokeballIcon(rematchId as i32) != 0 {
        *tilemap = POKEBALL_ICON_TOP;
        *tilemap.at(32) = POKEBALL_ICON_BOTTOM;
    } else {
        *tilemap = POKEBALL_ICON_EMPTY;
        *tilemap.at(32) = POKEBALL_ICON_EMPTY;
    }
}
pub fn ClearRematchPokeballIcon(windowId: u16, tileOffset: u32) {
    let bg: u8 = GetWindowAttribute(windowId as u8, WINDOW_BG) as u8;
    let mut tilemap: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(bg).cast();
    tilemap = tilemap.at(tileOffset * 64 + 0x1D);
    *tilemap = POKEBALL_ICON_EMPTY;
    *tilemap.at(32) = POKEBALL_ICON_EMPTY;
}
fn DrawMatchCallLeftColumnWindows(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    crate::gl!(gfx.locWindowId = AddWindow(&*sMatchCallLocationWindowTemplate));
    crate::gl!(gfx.infoBoxWindowId = AddWindow(&*sMatchCallInfoBoxWindowTemplate));
    FillWindowPixelBuffer(crate::gl!(gfx.locWindowId) as u8, 17);
    PutWindowTilemap(crate::gl!(gfx.locWindowId) as u8);
    FillWindowPixelBuffer(crate::gl!(gfx.infoBoxWindowId) as u8, 17);
    PutWindowTilemap(crate::gl!(gfx.infoBoxWindowId) as u8);
    CopyWindowToVram(crate::gl!(gfx.locWindowId) as u8, COPYWIN_MAP);
}
fn UpdateMatchCallInfoBox(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    FillWindowPixelBuffer(crate::gl!(gfx.infoBoxWindowId) as u8, 17);
    PrintNumberRegisteredLabel(crate::gl!(gfx.infoBoxWindowId));
    PrintNumberRegistered(crate::gl!(gfx.infoBoxWindowId));
    PrintNumberOfBattlesLabel(crate::gl!(gfx.infoBoxWindowId));
    PrintNumberOfBattles(crate::gl!(gfx.infoBoxWindowId));
    CopyWindowToVram(crate::gl!(gfx.infoBoxWindowId) as u8, COPYWIN_GFX);
}
fn PrintNumberRegisteredLabel(windowId: u16) {
    PrintMatchCallInfoLabel(
        windowId,
        crate::global::Link::table(&crate::data::strings::gText_NumberRegistered),
        0,
    );
}
fn PrintNumberRegistered(windowId: u16) {
    let mut str: CArray<u8, 3> = zeroed();
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut str),
        GetNumberRegistered(),
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    PrintMatchCallInfoNumber(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        1,
    );
}
fn PrintNumberOfBattlesLabel(windowId: u16) {
    PrintMatchCallInfoLabel(
        windowId,
        crate::global::Link::table(&crate::data::strings::gText_NumberOfBattles),
        2,
    );
}
fn PrintNumberOfBattles(windowId: u16) {
    let mut str: CArray<u8, 5> = zeroed();
    let mut numTrainerBattles: i32 = GetGameStat(GAME_STAT_TRAINER_BATTLES) as i32;
    if numTrainerBattles > 99999 {
        numTrainerBattles = 99999;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut str),
        numTrainerBattles,
        STR_CONV_MODE_LEFT_ALIGN,
        5,
    );
    PrintMatchCallInfoNumber(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        3,
    );
}
fn PrintMatchCallInfoLabel(windowId: u16, str: crate::global::Link<u8>, top: i32) {
    let y: i32 = top * 16 + 1;
    AddTextPrinterParameterized(
        windowId as u8,
        FONT_NARROW,
        str,
        2,
        y as u8,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn PrintMatchCallInfoNumber(windowId: u16, str: crate::global::Link<u8>, top: i32) {
    let x: i32 = GetStringRightAlignXOffset(FONT_NARROW as i32, str, 86);
    let y: i32 = top * 16 + 1;
    AddTextPrinterParameterized(
        windowId as u8,
        FONT_NARROW,
        str,
        x as u8,
        y as u8,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn PrintMatchCallLocation(gfx: &crate::global::Global<Pokenav_MatchCallGfx>, delta: i32) {
    let mut mapName: CArray<u8, 32> = zeroed();
    let index: i32 = PokenavList_GetSelectedIndex() as i32 + delta;
    let mapSec: i32 = GetMatchCallMapSec(index) as i32;
    if mapSec != MAPSEC_NONE as i32 {
        GetMapName(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(mapName.as_mut_ptr())
            },
            mapSec as u16,
            0,
        );
    } else {
        StringCopy(
            crate::global::Loan::items(&mut mapName),
            crate::global::Link::table(&crate::data::strings::gText_Unknown),
        );
    }
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NARROW as i32,
        unsafe {
            /* SAFETY: a local, which `GetStringCenterAlignXOffset` doesn't keep. */
            crate::global::Link::new(mapName.as_mut_ptr())
        },
        88,
    );
    FillWindowPixelBuffer(crate::gl!(gfx.locWindowId) as u8, 17);
    AddTextPrinterParameterized(
        crate::gl!(gfx.locWindowId) as u8,
        FONT_NARROW,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(mapName.as_mut_ptr())
        },
        x as u8,
        1,
        0,
        None,
    );
}
fn PrintMatchCallSelectionOptions(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    FillWindowPixelBuffer(crate::gl!(gfx.infoBoxWindowId) as u8, 17);
    for i in 0..MATCH_CALL_OPTION_COUNT {
        let optionText: i32 = GetMatchCallOptionId(i as i32) as i32;
        if optionText == MATCH_CALL_OPTION_COUNT as i32 {
            break;
        }
        AddTextPrinterParameterized(
            crate::gl!(gfx.infoBoxWindowId) as u8,
            FONT_NARROW,
            sMatchCallOptionTexts[optionText],
            16,
            i as u8 * 16 + 1,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    CopyWindowToVram(crate::gl!(gfx.infoBoxWindowId) as u8, COPYWIN_GFX);
}
fn ShowOptionsCursor(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    if IsDma3ManagerBusyWithBgCopy() == 0 {
        CreateOptionsCursorSprite(gfx, GetMatchCallOptionCursorPos() as i32);
        return FALSE as u32;
    }
    TRUE as u32
}
fn UpdateWindowsReturnToTrainerList(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    CloseMatchCallSelectOptionsWindow(gfx);
    UpdateMatchCallInfoBox(gfx);
}
fn IsDma3ManagerBusyWithBgCopy1(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    IsDma3ManagerBusyWithBgCopy() as u32
}
fn UpdateWindowsToShowCheckPage(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    CloseMatchCallSelectOptionsWindow(gfx);
    FillWindowPixelBuffer(crate::gl!(gfx.infoBoxWindowId) as u8, 17);
    CopyWindowToVram(crate::gl!(gfx.infoBoxWindowId) as u8, COPYWIN_GFX);
}
fn LoadCallWindowAndFade(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    crate::gl!(gfx.msgBoxWindowId = AddWindow(&*sCallMsgBoxWindowTemplate));
    LoadMatchCallWindowGfx(crate::gl!(gfx.msgBoxWindowId) as u32, 1, 4);
    FadeToBlackExceptPrimary();
}
fn DrawMsgBoxForMatchCallMsg(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    LoadMatchCallWindowGfx(crate::gl!(gfx.msgBoxWindowId) as u32, 1, 4);
    DrawMatchCallTextBoxBorder(crate::gl!(gfx.msgBoxWindowId) as u32, 1, 4);
    FillWindowPixelBuffer(crate::gl!(gfx.msgBoxWindowId) as u8, 17);
    PutWindowTilemap(crate::gl!(gfx.msgBoxWindowId) as u8);
    CopyWindowToVram(crate::gl!(gfx.msgBoxWindowId) as u8, COPYWIN_FULL);
    let sprite: &crate::global::Global<Sprite> = GetSpinningPokenavSprite().r();
    crate::gl!(sprite.x = 24);
    crate::gl!(sprite.y = 112);
    crate::gl!(sprite.y2 = 0);
}
fn DrawMsgBoxForCloseByMsg(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    LoadUserWindowBorderGfx(crate::gl!(gfx.msgBoxWindowId) as u8, 1, 64);
    DrawTextBorderOuter(crate::gl!(gfx.msgBoxWindowId) as u8, 1, 4);
    FillWindowPixelBuffer(crate::gl!(gfx.msgBoxWindowId) as u8, 17);
    PutWindowTilemap(crate::gl!(gfx.msgBoxWindowId) as u8);
    CopyWindowToVram(crate::gl!(gfx.msgBoxWindowId) as u8, COPYWIN_FULL);
}
fn IsDma3ManagerBusyWithBgCopy2(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    IsDma3ManagerBusyWithBgCopy() as u32
}
fn PrintCallingDots(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    AddTextPrinterParameterized(
        crate::gl!(gfx.msgBoxWindowId) as u8,
        FONT_NORMAL,
        crate::global::Link::first(&sText_CallingDots),
        32,
        1,
        1,
        None,
    );
}
fn WaitForCallingDotsText(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    RunTextPrinters();
    IsTextPrinterActive(crate::gl!(gfx.msgBoxWindowId) as u8) as u32
}
fn PrintTrainerIsCloseBy(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    AddTextPrinterParameterized(
        crate::gl!(gfx.msgBoxWindowId) as u8,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_TrainerCloseBy),
        0,
        1,
        1,
        None,
    );
}
fn WaitForTrainerIsCloseByText(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    RunTextPrinters();
    IsTextPrinterActive(crate::gl!(gfx.msgBoxWindowId) as u8) as u32
}
fn PrintMatchCallMessage(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    let index: i32 = PokenavList_GetSelectedIndex() as i32;
    let str: crate::global::Loan<'_, u8> = GetMatchCallMessageText(
        index,
        crate::global::Loan::to(crate::gl!(&gfx.newRematchRequest)),
    );
    let speed: u8 = GetPlayerTextSpeedDelay();
    AddTextPrinterParameterized(
        crate::gl!(gfx.msgBoxWindowId) as u8,
        FONT_NORMAL,
        str,
        32,
        1,
        speed,
        None,
    );
}
fn WaitForMatchCallMessageText(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    if crate::gl!(gMain.heldKeys) as i32 & A_BUTTON != 0 {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_canABSpeedUpPrint(TRUE);
    } else {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_canABSpeedUpPrint(FALSE);
    }
    RunTextPrinters();
    IsTextPrinterActive(crate::gl!(gfx.msgBoxWindowId) as u8) as u32
}
fn EraseCallMessageBox(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    HideSpinningPokenavSprite();
    FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 20);
    CopyBgTilemapBufferToVram(1);
}
fn WaitForCallMessageBoxErase(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    IsDma3ManagerBusyWithBgCopy() as u32
}
fn AllocMatchCallSprites() {
    let mut spriteSheet: SpriteSheet = zeroed();
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    for i in 0..1i32 {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sOptionsCursorSpriteSheets[i])
                .link()
                .r(),
        );
    }
    Pokenav_AllocAndLoadPalettes(
        crate::global::Rom::first(&sOptionsCursorSpritePalettes)
            .link()
            .r(),
    );
    crate::gl!(gfx.optionsCursorSprite = crate::global::Link::NULL);
    spriteSheet.data = crate::global::Loan::to(crate::gl!(&gfx.trainerPicGfx[0])).cast();
    spriteSheet.size = 2048;
    spriteSheet.tag = GFXTAG_TRAINER_PIC;
    crate::gl!(
        gfx.trainerPicGfxPtr = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((OBJ_VRAM0 as usize as *mut u8).at(LoadSpriteSheet({
                /* SAFETY: a local, which `LoadSpriteSheet` doesn't keep. */
                crate::global::Link::new(&raw mut spriteSheet)
            }) as i32
                * 0x20))
        }
    );
    let paletteNum: u8 = AllocSpritePalette(PALTAG_TRAINER_PIC);
    crate::gl!(gfx.trainerPicPalOffset = 0x100 + paletteNum as u16 * 16);
    crate::gl!(gfx.trainerPicSprite = CreateTrainerPicSprite());
    (*crate::gl!(gfx.trainerPicSprite)).set_invisible(TRUE as u16);
}
fn FreeMatchCallSprites() {
    let gfx: &crate::global::Global<Pokenav_MatchCallGfx> =
        crate::global::Link::<Pokenav_MatchCallGfx>::substruct(POKENAV_SUBSTRUCT_MATCH_CALL_OPEN)
            .r();
    if !crate::gl!(gfx.optionsCursorSprite).is_null() {
        DestroySprite(crate::gl!(gfx.optionsCursorSprite).r());
    }
    if !crate::gl!(gfx.trainerPicSprite).is_null() {
        DestroySprite(crate::gl!(gfx.trainerPicSprite).r());
    }
    FreeSpriteTilesByTag(GFXTAG_TRAINER_PIC);
    FreeSpriteTilesByTag(GFXTAG_CURSOR);
    FreeSpritePaletteByTag(PALTAG_CURSOR);
    FreeSpritePaletteByTag(PALTAG_TRAINER_PIC);
}
fn CreateOptionsCursorSprite(gfx: &crate::global::Global<Pokenav_MatchCallGfx>, top: i32) {
    if crate::gl!(gfx.optionsCursorSprite).is_null() {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sOptionsCursorSpriteTemplate),
            4,
            80,
            5,
        );
        crate::gl!(
            gfx.optionsCursorSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        UpdateCursorGfxPos(gfx, top);
    }
}
fn CloseMatchCallSelectOptionsWindow(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    DestroySprite(crate::gl!(gfx.optionsCursorSprite).r());
    crate::gl!(gfx.optionsCursorSprite = crate::global::Link::NULL);
}
fn UpdateCursorGfxPos(gfx: &crate::global::Global<Pokenav_MatchCallGfx>, top: i32) {
    (*crate::gl!(gfx.optionsCursorSprite)).y2 = top as i16 * 16;
}
pub(crate) fn SpriteCB_OptionsCursor(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 3
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.x2 = (crate::gl!(sprite.x2) + 1) & 7);
    }
}
pub(crate) fn CreateTrainerPicSprite() -> crate::global::Link<Sprite> {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sTrainerPicSpriteTemplate),
        44,
        104,
        6,
    );
    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
}
fn LoadCheckPageTrainerPic(gfx: crate::global::Ref<Pokenav_MatchCallGfx>) {
    let mut cursor: u16 = 0;
    let trainerPic: i32 = GetMatchCallTrainerPic(PokenavList_GetSelectedIndex() as i32);
    if trainerPic >= 0 {
        DecompressPicFromTable(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gTrainerFrontPicTable,
                ))[trainerPic],
            )
            .link()
            .r(),
            crate::global::Loan::to(crate::gl!(&gfx.trainerPicGfx[0])).cast(),
            SPECIES_NONE as i32,
        );
        LZ77UnCompWram(
            (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                &crate::data::data_tables::gTrainerFrontPicPaletteTable,
            ))[trainerPic]
                .data,
            crate::global::Loan::to(crate::gl!(&gfx.trainerPicPal[0])).cast(),
        );
        cursor = RequestDma3Copy(
            crate::global::Loan::to(crate::gl!(&gfx.trainerPicGfx[0])).cast(),
            crate::gl!(gfx.trainerPicGfxPtr).cast(),
            2048,
            1,
        ) as u16;
        LoadPalette(
            crate::global::Loan::to(crate::gl!(&gfx.trainerPicPal[0])).cast(),
            crate::gl!(gfx.trainerPicPalOffset),
            32,
        );
        (*crate::gl!(gfx.trainerPicSprite)).data[0] = 0;
        (*crate::gl!(gfx.trainerPicSprite)).data[7] = cursor as i16;
        (*crate::gl!(gfx.trainerPicSprite)).callback = Some(SpriteCB_TrainerPicSlideOnscreen);
    }
}
fn TrainerPicSlideOffscreen(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) {
    (*crate::gl!(gfx.trainerPicSprite)).callback = Some(SpriteCB_TrainerPicSlideOffscreen);
}
fn WaitForTrainerPic(gfx: &crate::global::Global<Pokenav_MatchCallGfx>) -> u32 {
    ((*crate::gl!(gfx.trainerPicSprite)).callback
        != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))) as u32
}
pub(crate) fn SpriteCB_TrainerPicSlideOnscreen(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if CheckForSpaceForDma3Request(crate::gl!(sprite.data[7])) != -1 {
                crate::gl!(sprite.x2 = -80);
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(sprite.x2 += 8);
            if crate::gl!(sprite.x2) >= 0 {
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
            }
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_TrainerPicSlideOffscreen(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 -= 8);
    if crate::gl!(sprite.x2) <= -80 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
