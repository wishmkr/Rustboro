//! Translated from `src/berry_tag_screen.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::berry::{GetBerryInfo, ItemIdToBerryType};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{ChangeBgY, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::item::BagGetItemIdByPocketPosition;
use crate::item_menu::{CB2_ReturnToBagMenuPocket, gBagPosition, gSpecialVar_ItemId};
use crate::item_menu_icons::{
    CreateBerryFlavorCircleSprite, CreateBerryTagSprite, FreeBerryTagSpritePalette,
};
use crate::menu::{
    AddTextPrinterParameterized4, ClearScheduledBgCopiesToVram, DecompressAndCopyTileDataToVram,
    DoScheduledBgTilemapCopiesToVram, FreeTempTileDataBuffersIfPossible, ResetTempTileDataBuffers,
    ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{
    MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv, ResetAllBgsCoordinates,
    ResetVramOamAndBgCntRegs, SetVBlankHBlankCallbacksToNull,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::PlaySE;
use crate::sprite::DestroySprite;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_set_func};
use crate::text::DeactivateAllTextPrinters;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap};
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
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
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
/// `LoadCompressedSpritePalette` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePalette(a0: &crate::global::Global<CompressedSpritePalette>) {
    crate::decompress::LoadCompressedSpritePalette(crate::global::View::of_cell(a0).cast());
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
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
// Data tables (translate with cdata.py): sBackgroundTemplates sFontPalette sTextColors sWindowTemplates sBerryFirmnessStrings

/// `struct BerryTagScreenStruct`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BerryTagScreenStruct {
    pub tilemapBuffers: CArray<CArray<u16, 1024>, 3>,
    pub berryId: u16,
    pub berrySpriteId: u8,
    pub flavorCircleIds: CArray<u8, 5>,
    pub gfxState: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BerryTagScreenStruct {}

unsafe impl Sync for BerryTagScreenStruct {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<BerryTagScreenStruct>() == 6156);
    assert!(offset_of!(BerryTagScreenStruct, tilemapBuffers) == 0);
    assert!(offset_of!(BerryTagScreenStruct, berryId) == 6144);
    assert!(offset_of!(BerryTagScreenStruct, berrySpriteId) == 6146);
    assert!(offset_of!(BerryTagScreenStruct, flavorCircleIds) == 6147);
    assert!(offset_of!(BerryTagScreenStruct, gfxState) == 6152);
};

const BG_TILE: i32 = 66;
const DISPLAY_SPEED: i16 = 16;
const WIN_BERRY_NAME: u8 = 0;
const WIN_BERRY_TAG: u8 = 3;
const WIN_DESC: u8 = 2;
const WIN_SIZE_FIRM: u8 = 1;

static sBackgroundTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::berry_tag_screen::sBackgroundTemplates).cast());
static sBerryFirmnessStrings: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::berry_tag_screen::sBerryFirmnessStrings).cast());
static sFontPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::berry_tag_screen::sFontPalette).cast());
static sTextColors: Table<CArray<CArray<u8, 3>, 2>> =
    Table((&raw const crate::data::berry_tag_screen::sTextColors).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::berry_tag_screen::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBerryTag: crate::global::Slot<BerryTagScreenStruct> = crate::global::Slot::new();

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
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}

