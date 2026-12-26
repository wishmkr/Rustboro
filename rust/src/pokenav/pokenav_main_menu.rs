//! Translated from `src/pokenav_main_menu.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgY, CopyBgTilemapBufferToVram, GetBgY, IsDma3ManagerBusyWithBgCopy,
    ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::menu::{
    AddTextPrinterParameterized3, DecompressAndCopyTileDataToVram,
    FreeTempTileDataBuffersIfPossible, ResetBgPositions, ResetTempTileDataBuffers,
};
use crate::palette::{BeginNormalPaletteFade, BlendPalettes, LoadPalette, gPaletteFade};
use crate::pokenav::{AllocSubstruct, IsLoopedTaskActive};
use crate::pokenav_menu_handler_gfx::{FreeMenuHandlerSubstruct2, ResetBldCnt_};
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{
    AllocSpritePalette, FreeAllSpritePalettes, FreeSpritePaletteByTag, FreeSpriteTilesByTag,
    GetSpriteTileStartByTag, IndexOfSpritePaletteTag, ResetSpriteData,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect, FreeAllWindowBuffers,
    PutWindowTilemap,
};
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
/// `GetDecompressedDataSize` with this module's view of its types.
#[inline]
fn GetDecompressedDataSize(a0: crate::global::Loan<'_, u32>) -> u32 {
    crate::decompress::GetDecompressedDataSize(a0.rom().cast())
}
/// `InitBgFromTemplate` with this module's view of its types.
#[inline]
fn InitBgFromTemplate(a0: &crate::global::Global<BgTemplate>) {
    crate::bg::InitBgFromTemplate(crate::global::View::of_cell(a0).cast());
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
// Data tables (translate with cdata.py): sSpinningPokenav_Pal sSpinningPokenav_Gfx sBlueLightCopy gPokenavMainMenuBgTemplates sHelpBarWindowTemplate sHelpBarTexts sHelpBarTextColors sSpinningPokenavSpriteSheet sSpinningNavgearPalettes sMenuLeftHeaderSpriteSheet sMenuLeftHeaderSpriteSheets sPokenavSubMenuLeftHeaderSpriteSheets sSpinningPokenavSpriteOam sSpinningPokenavAnims sSpinningPokenavAnimTable sSpinningPokenavSpriteTemplate sOamData_LeftHeader sOamData_SubmenuLeftHeader sLeftHeaderSpriteTemplate sSubmenuLeftHeaderSpriteTemplate

/// `struct Pokenav_MainMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_MainMenu {
    pub loopTask: Option<fn(u32)>,
    pub isLoopTaskActiveFunc: Option<fn() -> u32>,
    pub unused: u32,
    pub currentTaskId: u32,
    pub helpBarWindowId: u32,
    pub palettes: u32,
    pub spinningPokenav: crate::global::Link<Sprite>,
    pub leftHeaderSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub submenuLeftHeaderSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub tilemapBuffer: CArray<u8, 2048>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_MainMenu {}

unsafe impl Sync for Pokenav_MainMenu {}

/// `struct CompressedSpriteSheetNoSize`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedSpriteSheetNoSize {
    pub data: crate::global::Link<u32>,
    pub tag: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for CompressedSpriteSheetNoSize {}

unsafe impl Sync for CompressedSpriteSheetNoSize {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Pokenav_MainMenu>() == 2092);
    assert!(offset_of!(Pokenav_MainMenu, loopTask) == 0);
    assert!(offset_of!(Pokenav_MainMenu, isLoopTaskActiveFunc) == 4);
    assert!(offset_of!(Pokenav_MainMenu, unused) == 8);
    assert!(offset_of!(Pokenav_MainMenu, currentTaskId) == 12);
    assert!(offset_of!(Pokenav_MainMenu, helpBarWindowId) == 16);
    assert!(offset_of!(Pokenav_MainMenu, palettes) == 20);
    assert!(offset_of!(Pokenav_MainMenu, spinningPokenav) == 24);
    assert!(offset_of!(Pokenav_MainMenu, leftHeaderSprites) == 28);
    assert!(offset_of!(Pokenav_MainMenu, submenuLeftHeaderSprites) == 36);
    assert!(offset_of!(Pokenav_MainMenu, tilemapBuffer) == 44);
    assert!(size_of::<CompressedSpriteSheetNoSize>() == 8);
    assert!(offset_of!(CompressedSpriteSheetNoSize, data) == 0);
    assert!(offset_of!(CompressedSpriteSheetNoSize, tag) == 4);
};

static gPokenavMainMenuBgTemplates: Table<CArray<BgTemplate, 1>> =
    Table((&raw const crate::data::pokenav_main_menu::gPokenavMainMenuBgTemplates).cast());
static sHelpBarTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::pokenav_main_menu::sHelpBarTextColors).cast());
static sHelpBarTexts: Table<CArray<crate::global::Link<u8>, 12>> =
    Table((&raw const crate::data::pokenav_main_menu::sHelpBarTexts).cast());
static sHelpBarWindowTemplate: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::pokenav_main_menu::sHelpBarWindowTemplate).cast());
static sLeftHeaderSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_main_menu::sLeftHeaderSpriteTemplate).cast());
static sMenuLeftHeaderSpriteSheet: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokenav_main_menu::sMenuLeftHeaderSpriteSheet).cast());
static sMenuLeftHeaderSpriteSheets: Table<CArray<CompressedSpriteSheet, 6>> =
    Table((&raw const crate::data::pokenav_main_menu::sMenuLeftHeaderSpriteSheets).cast());
static sPokenavSubMenuLeftHeaderSpriteSheets: Table<CArray<CompressedSpriteSheetNoSize, 7>> = Table(
    (&raw const crate::data::pokenav_main_menu::sPokenavSubMenuLeftHeaderSpriteSheets).cast(),
);
static sSpinningNavgearPalettes: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::pokenav_main_menu::sSpinningNavgearPalettes).cast());
static sSpinningPokenavSpriteSheet: Table<CArray<CompressedSpriteSheet, 1>> =
    Table((&raw const crate::data::pokenav_main_menu::sSpinningPokenavSpriteSheet).cast());
static sSpinningPokenavSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_main_menu::sSpinningPokenavSpriteTemplate).cast());
static sSubmenuLeftHeaderSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_main_menu::sSubmenuLeftHeaderSpriteTemplate).cast());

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