pub fn DoBerryTagScreen() {
    sBerryTag.alloc_zeroed(6156);
    crate::gl!((sBerryTag.r()).berryId = ItemIdToBerryType(gSpecialVar_ItemId.get()) as u16);
    SetMainCallback2(Some(CB2_InitBerryTagScreen));
}
pub(crate) fn CB2_BerryTagScreen() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VblankCB() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_InitBerryTagScreen() {
    loop {
        if MenuHelpers_ShouldWaitForLinkRecv() == TRUE {
            break;
        }
        if InitBerryTagScreen() == TRUE {
            break;
        }
        if MenuHelpers_IsLinkActive() == TRUE {
            break;
        }
    }
}
fn InitBerryTagScreen() -> u8 {
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankHBlankCallbacksToNull();
            ResetVramOamAndBgCntRegs();
            ClearScheduledBgCopiesToVram();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ScanlineEffect_Stop();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            ResetPaletteFade();
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(1));
            crate::gl!(gMain.state += 1);
        }
        3 => {
            ResetSpriteData();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            FreeAllSpritePalettes();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            if MenuHelpers_IsLinkActive() == 0 {
                ResetTasks();
            }
            crate::gl!(gMain.state += 1);
        }
        6 => {
            HandleInitBackgrounds();
            crate::gl!((sBerryTag.r()).gfxState = 0);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            if LoadBerryTagGfx() != 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        8 => {
            HandleInitWindows();
            crate::gl!(gMain.state += 1);
        }
        9 => {
            AddBerryTagTextToBg0();
            crate::gl!(gMain.state += 1);
        }
        10 => {
            PrintAllBerryData();
            crate::gl!(gMain.state += 1);
        }
        11 => {
            CreateBerrySprite();
            crate::gl!(gMain.state += 1);
        }
        12 => {
            CreateFlavorCircleSprites();
            SetFlavorCirclesVisiblity();
            crate::gl!(gMain.state += 1);
        }
        13 => {
            CreateTask(Some(Task_HandleInput), 0);
            crate::gl!(gMain.state += 1);
        }
        14 => {
            BlendPalettes(PALETTES_ALL, 0x10, 0);
            crate::gl!(gMain.state += 1);
        }
        15 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(0));
            crate::gl!(gMain.state += 1);
        }
        _ => {
            SetVBlankCallback(Some(VblankCB));
            SetMainCallback2(Some(CB2_BerryTagScreen));
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn HandleInitBackgrounds() {
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBackgroundTemplates), 4);
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(sBerryTag.r()).tilemapBuffers[0][0])).cast(),
    );
    SetBgTilemapBuffer(
        3,
        crate::global::Loan::to(crate::gl!(&(sBerryTag.r()).tilemapBuffers[1][0])).cast(),
    );
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(2);
    ScheduleBgCopyTilemapToVram(3);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
}
fn LoadBerryTagGfx() -> u8 {
    match crate::gl!((sBerryTag.r()).gfxState) {
        0 => {
            ResetTempTileDataBuffers();
            DecompressAndCopyTileDataToVram(
                2,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gBerryCheck_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            crate::gl!((sBerryTag.r()).gfxState += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gBerryTag_Gfx),
                    crate::global::Loan::to(crate::gl!(&(sBerryTag.r()).tilemapBuffers[0][0]))
                        .cast(),
                );
                crate::gl!((sBerryTag.r()).gfxState += 1);
            }
        }
        2 => {
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gBerryTag_Tilemap),
                crate::global::Loan::to(crate::gl!(&(sBerryTag.r()).tilemapBuffers[2][0])).cast(),
            );
            crate::gl!((sBerryTag.r()).gfxState += 1);
        }
        3 => {
            if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
                for i in 0..1024u16 {
                    crate::gl!((sBerryTag.r()).tilemapBuffers[1][i] = 16450);
                }
            } else {
                for i in 0..1024u16 {
                    crate::gl!((sBerryTag.r()).tilemapBuffers[1][i] = 20546);
                }
            }
            crate::gl!((sBerryTag.r()).gfxState += 1);
        }
        4 => {
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gBerryCheck_Pal),
                0,
                192,
            );
            crate::gl!((sBerryTag.r()).gfxState += 1);
        }
        5 => {
            LoadCompressedSpriteSheet(
                crate::global::Rom::of(
                    &(*crate::c::view::<CompressedSpriteSheet, _>(
                        &crate::data::item_menu_icons::gBerryCheckCircleSpriteSheet,
                    )),
                )
                .link()
                .r(),
            );
            crate::gl!((sBerryTag.r()).gfxState += 1);
        }
        _ => {
            LoadCompressedSpritePalette(
                crate::global::Rom::of(
                    &(*crate::c::view::<CompressedSpritePalette, _>(
                        &crate::data::item_menu_icons::gBerryCheckCirclePaletteTable,
                    )),
                )
                .link()
                .r(),
            );
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn HandleInitWindows() {
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadPalette(
        crate::global::Rom::of(&*sFontPalette).link().cast(),
        240,
        32,
    );
    for i in 0..4u16 {
        PutWindowTilemap(i as u8);
    }
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
}
fn PrintTextInBerryTagScreen(
    windowId: u8,
    text: crate::global::Loan<'_, u8>,
    x: u8,
    y: u8,
    speed: i32,
    colorStructId: u8,
) {
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x,
        y,
        0,
        0,
        crate::global::Link::first(&sTextColors[colorStructId]),
        speed as i8,
        text,
    );
}
fn AddBerryTagTextToBg0() {
    memcpy(
        GetBgTilemapBuffer(0).cast(),
        crate::global::Loan::to(crate::gl!(&(sBerryTag.r()).tilemapBuffers[2][0])).cast(),
        2048,
    );
    FillWindowPixelBuffer(WIN_BERRY_TAG, 255);
    PrintTextInBerryTagScreen(
        WIN_BERRY_TAG,
        crate::global::Link::table(&crate::data::strings::gText_BerryTag),
        GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Link::table(&crate::data::strings::gText_BerryTag),
            0x40,
        ) as u8,
        1,
        0,
        1,
    );
    PutWindowTilemap(WIN_BERRY_TAG);
    ScheduleBgCopyTilemapToVram(0);
}
fn PrintAllBerryData() {
    PrintBerryNumberAndName();
    PrintBerrySize();
    PrintBerryFirmness();
    PrintBerryDescription1();
    PrintBerryDescription2();
}
fn PrintBerryNumberAndName() {
    let berry: &crate::global::Global<Berry> =
        (GetBerryInfo(crate::gl!((sBerryTag.r()).berryId) as u8)).r();
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((sBerryTag.r()).berryId) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Loan::to(crate::gl!(&berry.name[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_NumberVar1Var2),
    );
    PrintTextInBerryTagScreen(
        WIN_BERRY_NAME,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        0,
    );
}
fn PrintBerrySize() {
    let berry: &crate::global::Global<Berry> =
        (GetBerryInfo(crate::gl!((sBerryTag.r()).berryId) as u8)).r();
    AddTextPrinterParameterized(
        WIN_SIZE_FIRM,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_SizeSlash),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    if crate::gl!(berry.size) != 0 {
        let mut inches: u32 = (1000 * crate::gl!(berry.size) as i32 / 254) as u32;
        if inches % 10 > 4 {
            inches += 10;
        }
        let fraction: u32 = inches % 100 / 10;
        inches /= 100;
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            inches as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            2,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            fraction as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            2,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_Var1DotVar2),
        );
        AddTextPrinterParameterized(
            WIN_SIZE_FIRM,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            0x28,
            1,
            0,
            None,
        );
    } else {
        AddTextPrinterParameterized(
            WIN_SIZE_FIRM,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_ThreeMarks),
            0x28,
            1,
            0,
            None,
        );
    }
}
fn PrintBerryFirmness() {
    let berry: &crate::global::Global<Berry> =
        (GetBerryInfo(crate::gl!((sBerryTag.r()).berryId) as u8)).r();
    AddTextPrinterParameterized(
        WIN_SIZE_FIRM,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_FirmSlash),
        0,
        0x11,
        TEXT_SKIP_DRAW,
        None,
    );
    if crate::gl!(berry.firmness) != 0 {
        AddTextPrinterParameterized(
            WIN_SIZE_FIRM,
            FONT_NORMAL,
            sBerryFirmnessStrings[crate::gl!(berry.firmness) as i32 - 1],
            0x28,
            0x11,
            0,
            None,
        );
    } else {
        AddTextPrinterParameterized(
            WIN_SIZE_FIRM,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_ThreeMarks),
            0x28,
            0x11,
            0,
            None,
        );
    }
}
fn PrintBerryDescription1() {
    let berry: &crate::global::Global<Berry> =
        (GetBerryInfo(crate::gl!((sBerryTag.r()).berryId) as u8)).r();
    AddTextPrinterParameterized(
        WIN_DESC,
        FONT_NORMAL,
        crate::gl!(berry.description1),
        0,
        1,
        0,
        None,
    );
}
fn PrintBerryDescription2() {
    let berry: &crate::global::Global<Berry> =
        (GetBerryInfo(crate::gl!((sBerryTag.r()).berryId) as u8)).r();
    AddTextPrinterParameterized(
        WIN_DESC,
        FONT_NORMAL,
        crate::gl!(berry.description2),
        0,
        0x11,
        0,
        None,
    );
}
pub(crate) fn CreateBerrySprite() {
    crate::gl!(
        (sBerryTag.r()).berrySpriteId =
            CreateBerryTagSprite(crate::gl!((sBerryTag.r()).berryId) as u8 - 1, 56, 64)
    );
}
fn DestroyBerrySprite() {
    DestroySprite({
        let gl_i0 = crate::gl!((sBerryTag.r()).berrySpriteId);
        crate::gl!(&gSprites[gl_i0])
    });
    FreeBerryTagSpritePalette();
}
fn CreateFlavorCircleSprites() {
    crate::gl!((sBerryTag.r()).flavorCircleIds[0] = CreateBerryFlavorCircleSprite(64));
    crate::gl!((sBerryTag.r()).flavorCircleIds[1] = CreateBerryFlavorCircleSprite(104));
    crate::gl!((sBerryTag.r()).flavorCircleIds[2] = CreateBerryFlavorCircleSprite(144));
    crate::gl!((sBerryTag.r()).flavorCircleIds[3] = CreateBerryFlavorCircleSprite(184));
    crate::gl!((sBerryTag.r()).flavorCircleIds[4] = CreateBerryFlavorCircleSprite(224));
}
fn SetFlavorCirclesVisiblity() {
    let berry: &crate::global::Global<Berry> =
        (GetBerryInfo(crate::gl!((sBerryTag.r()).berryId) as u8)).r();
    if crate::gl!(berry.spicy) != 0 {
        crate::gl!(gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[0])].set_invisible(0));
    } else {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[0])].set_invisible(TRUE as u16)
        );
    }
    if crate::gl!(berry.dry) != 0 {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[1])].set_invisible(FALSE as u16)
        );
    } else {
        crate::gl!(gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[1])].set_invisible(1));
    }
    if crate::gl!(berry.sweet) != 0 {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[2])].set_invisible(FALSE as u16)
        );
    } else {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[2])].set_invisible(TRUE as u16)
        );
    }
    if crate::gl!(berry.bitter) != 0 {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[3])].set_invisible(FALSE as u16)
        );
    } else {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[3])].set_invisible(TRUE as u16)
        );
    }
    if crate::gl!(berry.sour) != 0 {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[4])].set_invisible(FALSE as u16)
        );
    } else {
        crate::gl!(
            gSprites[crate::gl!((sBerryTag.r()).flavorCircleIds[4])].set_invisible(TRUE as u16)
        );
    }
}
fn DestroyFlavorCircleSprites() {
    for i in 0..(FLAVOR_COUNT as u16) {
        DestroySprite({
            let gl_i1 = crate::gl!((sBerryTag.r()).flavorCircleIds[i]);
            crate::gl!(&gSprites[gl_i1])
        });
    }
}
fn PrepareToCloseBerryTagScreen(taskId: u8) {
    PlaySE(SE_SELECT);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
    task_set_func(taskId, Some(Task_CloseBerryTagScreen));
}
pub(crate) fn Task_CloseBerryTagScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyBerrySprite();
        DestroyFlavorCircleSprites();
        Free(sBerryTag.link().cast());
        FreeAllWindowBuffers();
        SetMainCallback2(Some(CB2_ReturnToBagMenuPocket));
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_HandleInput(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let arrowKeys: u16 = crate::gl!(gMain.newAndRepeatedKeys) & DPAD_ANY as u16;
        if arrowKeys == DPAD_UP as u16 {
            TryChangeDisplayedBerry(taskId, -1);
        } else if arrowKeys == DPAD_DOWN as u16 {
            TryChangeDisplayedBerry(taskId, 1);
        } else if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
            PrepareToCloseBerryTagScreen(taskId);
        }
    }
}
fn TryChangeDisplayedBerry(taskId: u8, toMove: i8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let currPocketPosition: i16 = crate::gl!(gBagPosition.scrollPosition[3]) as i16
        + crate::gl!(gBagPosition.cursorPosition[3]) as i16;
    let newPocketPosition: u32 = currPocketPosition as u32 + toMove as u32;
    if newPocketPosition < 46
        && BagGetItemIdByPocketPosition(POCKET_BERRIES, newPocketPosition as u16) != ITEM_NONE
    {
        if toMove < 0 {
            *data.at(1) = BG_COORD_SUB as i16;
        } else {
            *data.at(1) = BG_COORD_ADD as i16;
        }
        *data = 0;
        PlaySE(SE_SELECT);
        HandleBagCursorPositionChange(toMove);
        task_set_func(taskId, Some(Task_DisplayAnotherBerry));
    }
}
fn HandleBagCursorPositionChange(toMove: i8) {
    let mut scrollPos: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gBagPosition.scrollPosition[3]));
    let mut cursorPos: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gBagPosition.cursorPosition[3]));
    if toMove > 0 {
        if *cursorPos < 4 || BagGetItemIdByPocketPosition(4, *scrollPos + 8) == 0 {
            *cursorPos += toMove as u16;
        } else {
            *scrollPos += toMove as u16;
        }
    } else {
        if *cursorPos > 3 || *scrollPos == 0 {
            *cursorPos += toMove as u16;
        } else {
            *scrollPos += toMove as u16;
        }
    }
    crate::gl!(
        (sBerryTag.r()).berryId = ItemIdToBerryType(BagGetItemIdByPocketPosition(
            POCKET_BERRIES,
            *scrollPos + *cursorPos,
        )) as u16
    );
}
pub(crate) fn Task_DisplayAnotherBerry(taskId: u8) {
    let mut y: i16 = 0;
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data += DISPLAY_SPEED;
    *data &= 0xFF;
    if *data.at(1) == BG_COORD_ADD as i16 {
        match *data {
            48 => {
                FillWindowPixelBuffer(WIN_BERRY_NAME, 0);
            }
            64 => {
                PrintBerryNumberAndName();
            }
            80 => {
                DestroyBerrySprite();
                CreateBerrySprite();
            }
            96 => {
                FillWindowPixelBuffer(WIN_SIZE_FIRM, 0);
            }
            112 => {
                PrintBerrySize();
            }
            128 => {
                PrintBerryFirmness();
            }
            144 => {
                SetFlavorCirclesVisiblity();
            }
            160 => {
                FillWindowPixelBuffer(WIN_DESC, 0);
            }
            176 => {
                PrintBerryDescription1();
            }
            192 => {
                PrintBerryDescription2();
            }
            _ => {}
        }
    } else {
        match *data {
            48 => {
                FillWindowPixelBuffer(WIN_DESC, 0);
            }
            64 => {
                PrintBerryDescription2();
            }
            80 => {
                PrintBerryDescription1();
            }
            96 => {
                SetFlavorCirclesVisiblity();
            }
            112 => {
                FillWindowPixelBuffer(WIN_SIZE_FIRM, 0);
            }
            128 => {
                PrintBerryFirmness();
            }
            144 => {
                PrintBerrySize();
            }
            160 => {
                DestroyBerrySprite();
                CreateBerrySprite();
            }
            176 => {
                FillWindowPixelBuffer(WIN_BERRY_NAME, 0);
            }
            192 => {
                PrintBerryNumberAndName();
            }
            _ => {}
        }
    }
    if *data.at(1) == BG_COORD_ADD as i16 {
        y = -*data;
    } else {
        y = *data;
    }
    {
        let gl_i2 = crate::gl!((sBerryTag.r()).berrySpriteId);
        crate::gl!(gSprites[gl_i2].y2 = y)
    };
    for i in 0..(FLAVOR_COUNT as u16) {
        {
            let gl_i3 = crate::gl!((sBerryTag.r()).flavorCircleIds[i]);
            crate::gl!(gSprites[gl_i3].y2 = y)
        };
    }
    ChangeBgY(1, 0x1000, *data.at(1) as u8);
    ChangeBgY(2, 0x1000, *data.at(1) as u8);
    if *data == 0 {
        task_set_func(taskId, Some(Task_HandleInput));
    }
}