pub fn InitPokenavMainMenu() -> u32 {
    let mut menu: crate::global::Loan<'_, Pokenav_MainMenu> =
        AllocSubstruct(POKENAV_SUBSTRUCT_MAIN_MENU, 2092).cast();
    if menu.is_null() {
        return FALSE as u32;
    }
    ResetSpriteData();
    FreeAllSpritePalettes();
    (*menu).currentTaskId = CreateLoopedTask(Some(LoopedTask_InitPokenavMenu), 1);
    TRUE as u32
}
pub fn PokenavMainMenuLoopedTaskIsActive() -> u32 {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    IsLoopedTaskActive(crate::gl!(menu.currentTaskId))
}
pub fn ShutdownPokenav() {
    PlaySE(SE_POKENAV_OFF);
    ResetBldCnt_();
    BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
}
pub fn WaitForPokenavShutdownFade() -> u32 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeMenuHandlerSubstruct2();
        CleanupPokenavMainMenuResources();
        FreeAllWindowBuffers();
        return FALSE as u32;
    }
    TRUE as u32
}
pub(crate) fn LoopedTask_InitPokenavMenu(state: i32) -> u32 {
    let mut menu: &crate::global::Global<Pokenav_MainMenu> = crate::global::nothing();
    match state {
        0 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            FreeAllWindowBuffers();
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(
                0,
                crate::global::Link::first(&gPokenavMainMenuBgTemplates),
                1,
            );
            ResetBgPositions();
            ResetTempTileDataBuffers();
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            menu =
                crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
            DecompressAndCopyTileDataToVram(
                0,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokenavHeader_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            SetBgTilemapBuffer(
                0,
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffer[0])).cast(),
            );
            CopyToBgTilemapBuffer(
                0,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokenavHeader_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            CopyPaletteIntoBufferUnfaded(
                crate::global::Link::table(&crate::data::graphics::gPokenavHeader_Pal),
                0,
                32,
            );
            CopyBgTilemapBufferToVram(0);
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            InitHelpBar();
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() != 0 {
                return LT_PAUSE;
            }
            InitPokenavMainMenuResources();
            CreateLeftHeaderSprites();
            ShowBg(0);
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
pub fn SetActiveMenuLoopTasks(
    createLoopTask: crate::global::Loan<'_, u8>,
    isLoopTaskActive: crate::global::Loan<'_, u8>,
) {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    crate::gl!(
        menu.loopTask = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, Option<fn(u32)>>(createLoopTask)
        }
    );
    crate::gl!(
        menu.isLoopTaskActiveFunc = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, Option<fn() -> u32>>(isLoopTaskActive)
        }
    );
    crate::gl!(menu.unused = 0);
}
pub fn RunMainMenuLoopedTask(state: u32) {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    crate::gl!(menu.unused = 0);
    crate::gl!(menu.loopTask).unwrap_or_else(|| crate::c::missing())(state);
}
pub fn IsActiveMenuLoopTaskActive() -> u32 {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    crate::gl!(menu.isLoopTaskActiveFunc).unwrap_or_else(|| crate::c::missing())()
}
pub fn SlideMenuHeaderUp() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    crate::gl!(menu.currentTaskId = CreateLoopedTask(Some(LoopedTask_SlideMenuHeaderUp), 4));
}
pub fn SlideMenuHeaderDown() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    crate::gl!(menu.currentTaskId = CreateLoopedTask(Some(LoopedTask_SlideMenuHeaderDown), 4));
}
pub fn MainMenuLoopedTaskIsBusy() -> u32 {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    IsLoopedTaskActive(crate::gl!(menu.currentTaskId))
}
pub(crate) fn LoopedTask_SlideMenuHeaderUp(state: i32) -> u32 {
    match state {
        1 => {
            return LT_INC_AND_PAUSE;
        }
        0 => {
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if ChangeBgY(0, 384, BG_COORD_ADD) >= 0x2000 {
                ChangeBgY(0, 0x2000, BG_COORD_SET);
                return LT_FINISH;
            }
            return LT_PAUSE;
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
pub(crate) fn LoopedTask_SlideMenuHeaderDown(state: i32) -> u32 {
    if ChangeBgY(0, 384, BG_COORD_SUB) <= 0 {
        ChangeBgY(0, 0, BG_COORD_SET);
        return LT_FINISH;
    }
    LT_PAUSE
}
pub fn CopyPaletteIntoBufferUnfaded(
    palette: crate::global::Loan<'_, u16>,
    bufferOffset: u32,
    size: u32,
) {
    CpuSet(
        palette.cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[bufferOffset]))
            .cast(),
        (size / 2) & 0x1FFFFF,
    );
}
pub fn Pokenav_AllocAndLoadPalettes(palettes: &crate::global::Global<SpritePalette>) {
    let mut index: u32 = 0;
    let mut current: crate::global::Loan<'_, SpritePalette> = crate::global::Loan::to(palettes);
    while !(*current).data.is_null() {
        index = AllocSpritePalette((*current).tag) as u32;
        if index == 0xFF {
            break;
        } else {
            index = 0x100 + index * 16;
            CopyPaletteIntoBufferUnfaded((*current).data, index, 32);
        }
        current = current.at(1);
    }
}
pub fn PokenavFillPalette(palIndex: u32, fillValue: u16) {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, fillValue);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(
                    crate::gl!(&@at crate::palette::gPlttBufferFaded;[0x100 + palIndex * 16]),
                )
                .cast(),
                0x1000010,
            );
        }
    }
}
pub fn PokenavCopyPalette(
    mut src: crate::global::Loan<'_, u16>,
    mut dest: crate::global::Loan<'_, u16>,
    mut size: i32,
    a3: i32,
    a4: i32,
    mut palette: crate::global::Loan<'_, u16>,
) {
    if a4 == 0 {
        CpuSet(src.cast(), palette.cast(), (size * 2 / 2) as u32 & 0x1FFFFF);
    } else if a4 >= a3 {
        CpuSet(
            dest.cast(),
            palette.cast(),
            (size * 2 / 2) as u32 & 0x1FFFFF,
        );
    } else {
        let mut r: i32 = 0;
        let mut g: i32 = 0;
        let mut b: i32 = 0;
        let mut r1: i32 = 0;
        let mut g1: i32 = 0;
        let mut b1: i32 = 0;
        while ({
            let t1 = size;
            size -= 1;
            t1
        }) != 0
        {
            r = *src as i32 & 0x1F;
            g = (*src >> 5) as i32 & 0x1F;
            b = (*src >> 10) as i32 & 0x1F;
            r1 = (div_i32(((*dest as i32 & 0x1F) << 8) - (r << 8), a3) * a4) >> 8;
            g1 = (div_i32((((*dest >> 5) as i32 & 0x1F) << 8) - (g << 8), a3) * a4) >> 8;
            b1 = (div_i32((((*dest >> 10) as i32 & 0x1F) << 8) - (b << 8), a3) * a4) >> 8;
            r = (r + r1) & 0x1F;
            g = (g + g1) & 0x1F;
            b = (b + b1) & 0x1F;
            *palette = (b as u16) << 10 | (g as u16) << 5 | r as u16;
            src = src.at(1);
            dest = dest.at(1);
            palette = palette.at(1);
        }
    }
}
pub fn PokenavFadeScreen(fadeType: i32) {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    match fadeType {
        POKENAV_FADE_TO_BLACK => {
            BeginNormalPaletteFade(crate::gl!(menu.palettes), -2, 0, 16, 0);
        }
        POKENAV_FADE_FROM_BLACK => {
            BeginNormalPaletteFade(crate::gl!(menu.palettes), -2, 16, 0, 0);
        }
        POKENAV_FADE_TO_BLACK_ALL => {
            BeginNormalPaletteFade(PALETTES_ALL, -2, 0, 16, 0);
        }
        POKENAV_FADE_FROM_BLACK_ALL => {
            BeginNormalPaletteFade(PALETTES_ALL, -2, 16, 0, 0);
        }
        _ => {}
    }
}
pub fn IsPaletteFadeActive() -> u32 {
    crate::gl!(gPaletteFade.active()) as u32
}
pub fn FadeToBlackExceptPrimary() {
    BlendPalettes(0xfffefffe, 16, 0);
}
pub fn InitBgTemplates(mut templates: crate::global::Loan<'_, BgTemplate>, count: i32) {
    for i in 0..count {
        InitBgFromTemplate({
            let t1 = templates;
            templates = templates.at(1);
            t1.r()
        });
    }
}
fn InitHelpBar() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    InitWindows(crate::global::Rom::of(&sHelpBarWindowTemplate[0]));
    crate::gl!(menu.helpBarWindowId = 0);
    DrawHelpBar(crate::gl!(menu.helpBarWindowId));
    PutWindowTilemap(crate::gl!(menu.helpBarWindowId) as u8);
    CopyWindowToVram(crate::gl!(menu.helpBarWindowId) as u8, COPYWIN_FULL);
}
pub fn PrintHelpBarText(textId: u32) {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    DrawHelpBar(crate::gl!(menu.helpBarWindowId));
    AddTextPrinterParameterized3(
        crate::gl!(menu.helpBarWindowId) as u8,
        FONT_NORMAL,
        0,
        1,
        crate::global::Link::first(&sHelpBarTextColors),
        0,
        sHelpBarTexts[textId],
    );
}
pub fn WaitForHelpBar() -> u32 {
    IsDma3ManagerBusyWithBgCopy() as u32
}
fn DrawHelpBar(windowId: u32) {
    FillWindowPixelBuffer(windowId as u8, 68);
    FillWindowPixelRect(windowId as u8, 85, 0, 0, 0x80, 1);
}
fn InitPokenavMainMenuResources() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    for i in 0..1i32 {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sSpinningPokenavSpriteSheet[i])
                .link()
                .r(),
        );
    }
    Pokenav_AllocAndLoadPalettes(
        crate::global::Rom::first(&sSpinningNavgearPalettes)
            .link()
            .r(),
    );
    crate::gl!(
        menu.palettes = 0xfffffffe & !(shl_i32(0x10000, IndexOfSpritePaletteTag(0) as u32) as u32)
    );
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpinningPokenavSpriteTemplate),
        220,
        12,
        0,
    );
    crate::gl!(menu.spinningPokenav = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
}
fn CleanupPokenavMainMenuResources() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    DestroySprite(crate::gl!(menu.spinningPokenav).r());
    FreeSpriteTilesByTag(0);
    FreeSpritePaletteByTag(0);
}
pub(crate) fn SpriteCB_SpinningPokenav(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 = -((GetBgY(0) / 256) as i16));
}
pub fn GetSpinningPokenavSprite() -> crate::global::Link<Sprite> {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    (*crate::gl!(menu.spinningPokenav)).callback = Some(SpriteCallbackDummy);
    crate::gl!(menu.spinningPokenav)
}
pub fn HideSpinningPokenavSprite() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    (*crate::gl!(menu.spinningPokenav)).x = 220;
    (*crate::gl!(menu.spinningPokenav)).y = 12;
    (*crate::gl!(menu.spinningPokenav)).callback = Some(SpriteCB_SpinningPokenav);
    (*crate::gl!(menu.spinningPokenav)).set_invisible(FALSE as u16);
    (*crate::gl!(menu.spinningPokenav)).oam.set_priority(0);
    (*crate::gl!(menu.spinningPokenav)).subpriority = 0;
}
fn CreateLeftHeaderSprites() {
    let mut spriteId: i32 = 0;
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sMenuLeftHeaderSpriteSheet)
            .link()
            .r(),
    );
    AllocSpritePalette(1);
    AllocSpritePalette(2);
    for i in 0..2i32 {
        spriteId =
            CreateSprite(crate::global::Rom::of(&*sLeftHeaderSpriteTemplate), 0, 0, 1) as i32;
        crate::gl!(
            menu.leftHeaderSprites[i] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!(menu.leftHeaderSprites[i])).set_invisible(TRUE as u16);
        (*crate::gl!(menu.leftHeaderSprites[i])).x2 = i as i16 * 64;
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSubmenuLeftHeaderSpriteTemplate),
            0,
            0,
            2,
        ) as i32;
        crate::gl!(
            menu.submenuLeftHeaderSprites[i] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!(menu.submenuLeftHeaderSprites[i])).set_invisible(TRUE as u16);
        (*crate::gl!(menu.submenuLeftHeaderSprites[i])).x2 = i as i16 * 32;
        (*crate::gl!(menu.submenuLeftHeaderSprites[i])).y2 = 18;
        (*crate::gl!(menu.submenuLeftHeaderSprites[i]))
            .oam
            .set_tileNum(
                (*crate::gl!(menu.submenuLeftHeaderSprites[i]))
                    .oam
                    .tileNum()
                    + (i as u16 * 8 + 64),
            );
    }
}
pub fn LoadLeftHeaderGfxForIndex(menuGfxId: u32) {
    if menuGfxId < POKENAV_GFX_PARTY_MENU {
        LoadLeftHeaderGfxForMenu(menuGfxId);
    } else {
        LoadLeftHeaderGfxForSubMenu(menuGfxId - POKENAV_GFX_PARTY_MENU);
    }
}
pub fn UpdateRegionMapRightHeaderTiles(menuGfxId: u32) {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    if menuGfxId == POKENAV_GFX_MAP_MENU_ZOOMED_OUT {
        (*crate::gl!(menu.leftHeaderSprites[1]))
            .oam
            .set_tileNum(GetSpriteTileStartByTag(2) + 32);
    } else {
        (*crate::gl!(menu.leftHeaderSprites[1]))
            .oam
            .set_tileNum(GetSpriteTileStartByTag(2) + 64);
    }
}
fn LoadLeftHeaderGfxForMenu(menuGfxId: u32) {
    let mut tag: u32 = 0;
    if menuGfxId >= POKENAV_GFX_PARTY_MENU {
        return;
    }
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    tag = sMenuLeftHeaderSpriteSheets[menuGfxId].tag as u32;
    let size: u32 = GetDecompressedDataSize(sMenuLeftHeaderSpriteSheets[menuGfxId].data);
    LoadPalette(
        {
            crate::global::Link::<u16>::table(&crate::data::graphics::gPokenavLeftHeader_Pal)
                .at(tag * 16)
                .cast()
        },
        0x100 + IndexOfSpritePaletteTag(1) as u16 * 16,
        32,
    );
    LZ77UnCompWram(
        sMenuLeftHeaderSpriteSheets[menuGfxId].data,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    RequestDma3Copy(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        {
            crate::global::Link::<u8>::video(
                ((OBJ_VRAM0 as usize as *mut c_void as *mut u8)
                    .at(GetSpriteTileStartByTag(2) as i32 * 32)) as usize,
            )
            .cast()
        },
        size as u16,
        1,
    );
    (*crate::gl!(menu.leftHeaderSprites[1]))
        .oam
        .set_tileNum(GetSpriteTileStartByTag(2) + sMenuLeftHeaderSpriteSheets[menuGfxId].size);
    if menuGfxId == POKENAV_GFX_MAP_MENU_ZOOMED_OUT || menuGfxId == POKENAV_GFX_MAP_MENU_ZOOMED_IN {
        (*crate::gl!(menu.leftHeaderSprites[1])).x2 = 56;
    } else {
        (*crate::gl!(menu.leftHeaderSprites[1])).x2 = 64;
    }
}
fn LoadLeftHeaderGfxForSubMenu(menuGfxId: u32) {
    let mut tag: u32 = 0;
    if menuGfxId >= 7 {
        return;
    }
    tag = sPokenavSubMenuLeftHeaderSpriteSheets[menuGfxId].tag;
    let size: u32 = GetDecompressedDataSize(sPokenavSubMenuLeftHeaderSpriteSheets[menuGfxId].data);
    LoadPalette(
        {
            crate::global::Link::<u16>::table(&crate::data::graphics::gPokenavLeftHeader_Pal)
                .at(tag * 16)
                .cast()
        },
        0x100 + IndexOfSpritePaletteTag(2) as u16 * 16,
        32,
    );
    LZ77UnCompWram(
        sPokenavSubMenuLeftHeaderSpriteSheets[menuGfxId].data,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[4096])).cast(),
    );
    RequestDma3Copy(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[4096])).cast(),
        {
            crate::global::Link::<u8>::video(
                (((OBJ_VRAM0 as usize as *mut c_void as *mut u8).at(2048) as *mut c_void
                    as *mut u8)
                    .at(GetSpriteTileStartByTag(2) as i32 * 32)) as usize,
            )
            .cast()
        },
        size as u16,
        1,
    );
}
pub fn ShowLeftHeaderGfx(menuGfxId: u32, isMain: u32, isOnRightSide: u32) {
    let mut tileTop: u32 = 0;
    if isMain == 0 {
        tileTop = 0x30;
    } else {
        tileTop = 0x10;
    }
    if menuGfxId < POKENAV_GFX_PARTY_MENU {
        ShowLeftHeaderSprites(tileTop, isOnRightSide);
    } else {
        ShowLeftHeaderSubmenuSprites(tileTop, isOnRightSide);
    }
}
pub fn HideMainOrSubMenuLeftHeader(id: u32, onRightSide: u32) {
    if id < POKENAV_GFX_PARTY_MENU {
        HideLeftHeaderSprites(onRightSide);
    } else {
        HideLeftHeaderSubmenuSprites(onRightSide);
    }
}
pub fn SetLeftHeaderSpritesInvisibility() {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    for i in 0..2i32 {
        (*crate::gl!(menu.leftHeaderSprites[i])).set_invisible(TRUE as u16);
        (*crate::gl!(menu.submenuLeftHeaderSprites[i])).set_invisible(TRUE as u16);
    }
}
pub fn AreLeftHeaderSpritesMoving() -> u32 {
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    if (*crate::gl!(menu.leftHeaderSprites[0])).callback
        == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
        && (*crate::gl!(menu.submenuLeftHeaderSprites[0])).callback
            == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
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
fn ShowLeftHeaderSprites(startY: u32, isOnRightSide: u32) {
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    if isOnRightSide == 0 {
        start = -96;
        end = 32;
    } else {
        start = 256;
        end = 160;
    }
    for i in 0..2i32 {
        (*crate::gl!(menu.leftHeaderSprites[i])).y = startY as i16;
        MoveLeftHeader(crate::gl!(menu.leftHeaderSprites[i]).r(), start, end, 12);
    }
}
fn ShowLeftHeaderSubmenuSprites(startY: u32, isOnRightSide: u32) {
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    if isOnRightSide == 0 {
        start = -96;
        end = 16;
    } else {
        start = 256;
        end = 192;
    }
    for i in 0..2i32 {
        (*crate::gl!(menu.submenuLeftHeaderSprites[i])).y = startY as i16;
        MoveLeftHeader(
            crate::gl!(menu.submenuLeftHeaderSprites[i]).r(),
            start,
            end,
            12,
        );
    }
}
fn HideLeftHeaderSprites(isOnRightSide: u32) {
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    if isOnRightSide == 0 {
        start = 32;
        end = -96;
    } else {
        start = 192;
        end = 256;
    }
    for i in 0..2i32 {
        MoveLeftHeader(crate::gl!(menu.leftHeaderSprites[i]).r(), start, end, 12);
    }
}
fn HideLeftHeaderSubmenuSprites(isOnRightSide: u32) {
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    let menu: &crate::global::Global<Pokenav_MainMenu> =
        crate::global::Link::<Pokenav_MainMenu>::substruct(POKENAV_SUBSTRUCT_MAIN_MENU).r();
    if isOnRightSide == 0 {
        start = 16;
        end = -96;
    } else {
        start = 192;
        end = 256;
    }
    for i in 0..2i32 {
        MoveLeftHeader(
            crate::gl!(menu.submenuLeftHeaderSprites[i]).r(),
            start,
            end,
            12,
        );
    }
}
fn MoveLeftHeader(sprite: &crate::global::Global<Sprite>, startX: i32, endX: i32, duration: i32) {
    crate::gl!(sprite.x = startX as i16);
    crate::gl!(sprite.data[0] = startX as i16 * 16);
    crate::gl!(sprite.data[1] = div_i32((endX - startX) * 16, duration) as i16);
    crate::gl!(sprite.data[2] = duration as i16);
    crate::gl!(sprite.data[7] = endX as i16);
    crate::gl!(sprite.callback = Some(SpriteCB_MoveLeftHeader));
}
pub(crate) fn SpriteCB_MoveLeftHeader(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) != 0 {
        crate::gl!(sprite.data[2] -= 1);
        crate::gl!(sprite.data[0] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.x = crate::gl!(sprite.data[0]) >> 4);
        if crate::gl!(sprite.x) < -16 || crate::gl!(sprite.x) > 256 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        } else {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
    } else {
        crate::gl!(sprite.x = crate::gl!(sprite.data[7]));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
